#!/usr/bin/env python3
"""Run one pattern/file/regime through actual Gungraun library benchmarks.

Example: python3 tools/focused-instructions/run.py --pattern 'a+' \
    --haystack path/to/input.txt --regime dense --output path/to/new-results

Requires gungraun-runner 0.19.4 and Valgrind on PATH. All eight cases are
answer-checked and warmed outside collection. Results are raw function Ir;
there is no process-startup measurement or empty-process subtraction.
"""

import argparse
import ast
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
from native_source import require_committed_source
from pike_native import production_fingerprint


def command(args, **kwargs):
    return subprocess.check_output(args, cwd=ROOT, text=True, **kwargs).strip()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def identity_digest(value):
    return digest(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())


def frozen_environment(env):
    keys = ("PATH", "CC", "CXX", "AR", "LD", "CFLAGS", "CXXFLAGS", "LDFLAGS",
            "LIBRARY_PATH", "LANG", "LC_ALL", "TZ", "HOME", "TMPDIR")
    prefixes = ("CARGO", "RUST", "REGEXITY", "FOCUSED_", "CORPUS_", "GUNGRAUN",
                "VALGRIND", "CC_", "CXX_", "AR_", "PKG_CONFIG", "LD_")
    return {
        key: {"sha256": digest(value.encode())} if any(
            secret in key.upper() for secret in
            ("TOKEN", "PASSWORD", "SECRET", "CREDENTIAL", "AUTH", "API_KEY")
        ) else value
        for key, value in env.items() if key in keys or key.startswith(prefixes)
    }


def atomic_json(path, value):
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as temporary:
        json.dump(value, temporary, indent=2)
        temporary.write("\n")
        temporary.flush()
        os.fsync(temporary.fileno())
    os.replace(temporary.name, path)


def tool_fingerprint():
    tools = {}
    for name in ("cargo", "rustc", "valgrind", "gungraun-runner"):
        located = shutil.which(name)
        if located is None:
            raise RuntimeError(f"required tool not found: {name}")
        path = Path(located).resolve()
        tools[name] = {"path": str(path), "sha256": digest(path.read_bytes())}
    sysroot = Path(command(["rustc", "--print", "sysroot"])).resolve()
    for name in ("rustc", "cargo"):
        actual = (sysroot / "bin" / name).resolve()
        if not actual.is_file():
            raise RuntimeError(f"selected Rust toolchain lacks actual {name}: {actual}")
        if command([str(actual), "-vV"]) != command([name, "-vV"]):
            raise RuntimeError(f"selected {name} does not match the rustc sysroot toolchain")
        if str(actual) != tools[name]["path"]:
            tools[name + "_launcher"] = tools[name]
        tools[name] = {"path": str(actual), "sha256": digest(actual.read_bytes())}
    drivers = sorted({path.resolve() for pattern in ("librustc_driver-*.so", "librustc_driver-*.dylib")
                      for path in (sysroot / "lib").glob(pattern) if path.is_file()})
    if len(drivers) != 1:
        raise RuntimeError("selected Rust sysroot must contain one compiler-driver library")
    driver = drivers[0]
    # Resolve loader overrides as well as the normal sysroot installation.
    if sys.platform.startswith("linux"):
        linked = command(["ldd", tools["rustc"]["path"]])
        loaded = re.findall(r"^\s*librustc_driver[^\s]* => (/\S+) \(", linked, re.MULTILINE)
        if len(loaded) != 1 or Path(loaded[0]).resolve() != driver:
            raise RuntimeError("loaded rustc driver differs from the selected sysroot library")
    tools["rustc_driver"] = {"path": str(driver), "sha256": digest(driver.read_bytes())}
    valgrind = Path(tools["valgrind"]["path"])
    directories = {valgrind.parent.parent / "libexec/valgrind",
                   valgrind.parent.parent / "lib/valgrind"}
    if os.environ.get("VALGRIND_LIB"):
        directories = {Path(os.environ["VALGRIND_LIB"]).resolve()}
    engines = sorted({path.resolve() for directory in directories
                      for pattern in ("callgrind-*", "vgpreload_core-*", "vgpreload_callgrind-*")
                      for path in directory.glob(pattern) if path.is_file()})
    if not engines:
        raise RuntimeError("cannot fingerprint installed Callgrind engine and preload libraries")
    tools["callgrind"] = {str(path): digest(path.read_bytes()) for path in engines}
    if os.environ.get("GUNGRAUN_RUNNER"):
        path = Path(os.environ["GUNGRAUN_RUNNER"]).resolve()
        tools["runner_override"] = {"path": str(path), "sha256": digest(path.read_bytes())}
    return tools


def source_fingerprint():
    paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "build.rs",
             ROOT / ".cargo/config.toml", ROOT / "tools/native_source.py",
             ROOT / "benches/performance_runs/pike_native.py"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        paths.extend(path for path in (ROOT / "crates" / crate).rglob("*")
                     if path.is_file() and "target" not in path.parts)
    paths.extend(path for path in PACKAGE.rglob("*")
                 if path.is_file() and path.suffix in (".rs", ".py", ".toml", ".lock")
                 and not any(part in ("target", "results", "__pycache__") for part in path.parts))
    return {str(path.relative_to(ROOT)): digest(path.read_bytes())
            for path in sorted(set(paths))}


def raw_instructions(home):
    records = []
    for path in sorted(home.rglob("*")):
        if not path.is_file() or ".out" not in path.name:
            continue
        events = None
        summary = None
        data = path.read_bytes()
        lines = data.decode().splitlines()
        for line in lines:
            if line.startswith("events:"):
                events = line.split()[1:]
            elif line.startswith("summary:"):
                summary = line.split()[1:]
        if events and summary and "Ir" in events:
            commands = [line.removeprefix("cmd:").strip()
                        for line in lines if line.startswith("cmd:")]
            header = []
            for line in data.splitlines(keepends=True):
                if line.startswith((b"ob=", b"fl=", b"fn=")):
                    break
                header.append(line)
            records.append({"profile": str(path.relative_to(home)), "commands": commands,
                            "sha256": digest(data),
                            "header_sha256": digest(b"".join(header)),
                            "Ir": int(summary[events.index("Ir")])})
    return records


def oracle_log_fingerprint(directory, instructions):
    directory = directory.resolve()
    paths = [directory / "run.log"]
    paths.extend(directory / "gungraun" / record["profile"] for record in instructions)
    paths = [paths[0], *(path.with_suffix(".log") for path in paths[1:])]
    if len(set(paths)) != len(paths):
        raise ValueError("duplicate oracle log paths")
    logs = {}
    for path in paths:
        if path.is_symlink() or not path.resolve().is_relative_to(directory):
            raise ValueError("oracle log escapes the retained result directory")
        logs[str(path.relative_to(directory))] = digest(path.read_bytes())
    return logs


def verify_count_oracle(directory, instructions, recorded_logs):
    if oracle_log_fingerprint(directory, instructions) != recorded_logs:
        raise ValueError("retained oracle log SHA256 scope differs")
    text = (directory / "run.log").read_text()
    if ("Gungraun result: Ok." not in text
            or any(marker in text for marker in ("panicked at", "assertion `", "Gungraun result: Err"))):
        raise ValueError("native Count oracle invocation did not complete successfully")
    headings = list(re.finditer(
        r"^focused::focused::(regexity|reference) count:\(setup\(Operation :: Count\)\)$",
        text, re.MULTILINE,
    ))
    if len(headings) != 2 or {match[1] for match in headings} != {"regexity", "reference"}:
        raise ValueError("native Count oracle requires independent paired engine reports")
    haystack = (directory / "haystack.txt").read_bytes()
    boundaries = {0}
    offset = 0
    for char in haystack.decode():
        offset += len(char.encode())
        boundaries.add(offset)
    signatures = []
    for index, heading in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        section = text[heading.end():end]
        counts = re.findall(r"^FOCUSED_PARITY Count regexity=(\d+) reference=(\d+)$",
                            section, re.MULTILINE)
        spans = re.findall(r"^FOCUSED_SPANS regexity=(\[.*\]) reference=(\[.*\])$",
                           section, re.MULTILINE)
        if len(counts) != 1 or len(spans) != 1 or counts[0][0] != counts[0][1]:
            raise ValueError("native Count and ordered-span certificates missing/conflicting")
        actual, expected = (ast.literal_eval(value) for value in spans[0])
        if (actual != expected or not isinstance(actual, list)
                or len(actual) != int(counts[0][0])):
            raise ValueError("native Count and ordered-span totals disagree")
        previous = None
        for span in actual:
            if (not isinstance(span, tuple) or len(span) != 2
                    or any(type(value) is not int for value in span)
                    or span[0] not in boundaries or span[1] not in boundaries
                    or span[0] > span[1]
                    or (previous is not None and (
                        span[0] < previous[1] or span[0] <= previous[0]))):
                raise ValueError("invalid native ordered UTF-8 match spans")
            previous = span
        signatures.append((int(counts[0][0]), actual))
    if signatures[0] != signatures[1]:
        raise ValueError("paired native oracle reports disagree")
    for record in instructions:
        path = directory / "gungraun" / Path(record["profile"]).with_suffix(".log")
        commands = re.findall(r"^==\d+== Command: (.+)$", path.read_text(), re.MULTILINE)
        if (len(commands) != 1 or len(record["commands"]) != 1
                or shlex.split(commands[0]) != shlex.split(record["commands"][0])):
            raise ValueError("Callgrind oracle log does not identify the measured invocation")


def prepare_artifact(args, metadata, env, target, output):
    build = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
             "--bench", "focused", "--no-run", "--message-format=json"]
    runtime_keys = {"FOCUSED_HAYSTACK", "FOCUSED_ITERATIONS", "GUNGRAUN_HOME"}
    identity = {
        "production_fingerprint": metadata["production_fingerprint"],
        "source_sha256": metadata["source_sha256"],
        "tools": tool_fingerprint(),
        "versions": {key: metadata[key] for key in
                     ("cargo", "rustc", "valgrind", "gungraun_runner")},
        "pattern": args.pattern, "compile_options": metadata["compile_options"],
        "build_command": build,
        "environment": {key: value for key, value in metadata["environment"].items()
                        if key not in runtime_keys},
    }
    target.mkdir(parents=True, exist_ok=True)
    # Cargo releases its own lock before we consume artifact messages. The same
    # collector lock must cover the build, metadata, hash and private ELF copy.
    with (target / ".focused-build.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if source_fingerprint() != identity["source_sha256"]:
            raise RuntimeError("source changed before build; results invalid")
        cached = args.compiled_artifact
        if cached is None:
            for candidate in sorted((target / ".focused-artifacts").glob("*/artifact.json")):
                record = json.loads(candidate.read_text())
                if record.get("build_identity") == identity:
                    cached = candidate
                    break
        if cached:
            artifact = json.loads(cached.read_text())
            if (artifact.get("schema") != "focused-private-elf-v2"
                    or artifact.get("build_identity") != identity
                    or artifact.get("build_identity_sha256") != identity_digest(identity)):
                raise RuntimeError("compiled artifact source/tool/environment/recipe identity differs")
            executable = (ROOT / artifact["path"]).resolve()
            if not executable.is_relative_to(target / ".focused-artifacts"):
                raise ValueError("compiled artifact is not a private executable for this target")
            if (executable.is_symlink() or not stat.S_ISREG(executable.lstat().st_mode)
                    or stat.S_IMODE(executable.stat().st_mode) != 0o555
                    or stat.S_IMODE(executable.parent.stat().st_mode) != 0o700):
                raise ValueError("compiled artifact requires a private 0700 directory and 0555 ELF")
            if digest(executable.read_bytes()) != artifact["sha256"]:
                raise RuntimeError("compiled artifact executable hash differs")
            stored = json.loads((executable.parent / "artifact.json").read_text())
            if stored != artifact:
                raise RuntimeError("compiled artifact differs from immutable snapshot metadata")
        else:
            with (output / "build.log").open("w") as log:
                result = subprocess.run(build, cwd=ROOT, env=env, text=True,
                                        stdout=subprocess.PIPE, stderr=log, check=False)
            if result.returncode:
                print((output / "build.log").read_text(), file=sys.stderr)
                raise subprocess.CalledProcessError(result.returncode, build)
            records = [json.loads(line) for line in result.stdout.splitlines()]
            artifacts = [record["executable"] for record in records
                         if record.get("reason") == "compiler-artifact"
                         and record["target"]["name"] == "focused" and record.get("executable")]
            generated = [Path(record["out_dir"]) / "pattern.rs" for record in records
                         if record.get("reason") == "build-script-executed"
                         and "regexity-focused-instructions" in record["package_id"]]
            if len(artifacts) != 1 or len(generated) != 1:
                raise RuntimeError("expected one focused executable and generated routing source")
            original = Path(artifacts[0]).resolve()
            if not original.is_relative_to(target):
                raise RuntimeError("Cargo executable is outside the requested target")
            snapshots = target / ".focused-artifacts"
            snapshots.mkdir(exist_ok=True)
            directory = Path(tempfile.mkdtemp(prefix=identity_digest(identity) + "-", dir=snapshots))
            executable = directory / original.name
            temporary = directory / "executable.tmp"
            shutil.copy2(original, temporary)
            executable_hash = digest(temporary.read_bytes())
            if executable_hash != digest(original.read_bytes()):
                raise RuntimeError("Cargo executable changed while snapshotting")
            temporary.chmod(0o555)
            temporary.replace(executable)
            artifact = {
                "schema": "focused-private-elf-v2",
                "path": str(executable.relative_to(ROOT)), "sha256": executable_hash,
                "pattern": args.pattern, "compile_options": metadata["compile_options"],
                "source_sha256": metadata["source_sha256"],
                "generated_source_sha256": digest(generated[0].read_bytes()),
                "cargo_artifact_path": str(original.relative_to(ROOT)),
                "build_identity": identity, "build_identity_sha256": identity_digest(identity),
            }
            atomic_json(directory / "artifact.json", artifact)
            (directory / "artifact.json").chmod(0o444)
            directory.chmod(0o700)
        if (source_fingerprint() != identity["source_sha256"]
                or tool_fingerprint() != identity["tools"]):
            raise RuntimeError("source or tools changed during build/snapshot; results invalid")
        atomic_json(output / "artifact.json", artifact)
        metadata["build_command"] = build
        metadata["artifact"] = artifact
        atomic_json(output / "provenance.json", metadata)
    return executable, artifact


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pattern", required=True)
    parser.add_argument("--haystack", type=Path, required=True)
    parser.add_argument("--regime", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--iterations", type=int, default=1)
    parser.add_argument("--operations", nargs="+",
                        choices=("is-match", "is_match", "find", "captures", "count"),
                        default=["is-match", "find", "captures", "count"])
    parser.add_argument("--target-dir", type=Path, default=PACKAGE / "target")
    parser.add_argument("--baseline-ref", default="1f46101dcaaa9fbea8a93d346768ffc6838b0c8c")
    parser.add_argument("--production-ref",
                        help="full committed production pin; permits byte-identical tool/data commits")
    parser.add_argument("--expected-source-fingerprint",
                        help="pike_native.production_fingerprint-v1 for the production pin")
    parser.add_argument("--compiled-artifact", type=Path,
                        help="reuse a verified artifact.json from this pattern's first input")
    parser.add_argument("--force-backend")
    parser.add_argument("--force-operation")
    parser.add_argument("--source-contract", choices=("cps-bound",), default="")
    args = parser.parse_args()
    if args.production_ref and not re.fullmatch(r"[0-9a-f]{40}", args.production_ref):
        parser.error("--production-ref must be a full committed source pin")
    production_ref = command(["git", "rev-parse", "--verify", "--end-of-options",
                              (args.production_ref or "HEAD") + "^{commit}"])
    require_committed_source(production_ref)
    production_sha = production_fingerprint()
    if args.production_ref and not args.expected_source_fingerprint:
        parser.error("--production-ref requires --expected-source-fingerprint")
    if args.expected_source_fingerprint and args.expected_source_fingerprint != production_sha:
        parser.error("expected production fingerprint differs")
    sources = source_fingerprint()
    if command(["git", "diff", "HEAD", "--", *sources]):
        parser.error("source and tooling must be committed before collection")
    if set(command(["git", "ls-files", "--", *sources]).splitlines()) != set(sources):
        parser.error("source and tooling must be tracked before collection")
    if args.iterations < 1:
        parser.error("--iterations must be positive")
    for name in (args.force_backend, args.force_operation):
        if name is not None and not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*", name):
            parser.error("forced backend names must be Rust identifiers")
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        parser.error("--output must be inside the repository")
    target = args.target_dir.resolve()
    if not target.is_relative_to(ROOT):
        parser.error("--target-dir must be inside the repository")
    output.mkdir(parents=True, exist_ok=False)
    data = args.haystack.read_bytes()
    data.decode("utf-8")
    haystack = output / "haystack.txt"
    haystack.write_bytes(data)
    env = os.environ.copy()
    env.update(FOCUSED_PATTERN=args.pattern, FOCUSED_HAYSTACK=str(haystack),
               FOCUSED_ITERATIONS=str(args.iterations),
               FOCUSED_FORCE_BACKEND=args.force_backend or "",
               FOCUSED_FORCE_OPERATION=args.force_operation or "",
               FOCUSED_SOURCE_CONTRACT=args.source_contract)
    compile_options = {"dialect": "Rust", "force_backend": args.force_backend,
                       "force_operation": args.force_operation,
                       "source_contract": args.source_contract}
    # Share compilation, but never share raw profiles across independent cells.
    env["CARGO_TARGET_DIR"] = str(target)
    home = output / "gungraun"
    env["GUNGRAUN_HOME"] = str(home)
    metadata = {
        "pattern": args.pattern, "dialect": "Rust", "regime": args.regime,
        "compile_options": compile_options,
        "iterations": args.iterations, "input_bytes": len(data),
        "input_sha256": digest(data), "original_input": str(args.haystack.resolve()),
        "matcher_commit": production_ref,
        "controller_commit": command(["git", "rev-parse", "HEAD"]),
        "production_ref": production_ref,
        "production_fingerprint": production_sha,
        "fingerprint_algorithm": "pike_native.production_fingerprint-v1",
        "expected_source_fingerprint": args.expected_source_fingerprint,
        "git_status": command(["git", "status", "--porcelain"]),
        "tracked_diff_sha256": digest(subprocess.check_output(["git", "diff", "HEAD"], cwd=ROOT)),
        "rustc": command(["rustc", "-vV"]), "cargo": command(["cargo", "-V"]),
        "valgrind": command(["valgrind", "--version"]),
        "gungraun_runner": command(["gungraun-runner", "--version"]),
        "platform": command(["uname", "-a"]),
        "cpu": Path("/proc/cpuinfo").read_text(),
        "environment": frozen_environment(env),
        "measurement": "Gungraun library function Ir; warm setup excluded; no subtraction",
        "source_sha256": source_fingerprint(),
        "engine_versions": {"regex": "1.13.1", "gungraun": "0.19.4"},
        "source_commits": {crate: command(["git", "log", "-1", "--format=%H", "--",
                                         f"crates/{crate}"])
                           for crate in ("regexity", "regexity_macros", "regexity_macros_impl")},
    }
    if (metadata["valgrind"] != "valgrind-3.26.0"
            or metadata["gungraun_runner"].split()[-1] != "0.19.4"):
        raise RuntimeError("require pinned Valgrind 3.26.0 and Gungraun 0.19.4")
    baseline = subprocess.run(
        ["git", "rev-parse", "--verify", "--end-of-options", args.baseline_ref + "^{commit}"],
        cwd=ROOT, text=True, capture_output=True, check=False,
    )
    if baseline.returncode and not re.fullmatch(r"[0-9a-f]{40}", args.baseline_ref):
        raise subprocess.CalledProcessError(baseline.returncode, baseline.args, stderr=baseline.stderr)
    metadata["baseline_matcher_commit"] = baseline.stdout.strip() if not baseline.returncode else args.baseline_ref
    metadata["baseline_comparison_available"] = baseline.returncode == 0
    production_paths = ["Cargo.toml", "Cargo.lock"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        production_paths.extend((f"crates/{crate}/src", f"crates/{crate}/Cargo.toml"))
    metadata["baseline_production_identical_to_pin"] = None
    if metadata["baseline_comparison_available"]:
        comparison = subprocess.run(
            ["git", "diff", "--quiet", metadata["baseline_matcher_commit"], "--", *production_paths],
            cwd=ROOT, check=False,
        )
        if comparison.returncode not in (0, 1):
            raise subprocess.CalledProcessError(comparison.returncode, comparison.args)
        untracked = command(["git", "ls-files", "--others", "--exclude-standard", "--",
                             *production_paths])
        metadata["baseline_production_identical_to_pin"] = (
            comparison.returncode == 0 and not untracked)
    metadata_path = output / "provenance.json"
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    operations = list(dict.fromkeys(op.replace("-", "_") for op in args.operations))
    executable, artifact = prepare_artifact(args, metadata, env, target, output)
    metadata["executables"] = {executable.name: artifact["sha256"]}
    filtered_invocations = [[str(executable), f"*::{op}", "--save-summary=json",
                             "--nocapture", "--home", str(home)]
                            for op in operations]
    batch = set(operations) == {"is_match", "find", "captures", "count"}
    batch_invocation = [str(executable), "--save-summary=json", "--nocapture",
                        "--home", str(home)]
    metadata["commands"] = [batch_invocation] if batch else filtered_invocations
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    returncode = 0
    metadata["operation_exit_codes"] = {}
    metadata["executable_guards"] = []

    def measured(invocation, log):
        def guard():
            require_committed_source(production_ref)
            actual = digest(executable.read_bytes())
            valid = (actual == artifact["sha256"]
                     and stat.S_IMODE(executable.stat().st_mode) == 0o555
                     and stat.S_IMODE(executable.parent.stat().st_mode) == 0o700
                     and source_fingerprint() == metadata["source_sha256"]
                     and tool_fingerprint() == artifact["build_identity"]["tools"]
                     and digest(haystack.read_bytes()) == metadata["input_sha256"])
            metadata["executable_guards"].append({"sha256": actual, "valid": valid})
            atomic_json(metadata_path, metadata)
            if not valid:
                raise RuntimeError("executable/source/tools/input changed; results invalid")
        guard()
        result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                stderr=subprocess.STDOUT, check=False)
        guard()
        return result

    with (output / "run.log").open("w") as log:
        if batch:
            result = measured(batch_invocation, log)
            metadata["batch_exit_code"] = result.returncode
            if result.returncode:
                # Keep failed batch profiles separate so isolated operations
                # can still produce independently attributable complete pairs.
                if home.exists():
                    home.rename(output / "gungraun-batch-failure")
                metadata["commands"].extend(filtered_invocations)
                batch = False
            else:
                metadata["operation_exit_codes"] = dict.fromkeys(operations, 0)
        if not batch:
            for operation, invocation in zip(operations, filtered_invocations, strict=True):
                result = measured(invocation, log)
                metadata["operation_exit_codes"][operation] = result.returncode
                if result.returncode:
                    returncode = result.returncode
    metadata["exit_code"] = returncode
    metadata["source_unchanged"] = metadata["source_sha256"] == source_fingerprint()
    metadata["executable_unchanged"] = all(
        guard["valid"] for guard in metadata["executable_guards"])
    lock = PACKAGE / "Cargo.lock"
    if lock.exists():
        shutil.copy2(lock, output / "Cargo.lock")
        metadata["lock_sha256"] = digest(lock.read_bytes())
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    instructions = raw_instructions(home)
    metadata["oracle_logs"] = oracle_log_fingerprint(output, instructions)
    metadata["profile_executable_verified"] = bool(instructions) and all(
        record["commands"] and all(
            cmd == str(executable) or cmd.startswith(str(executable) + " ")
            for cmd in record["commands"])
        for record in instructions)
    (output / "instructions.json").write_text(json.dumps(instructions, indent=2) + "\n")
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    if returncode:
        print((output / "run.log").read_text(), file=sys.stderr)
        return returncode
    if not metadata["source_unchanged"]:
        raise RuntimeError("source changed during measurement; results invalid")
    if not metadata["profile_executable_verified"]:
        raise RuntimeError("raw profile command does not identify the private executable")
    if len(instructions) != 2 * len(operations):
        raise RuntimeError(f"expected {2 * len(operations)} raw profiles, found {len(instructions)}")
    print(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
