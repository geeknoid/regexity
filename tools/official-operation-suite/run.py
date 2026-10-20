#!/usr/bin/env python3
"""Exact original native operation jobs. Inventory is never measurement evidence."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
APPROVED = "657bbb308329feb985fe7806116f47c881593a59"
BENCHES = ROOT / "crates/regexity/benches"
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
sys.path.insert(0, str(ROOT / "tools/official-api-suite"))
from native_source import (
    FrozenSource, add_stage_arguments, configure_stage, digest, environment,
    instruction_count, locked, production_fingerprint, require_committed_source, save, sha, PRODUCTION,
)
from native_region_artifact import profile_header_sha256
from build_snapshot import GeneratedSource

TARGETS = {"performance": ("performance", 64), "reverse_gungraun": ("reverse", 96),
           "regime_matrix": ("regime", 154)}
REGIMES = ("short-miss", "long-miss", "short-dense", "long-dense",
           "long-sparse", "long-early", "long-late")


class OperationSource(GeneratedSource):
    def snapshot_generated(self, directory, name):
        return retain_generated(directory / f"{name}-build.log", directory, "native")


def selectors(target):
    text = (BENCHES / f"{target}.rs").read_text()
    if target == "performance":
        customer = (BENCHES / "customer_suite.rs").read_text()
        customer = customer.split("pub static SCENARIOS:", 1)[1].split("// ----- non-UTF", 1)[0]
        curated = (ROOT / "crates/regexity_bench_corpus/fixtures/manifest.rs").read_text()
        names = re.findall(r'\bname: "([^"]+)"', customer + curated)
        names.append("bytes/png-signature")
    elif target == "regime_matrix":
        table = text.split("const PATTERNS:", 1)[1].split("\n];", 1)[0]
        names = [f"{name}/{regime}" for name in re.findall(r'\bname: "([^"]+)"', table)
                 for regime in REGIMES]
    else:
        table = text.split("const CASES:", 1)[1].split("\n];", 1)[0]
        entries = re.findall(
            r'\b(case|class_case)!\(\s*"([^"]+)"\s*,\s*([0-9_]+)', table)
        names = [name if kind == "case" else f"{name}-{int(length.replace('_', ''))}"
                 for kind, name, length in entries]
    if len(names) != TARGETS[target][1] or len(names) != len(set(names)):
        raise ValueError(f"complete original registry changed: {target}: {len(names)}")
    return names


def sources():
    paths = [BENCHES / f"{target}.rs" for target in TARGETS]
    paths += [BENCHES / name for name in
              ("customer_suite.rs", "instruction_label.rs", "gungraun_config.rs")]
    paths += [ROOT / "tools/features-warmed/src/parity.rs"]
    paths += [ROOT / "benches/performance_runs/native_source_inventory.json"]
    paths += [ROOT / "tools/official-api-suite/build_snapshot.py"]
    paths += [path for path in (ROOT / "crates/regexity_bench_corpus").rglob("*")
              if path.is_file()]
    return tuple(sorted(paths))


def verify_original_sources():
    corpus = "crates/regexity_bench_corpus"
    original_paths = set(subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", APPROVED, "--", corpus],
        cwd=ROOT, text=True).splitlines())
    current_paths = {str(path.relative_to(ROOT)) for path in (ROOT / corpus).rglob("*")
                     if path.is_file()}
    if not original_paths or current_paths != original_paths:
        raise ValueError("original corpus source/fixture membership changed")
    original_paths.update(str(path.relative_to(ROOT)) for path in sources()
                          if path.is_relative_to(BENCHES))
    for relative in sorted(original_paths):
        original = subprocess.check_output(["git", "show", f"{APPROVED}:{relative}"], cwd=ROOT)
        if (ROOT / relative).read_bytes() != original:
            raise ValueError(f"original source contract changed: {relative}")


def inventory():
    verify_original_sources()
    declared_path = ROOT / "benches/performance_runs/native_source_inventory.json"
    declared = json.loads(declared_path.read_text())
    rows = []
    for target in TARGETS:
        for index, selector in enumerate(selectors(target)):
            engines = ("ours",) if target == "reverse_gungraun" else ("ours", "regex")
            rows.append({
                "target": target, "index": index, "selector": selector,
                "engines": list(engines), "status": "unrun",
                "Ir": None, "parity": "unrun", "repetitions": 1,
                "lifecycle": "cold_first_call" if target == "regime_matrix" else "original_warm",
                "reference_contract": ("separate_equivalent_regex_oracle_not_official_timing_arm"
                                       if target == "reverse_gungraun" else "original_regex_arm"),
            })
    return {
        "schema": "regexity-official-operation-suite-inventory-v1",
        "approved_production_ref": APPROVED, "jobs": len(rows),
        "official_timed_arms": sum(len(row["engines"]) for row in rows),
        "rows": rows, "global_coverage_complete": False,
        "all_win": False, "measurement": "unrun; no retired-instruction claims",
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sources()},
        "official_targets": [{
            "target": contract["name"], "contract": contract,
            "status": "collector_ready_unrun" if contract["name"] in TARGETS
                      else "outside_owned_scope_unmeasured",
            "Ir": None,
        } for contract in declared["targets"]],
        "declared_inventory_sha256": sha(declared_path.read_bytes()),
    }


def attestation(log):
    values = [json.loads(line.removeprefix("OPERATION_INPUT "))
              for line in log.read_text().splitlines() if line.startswith("OPERATION_INPUT ")]
    if len(values) != 1:
        raise ValueError("native process must identify exactly one actual input")
    return values[0]


def checked_run(invocation, env, log):
    with log.open("w") as stream:
        result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=stream,
                                stderr=subprocess.STDOUT, check=False)
    if result.returncode:
        raise RuntimeError(f"native invocation failed ({result.returncode}): {log}")


def smoke_snapshot(binary, output):
    data = binary.read_bytes()
    path = output / f"{binary.name}-{sha(data)}"
    if path.exists():
        if path.is_symlink() or sha(path.read_bytes()) != sha(data):
            raise ValueError("existing smoke snapshot differs from immutable ELF")
    else:
        with path.open("xb") as stream:
            stream.write(data)
        path.chmod(0o555)
    return path


def retain_generated(log, output, label):
    result = {}
    destination = output / f"generated-{label}"
    destination.mkdir()
    records = [json.loads(line) for line in log.read_text().splitlines() if line.startswith("{")]
    directories = {Path(record["out_dir"]) for record in records
                   if record.get("reason") == "build-script-executed"
                   and ("official-operation-suite" in record["package_id"]
                        or "corpus-source" in record["package_id"])}
    files = sorted(path for directory in directories for path in directory.iterdir()
                   if path.is_file() and path.name in
                   ("native_generated.rs", "original.rs", "resolver.rs", "input.bin"))
    if not any(path.name == "native_generated.rs" for path in files):
        raise ValueError("actual generated native matcher source missing")
    for index, path in enumerate(files):
        copied = destination / f"{index}-{path.name}"
        shutil.copyfile(path, copied)
        copied.chmod(0o444)
        result[str(copied.relative_to(ROOT))] = sha(copied.read_bytes())
    return result


def verify_files(records):
    for relative, expected in records.items():
        path = (ROOT / relative).resolve()
        if not path.is_relative_to(ROOT) or not path.is_file() or sha(path.read_bytes()) != expected:
            raise ValueError(f"missing/changed retained artifact: {relative}")


def smoke_identity(env):
    paths = set(sources())
    paths.update(path for path in PACKAGE.rglob("*")
                 if path.is_file() and "target" not in path.relative_to(PACKAGE).parts
                 and path.suffix in (".rs", ".py", ".toml", ".lock"))
    for relative in PRODUCTION:
        path = ROOT / relative
        if path.is_dir():
            paths.update(child for child in path.rglob("*") if child.is_file())
        elif path.is_file():
            paths.add(path)
    paths.update((ROOT / "tools/native_source.py",
                  ROOT / "benches/performance_runs/native_region_artifact.py",
                  ROOT / "benches/performance_runs/pike_native.py", ROOT / "build.rs"))
    relative = [str(path.relative_to(ROOT)) for path in sorted(paths)]
    if subprocess.check_output(["git", "diff", "HEAD", "--", *relative], cwd=ROOT):
        raise ValueError("commit all native collector sources before smoke")
    tracked = set(subprocess.check_output(
        ["git", "ls-files", "--", *relative], cwd=ROOT, text=True).splitlines())
    if tracked != set(relative):
        raise ValueError("uncommitted native smoke source paths")
    return {"source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes())
                              for path in paths},
            "environment": environment(env),
            "rustc_version": subprocess.check_output(["rustc", "-vV"], text=True),
            "cargo_version": subprocess.check_output(["cargo", "-V"], text=True)}


def collect(args):
    verify_original_sources()
    require_committed_source(args.production_ref)
    feature, _ = TARGETS[args.target]
    names = selectors(args.target)
    env = os.environ | {
        "CARGO_TARGET_DIR": str(args.target_dir), "CARGO_BUILD_JOBS": "1",
        "CARGO_PROFILE_RELEASE_DEBUG": "0", "CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG": "0",
        "RUSTC_WRAPPER": "", "REGEXITY_MUTANTS": "1",
        "REGEXITY_OPERATION_INDEX": str(args.case_index), "REGEXITY_OPERATION_ENGINE": "ours",
        "REGEXITY_OPERATION_INPUT": str(args.output / "input.bin"),
    }
    recipe = {
        "target": args.target, "index": args.case_index, "selector": names[args.case_index],
        "repetitions": 1, "source": "original callback/setup AST and actual facade-generated native Rust",
        "temperature": "cold" if feature == "regime" else "original assertions/warmup, unchanged order",
        "destruction": "original by-value drop retained inside callback boundary",
        "oracle": "dedicated separate process; full ordered spans/captures/count, not a measured warmup",
        "dialect_equivalence": "Pcre/Java EndZ reference uses same end anchor on terminal-newline-trimmed view; Java line assertions include Java line terminators",
    }
    guard = None if args.smoke else OperationSource(
        args, args.production_ref, PACKAGE, env, extra=sources())
    smoke_frozen = smoke_identity(env) if args.smoke else None
    if args.resume:
        if args.smoke:
            raise ValueError("smoke proof cannot be resumed as instruction evidence")
        record = json.loads((args.output / "measurement.json").read_text())
        guard.resume(record["source_identity"])
        if record["recipe"] != recipe:
            raise ValueError("resume original lifecycle/selector differs")
        verify_files(record["retained_sha256"])
        identity = attestation(args.output / "oracle.log")
        if record["input"] != identity or (
            identity["target"], identity["index"], identity["selector"]
        ) != (args.target, str(args.case_index), names[args.case_index]):
            raise ValueError("resume separate oracle/input selector differs")
        if sha((args.output / "input.bin").read_bytes()) != identity["input_sha256"]:
            raise ValueError("resume actual input differs")
        expected_engines = {"ours"} if feature == "reverse" else {"ours", "regex"}
        if set(record["profiles"]) != expected_engines:
            raise ValueError("resume is missing original native timed arms")
        guard.verify_binary(record["oracle_artifact"], recipe)
        expected_generated = dict(record["oracle_artifact"]["generated_source_sha256"])
        for engine, arm in record["profiles"].items():
            if arm["engine"] != engine or attestation(args.output / f"{engine}.log") != identity:
                raise ValueError("resume original arm/setup identity differs")
            arm_env = env | {"REGEXITY_OPERATION_ENGINE": arm["engine"]}
            arm_guard = OperationSource(args, args.production_ref, PACKAGE, arm_env, extra=sources())
            arm_guard.resume(arm["source_identity"])
            arm_guard.verify_binary(arm["artifact"], recipe)
            arm_guard.verify_profiles({"native": arm}, arm["artifact"])
            expected_generated.update(arm["artifact"]["generated_source_sha256"])
        if record["generated_sha256"] != expected_generated:
            raise ValueError("generated source evidence differs from exact native build snapshots")
        return record
    args.output.mkdir(mode=0o700, parents=True, exist_ok=False)
    save(args.output / "inventory.json", inventory())
    base = ["cargo", "build", "--release", "--manifest-path", str(PACKAGE / "Cargo.toml"),
            "--no-default-features", "--features", feature]
    if args.smoke:
        with locked(args.target_dir / ".native-source-snapshot.lock"):
            checked_run([*base, "--locked", "--message-format=json",
                         "--bin", "native_parity", "--bin", "native_smoke"], env,
                        args.output / "build.log")
            binary = smoke_snapshot(args.target_dir / "release/native_parity", args.output)
            generated = retain_generated(args.output / "build.log", args.output, "oracle")
        oracle_artifact = None
    else:
        binary, oracle_artifact = guard.build(
            [*base, "--locked", "--bin", "native_parity"], env, args.output / "oracle-artifact",
            "native_parity", recipe)
        guard.assert_frozen()
        generated = dict(oracle_artifact["generated_source_sha256"])
    oracle_log = args.output / "oracle.log"
    checked_run([str(binary)], env, oracle_log)
    identity = attestation(oracle_log)
    if identity["selector"] != names[args.case_index] or identity["target"] != args.target:
        raise ValueError("selected original input disagrees with complete registry")
    if identity["input_sha256"] != sha((args.output / "input.bin").read_bytes()):
        raise ValueError("actual retained input differs from native oracle input")
    certificates = [json.loads(line.removeprefix("OPERATION_ORACLE "))
                    for line in oracle_log.read_text().splitlines()
                    if line.startswith("OPERATION_ORACLE ")]
    if len(certificates) != 1:
        raise ValueError("missing isolated full native parity certificate")
    save(args.output / "certificate.json", certificates[0])
    profiles, invocations = {}, {"oracle": [str(binary)]}
    if args.smoke:
        for engine in (("ours",) if feature == "reverse" else ("ours", "regex")):
            arm_env = env | {"REGEXITY_OPERATION_ENGINE": engine}
            log = args.output / f"smoke-{engine}.log"
            with locked(args.target_dir / ".native-source-snapshot.lock"):
                checked_run([*base, "--locked", "--message-format=json", "--bin", "native_smoke"],
                            arm_env, args.output / f"build-smoke-{engine}.log")
                generated.update(retain_generated(args.output / f"build-smoke-{engine}.log",
                                                   args.output, engine))
                invocation = [str(smoke_snapshot(args.target_dir / "release/native_smoke", args.output))]
            checked_run(invocation, arm_env, log)
            if attestation(log) != identity:
                raise ValueError("native smoke and separate oracle input differ")
            invocations[engine] = invocation
    else:
        for engine in (("ours",) if feature == "reverse" else ("ours", "regex")):
            arm_env = env | {"REGEXITY_OPERATION_ENGINE": engine}
            arm_guard = OperationSource(args, args.production_ref, PACKAGE, arm_env, extra=sources())
            invocation = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                          "--no-default-features", "--features", feature,
                          "--bench", "operations", "--no-run"]
            arm_binary, artifact = arm_guard.build(
                invocation, arm_env, args.output / f"artifact-{engine}", "operations", recipe)
            generated.update(artifact["generated_source_sha256"])
            log, home = args.output / f"{engine}.log", args.output / engine
            invocations[engine] = arm_guard.profile(
                arm_binary, artifact, arm_env, home, log, "*::native")
            if attestation(log) != identity:
                raise ValueError("measured original setup and separate oracle input differ")
            raw = list(home.rglob("*.out"))
            if len(raw) != 1:
                raise ValueError("require one actual named-region raw profile per arm")
            data = raw[0].read_bytes()
            profile = {
                "engine": engine, "Ir": instruction_count(data, raw[0]),
                "profile": str(raw[0].relative_to(ROOT)), "profile_sha256": sha(data),
                "header_sha256": profile_header_sha256(data),
                "command": next(line for line in data.decode().splitlines() if line.startswith("cmd:")),
                "source_identity": arm_guard.identity, "artifact": artifact,
            }
            arm_guard.verify_profiles({"native": profile}, artifact)
            profiles[engine] = profile
        guard.assert_frozen()
    retained = {str(path.relative_to(ROOT)): sha(path.read_bytes())
                for path in args.output.rglob("*") if path.is_file()}
    if args.smoke and smoke_identity(env) != smoke_frozen:
        raise ValueError("native smoke source/tool/environment changed during execution")
    result = {
        "schema": "regexity-official-operation-suite-v1", "recipe": recipe,
        "status": "native_smoke_no_Ir" if args.smoke else "measured",
        "approved_production_ref": APPROVED,
        "production_fingerprint": production_fingerprint(),
        "source_identity": guard.identity if guard else None,
        "smoke_identity": smoke_frozen,
        "oracle_artifact": oracle_artifact, "input": identity, "profiles": profiles,
        "generated_sha256": generated, "retained_sha256": retained,
        "invocations": invocations, "environment": environment(env),
        "global_coverage_complete": False, "all_win": False,
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sources()},
        "rustc_version": subprocess.check_output(["rustc", "-vV"], text=True),
        "cargo_version": subprocess.check_output(["cargo", "-V"], text=True),
    }
    save(args.output / ("smoke.json" if args.smoke else "measurement.json"), result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--inventory", action="store_true")
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--case-index", type=int)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--resume", action="store_true")
    args = parser.parse_args()
    if args.inventory:
        print(json.dumps(inventory(), sort_keys=True, indent=2))
        return
    if args.print_source_fingerprint:
        print(production_fingerprint())
        return
    if args.target is None or args.case_index is None or args.output is None or args.target_dir is None:
        parser.error("require --target, --case-index, --output and --target-dir")
    if not 0 <= args.case_index < TARGETS[args.target][1]:
        parser.error("case index outside original native registry")
    for field in ("output", "target_dir"):
        path = getattr(args, field).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("private artifacts and targets must remain inside checkout target/")
        setattr(args, field, path)
    if not args.smoke:
        reference = configure_stage(parser, args)
        if reference != APPROVED:
            parser.error("only exact approved production pin is authorized")
    print(json.dumps(collect(args), sort_keys=True))


if __name__ == "__main__":
    main()
