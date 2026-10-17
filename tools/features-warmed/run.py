#!/usr/bin/env python3
"""Collect exact canonical feature workloads as warmed Gungraun named-region Ir."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
BASELINE = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
TOOL_RESOURCES = ROOT / "benches/performance_runs/sswork_pinned_tools.json"
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_region_artifact import build_lock, collect, focused, profile_header_sha256, snapshot, verify
sys.path.insert(0, str(ROOT / "tools"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, environment, stage_fields, writable_output


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def sources():
    paths = [ROOT / "Cargo.lock", ROOT / "Cargo.toml"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        paths.extend(p for p in (ROOT / "crates" / crate / "src").rglob("*") if p.is_file())
        paths.append(ROOT / "crates" / crate / "Cargo.toml")
    paths.extend(ROOT / "crates/regexity/benches" / name for name in
                 ("corpus.rs", "feature_cases.rs", "features.rs", "sherlock.txt",
                  "instruction_baseline.json"))
    paths.extend(p for p in PACKAGE.rglob("*") if p.is_file()
                 and p.suffix in (".rs", ".py", ".toml", ".lock"))
    paths.extend((ROOT / "benches/performance_runs/native_region_artifact.py",
                 ROOT / "tools/focused-instructions/run.py", TOOL_RESOURCES))
    return {str(p.relative_to(ROOT)): digest(p) for p in sorted(paths)}


def verify_region(row, artifact, restore=False):
    verify(artifact)
    verify_generated_sources(artifact["identity"]["generated_source_sha256"])
    if row["engine"] not in ("baseline", "reference") or type(row["index"]) is not int or not 0 <= row["index"] < 157:
        raise ValueError("invalid native region engine/case")
    attestation = row["attestation"]
    invocation = attestation["command"]
    selection = f"*::{row['engine']}::case{row['index']:03}"
    if len(invocation) < 2 or invocation[:2] != [artifact["path"], selection]:
        raise ValueError("native region engine/case selection differs")
    if any(attestation[key] != artifact["sha256"] for key in (
            "executable_sha256_before", "executable_sha256_after")):
        raise ValueError("region executable identity differs")
    archive = row.get("durable_raw_archive")
    if not archive or archive.get("elf_sha256") != artifact["sha256"]:
        raise ValueError("native region requires an ELF-bound durable raw archive")
    if archive:
        path = ROOT / archive["path"]
        if not path.resolve().is_relative_to(ROOT) or digest(path) != archive["sha256"]:
            raise ValueError("retained native archive changed")
        expected = {profile["path"]: profile["sha256"] for profile in attestation["profiles"]}
        expected[row["log"]] = row["log_sha256"]
        expected.update(row.get("oracle_logs", {}))
        with tarfile.open(path, "r:gz") as bundle:
            members = bundle.getmembers()
            if len(members) != len(expected) or {member.name for member in members} != set(expected):
                raise ValueError("native archive member set differs")
            for member in members:
                destination = ROOT / member.name
                if not destination.resolve().is_relative_to(ROOT):
                    raise ValueError("native archive member escapes checkout")
                stream = bundle.extractfile(member) if member.isfile() else None
                if stream is None:
                    raise ValueError("native archive contains a non-file member")
                data = stream.read()
                if hashlib.sha256(data).hexdigest() != expected[member.name]:
                    raise ValueError("native archive member bytes differ")
                if restore and not destination.exists():
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    with destination.open("xb") as restored:
                        restored.write(data)
    log = ROOT / row["log"]
    if digest(log) != row["log_sha256"]:
        raise ValueError("retained native run log changed")
    for relative, expected_hash in row.get("oracle_logs", {}).items():
        if digest(ROOT / relative) != expected_hash:
            raise ValueError("retained native oracle log changed")
    records = []
    for profile in attestation["profiles"]:
        path = ROOT / profile["path"]
        data = path.read_bytes()
        if digest(path) != profile["sha256"] or profile_header_sha256(data) != profile["header_sha256"]:
            raise ValueError("retained native profile changed")
        text = data.decode()
        command_line = next(line for line in text.splitlines() if line.startswith("cmd:"))
        if command_line != profile["command"]:
            raise ValueError("retained native profile command changed")
        command_parts = shlex.split(command_line.removeprefix("cmd:").strip())
        if not command_parts or command_parts[0] != artifact["path"]:
            raise ValueError("native profile command does not identify the immutable ELF")
        events = re.search(r"^events: (.+)$", text, re.M)
        summary = re.search(r"^summary: (.+)$", text, re.M)
        if not events or not summary or "Ir" not in events[1].split():
            raise ValueError("native profile lacks an Ir summary")
        instructions = int(summary[1].split()[events[1].split().index("Ir")])
        if instructions <= 0:
            raise ValueError("native profile Ir must be strictly positive")
        records.append(instructions)
    if row["exit_code"] == 0 and len(records) != 1:
        raise ValueError("successful region requires exactly one raw Ir profile")
    return records


def verify_native_parity(row, cell):
    inventory_certificate = cell["parity_certificate"]
    comparable = cell["reference_status"] == "parity"
    if comparable and (
            inventory_certificate["reference_status"] != "parity"
            or inventory_certificate["timed_pair_applicability"] != "applicable"
            or inventory_certificate["reference_answer"] != cell["reference_answer"]):
        raise ValueError("native inventory claims a timed pair outside its semantic intersection")
    if cell["reference_status"] not in ("parity", "unsupported-semantic"):
        raise ValueError("native reference compilation or semantics failed")
    certificates = []
    for relative in {row["log"], *row.get("oracle_logs", {})}:
        for line in (ROOT / relative).read_text().splitlines():
            if line.startswith("NATIVE_PARITY "):
                certificates.append(json.loads(line.removeprefix("NATIVE_PARITY ")))
    if not certificates:
        raise ValueError("native region lacks a retained operation-specific parity certificate")
    for certificate in certificates:
        contract = {
            "schema": "regexity-native-parity-v1", "scope": "warm-search",
            "index": cell["index"], "operation": cell["operation"],
            "input_sha256": cell["input_sha256"],
            "baseline_answer": cell["baseline_answer"],
            "expected": cell["expected"],
        }
        if any(certificate.get(key) != value for key, value in contract.items()):
            raise ValueError("native parity certificate contract differs")
        compact = {key: value for key, value in inventory_certificate.items()
                   if key not in ("baseline_observable", "reference_observable")}
        if certificate != compact:
            raise ValueError("retained native certificate differs from the raw inventory certificate")
        if cell["baseline_answer"] != cell["expected"]:
            raise ValueError("native source answer differs from its expected answer")
        if certificate["reference_status"] == "parity":
            signature = certificate.get("baseline_signature_sha256", "")
            if not isinstance(signature, str) or not re.fullmatch(r"[0-9a-f]{64}", signature):
                raise ValueError("native parity certificate lacks its operation signature")
            if certificate["reference_signature_sha256"] != signature:
                raise ValueError("native operation-specific observations differ")
            for engine in ("baseline", "reference"):
                observable = inventory_certificate[f"{engine}_observable"]
                encoded = json.dumps(observable, sort_keys=True, separators=(",", ":"),
                                     ensure_ascii=False).encode()
                if hashlib.sha256(encoded).hexdigest() != certificate[f"{engine}_signature_sha256"]:
                    raise ValueError("native observable signature differs from its retained payload")
        elif comparable or certificate["reference_status"] != "unsupported-semantic":
            raise ValueError("native reference compilation or semantics failed")
    return certificates


def verify_generated_sources(records):
    if not records:
        raise ValueError("native ELF lacks retained generated-source identities")
    for relative, expected in records.items():
        path = ROOT / relative
        if not path.resolve().is_relative_to(ROOT / "target") or digest(path) != expected:
            raise ValueError("native generated source changed or escaped the build directory")


def generated_sources(messages, target, env):
    directories = {Path(record["out_dir"]) for record in messages
                   if record.get("reason") == "build-script-executed"
                   and "regexity-features-warmed" in record["package_id"]}
    if len(directories) != 1:
        raise ValueError("native build lacks a unique generated recipe directory")
    directory = directories.pop().resolve()
    if not directory.is_relative_to(target):
        raise ValueError("native generated recipe directory escapes the target")
    records = {}
    with tempfile.TemporaryDirectory(prefix="native-generated-", dir=target) as temporary:
        subprocess.run([sys.executable, str(PACKAGE / "generate.py"), temporary],
                       cwd=ROOT, env=env, check=True)
        for name in ("metadata.rs", "benches.rs", "count_spans.rs", "native_snapshots.rs"):
            actual = directory / name
            if actual.read_bytes() != (Path(temporary) / name).read_bytes():
                raise ValueError(f"native compiled recipe differs from deterministic generation: {name}")
            records[str(actual.relative_to(ROOT))] = digest(actual)
    verify_generated_sources(records)
    return records


def verify_tool_pins(tools):
    resources = json.loads(TOOL_RESOURCES.read_text())["tools"]
    for name in ("cargo", "rustc", "rustc_driver", "valgrind", "gungraun-runner"):
        if tools[name]["sha256"] != resources[name]["sha256"]:
            raise ValueError(f"native tool differs from the pinned resource: {name}")
    engines = {Path(path).name: value for path, value in tools["callgrind"].items()}
    pinned = {Path(path).name: value for path, value in resources["callgrind"].items()}
    if len(engines) != len(tools["callgrind"]) or engines != pinned:
        raise ValueError("native Callgrind engine/preload hashes differ from pinned resources")
    if tools.get("runner_override", tools["gungraun-runner"])["sha256"] != resources["gungraun-runner"]["sha256"]:
        raise ValueError("native Gungraun runner override differs from pinned resources")


def checkpoint(output, metadata, regions, commit):
    metadata["regions"] = regions
    focused.atomic_json(output / "checkpoint.json", regions)
    focused.atomic_json(output / "provenance.json", metadata)
    if commit:
        paths = [output / name for name in (
            "checkpoint.json", "provenance.json", "inventory.json", "inventory.raw.json", "inventory.stdout",
            "inventory.stderr")]
        paths.extend(output / "raw" / f"{row['engine']}.case{row['index']:03}.tar.gz"
                     for row in regions)
        subprocess.run(["git", "add", "--", *(str(path) for path in paths)],
                       cwd=ROOT, check=True)
        staged = subprocess.check_output(["git", "diff", "--cached", "--name-only"], cwd=ROOT, text=True)
        allowed = {str(path.relative_to(ROOT)) for path in paths}
        if not set(staged.splitlines()).issubset(allowed):
            raise ValueError("refusing checkpoint commit with unrelated staged paths")
        if staged:
            subprocess.run([
                "git", "commit", "-m", "Checkpoint exact native regions and retained raw evidence",
                "-m", "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>",
            ], cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path,
                        default=ROOT / "benches/performance_runs/features_warmed")
    add_stage_arguments(parser)
    parser.add_argument("--profiles", type=Path, default=ROOT / "target/features-profiles")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/features-build")
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--commit-checkpoints", action="store_true")
    parser.add_argument("--reuse-compiled", action="store_true",
                        help="Reuse only an immutable source/tool/environment-identical ELF")
    parser.add_argument("--case-index", type=int, action="append",
                        help="Select an original zero-based source case; repeat for a subset")
    args = parser.parse_args()
    indices = sorted(set(args.case_index)) if args.case_index else list(range(157))
    if any(index < 0 or index >= 157 for index in indices):
        parser.error("--case-index must be in 0..156")
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    output = args.output.resolve()
    assert output.is_relative_to(ROOT)
    previous = None
    if args.resume:
        previous = json.loads((output / "provenance.json").read_text())
    else:
        writable_output(output / "provenance.json")
        if (output / "provenance.json").exists():
            parser.error("existing collection requires --resume")
    profile_root = args.profiles.resolve()
    assert profile_root.is_relative_to(ROOT / "target")
    if not args.resume and profile_root.exists():
        parser.error("use a fresh profile directory or --resume")
    target = args.target_dir.resolve()
    assert target.is_relative_to(ROOT / "target")
    output.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(target))
    env["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"]
    env.setdefault("VALGRIND_LIB", str(ROOT / "target/tools/installed/libexec/valgrind"))
    env.setdefault("GUNGRAUN_ENVS", "VALGRIND_LIB")
    guard = FrozenSource(args, reference, PACKAGE, env, extra=(
        Path(__file__), ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "tools/focused-instructions/run.py", TOOL_RESOURCES,
        *(ROOT / "crates/regexity/benches" / name for name in
          ("corpus.rs", "feature_cases.rs", "features.rs", "sherlock.txt",
           "instruction_baseline.json")),
    ))
    verify_tool_pins(focused.tool_fingerprint(env))
    if previous:
        guard.resume(previous["native_source_identity"])
        if previous["selected_case_indices"] != indices or previous["profile_root"] != str(profile_root):
            raise ValueError("resume selection or profile directory differs")
        if digest(output / "inventory.stdout") != previous["inventory_stdout_sha256"]:
            raise ValueError("retained native inventory output changed")
        if digest(output / "inventory.stderr") != previous["inventory_stderr_sha256"]:
            raise ValueError("retained native inventory diagnostics changed")
        verify_generated_sources(previous["inventory_generated_source_sha256"])
    manifest = str(PACKAGE / "Cargo.toml")
    build = ["cargo", "build", "--locked", "--release", "--manifest-path", manifest,
             "--bin", "inventory", "--message-format=json"]
    if previous:
        inventory = json.loads((output / "inventory.raw.json").read_text())
        if digest(output / "inventory.raw.json") != previous["inventory_sha256"]:
            raise ValueError("retained native inventory changed")
        inventory_generated = previous["inventory_generated_source_sha256"]
    else:
        with build_lock(target):
            guard.assert_frozen()
            with (output / "inventory.stderr").open("w") as stderr:
                result = subprocess.run(build, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                        stderr=stderr, text=True, check=True)
            messages = [json.loads(line) for line in result.stdout.splitlines()]
            inventory_generated = generated_sources(messages, target, env)
            binaries = [record["executable"] for record in messages
                        if record.get("reason") == "compiler-artifact"
                        and record["target"]["name"] == "inventory" and record.get("executable")]
            if len(binaries) != 1:
                raise ValueError("native inventory build lacks a unique executable")
            guard.assert_frozen()
            with (output / "inventory.stdout").open("w") as stdout, (
                    output / "inventory.stderr").open("a") as stderr:
                subprocess.run([binaries[0], *(str(index) for index in indices)],
                               cwd=ROOT, env=env, stdout=stdout, stderr=stderr, check=True)
            inventory = json.loads((output / "inventory.stdout").read_text())
            guard.assert_frozen()
    canonical = json.loads((ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    keys = {key for key in canonical["counts"] if key.startswith("features/")}
    assert len(inventory) == len(indices)
    assert {cell["index"] for cell in inventory} == set(indices)
    assert {cell["canonical_id"] for cell in inventory}.issubset(keys)
    if args.case_index is None:
        assert {cell["canonical_id"] for cell in inventory} == keys
    for cell in inventory:
        recipe = {
            "corpus": cell["corpus"], "operation": cell["operation"],
            "reps": cell["reps"], "flags": cell["flags"],
            "recipe_source_sha256": digest(ROOT / "crates/regexity/benches/corpus.rs"),
        }
        cell["input_recipe_sha256"] = hashlib.sha256(
            json.dumps(recipe, sort_keys=True).encode()).hexdigest()
    if not previous:
        focused.atomic_json(output / "inventory.json", inventory)
        focused.atomic_json(output / "inventory.raw.json", inventory)
    before = sources()
    tracked_sources = set(command(["git", "ls-files"]).splitlines())
    assert set(before).issubset(tracked_sources), (
        "measurement source must be committed, including Cargo's src/bin helpers")
    production_paths = [
        "crates/regexity/src", "crates/regexity_macros/src",
        "crates/regexity_macros_impl/src",
    ]
    if args.stage == "baseline":
        assert not command(["git", "diff", BASELINE, "--", *production_paths]), (
            "baseline collection requires unmodified production source")
    metadata = {
        "stage": args.stage,
        "production_ref": reference,
        "native_source_identity": guard.identity,
        "final_combined": None,
        "baseline_production_commit": BASELINE,
        "measured_commit": reference,
        "controller_commit": command(["git", "rev-parse", "HEAD"]),
        "source_controller_commit": (
            previous["source_controller_commit"] if previous
            else command(["git", "rev-parse", "HEAD"])),
        "selected_case_indices": indices,
        "profile_root": str(profile_root),
        "inventory_sha256": digest(output / "inventory.raw.json"),
        "inventory_stdout_sha256": digest(output / "inventory.stdout"),
        "inventory_stderr_sha256": digest(output / "inventory.stderr"),
        "inventory_generated_source_sha256": inventory_generated,
        "environment": environment(env),
        "selection_complete": len(indices) == 157,
        "campaign_complete": False,
        "scope": "157 exact warmed feature recipes; not the complete native operation denominator",
        "unresolved_scope": [
            "native registry source re-enumeration including changed P12",
            "separate cold operation collection",
            "timing-equivalent streaming counterparts where available",
            "existing customer-suite paired streaming wrappers require their own exact target collector",
        ],
        "named_ref": command(["git", "symbolic-ref", "--short", "HEAD"]),
        "git_status": command(["git", "status", "--porcelain"]),
        "source_sha256": before,
        "rustc": command(["rustc", "-vV"]),
        "cargo": command(["cargo", "-V"]),
        "valgrind": subprocess.check_output(["valgrind", "--version"], env=env, text=True).strip(),
        "gungraun_runner": subprocess.check_output(
            ["gungraun-runner", "--version"], env=env, text=True).strip(),
        "regex_version": "1.13.1",
        "measurement": "Raw Gungraun warmed named library-region Ir; no subtraction or wall time",
        "setup_excluded": "Corpus materialization, regex compilation, both engine lazy warm-up, allocations of Input",
        "backend": "native; no forced-backend substitution",
        "input_recipe_source_sha256": digest(ROOT / "crates/regexity/benches/corpus.rs"),
        "feature_source_sha256": digest(ROOT / "crates/regexity/benches/feature_cases.rs"),
        "host": command(["uname", "-a"]),
        "valgrind_source_url": "https://sourceware.org/pub/valgrind/valgrind-3.26.0.tar.bz2",
        "valgrind_source_sha256": "8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7",
    }
    invocation = ["cargo", "bench", "--locked", "--manifest-path", manifest,
                  "--bench", "features_warmed", "--no-run", "--message-format=json"]
    metadata["build_command"] = invocation
    identity = {"source_sha256": before, "build_command": invocation,
                "native_source_identity": guard.identity, "environment": environment(env)}
    cache_key = focused.identity_digest(identity)
    cache = target / ".features-artifacts" / cache_key
    with build_lock(Path(env["CARGO_TARGET_DIR"])):
        guard.assert_frozen()
        if previous:
            artifact = previous["artifact"]
        elif args.reuse_compiled and (cache / "receipt.json").exists():
            artifact = json.loads((cache / "receipt.json").read_text())
        else:
            with (output / "build.log").open("w") as log:
                result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                       stderr=log, text=True, check=False)
            if result.returncode:
                raise subprocess.CalledProcessError(result.returncode, invocation)
            messages = [json.loads(line) for line in result.stdout.splitlines()]
            binaries = [record["executable"] for record in messages
                        if record.get("reason") == "compiler-artifact"
                        and record["target"]["name"] == "features_warmed"
                        and record.get("executable")]
            if len(binaries) != 1 or before != sources():
                raise RuntimeError("feature build lacks unique executable or frozen sources")
            generated = generated_sources(messages, target, env)
            artifact = snapshot(binaries[0], cache, {
                **identity, "generated_source_sha256": generated,
            })
            focused.atomic_json(cache / "receipt.json", artifact)
        verify(artifact)
        recipe_identity = {key: value for key, value in artifact["identity"].items()
                           if key != "generated_source_sha256"}
        verify_generated_sources(artifact["identity"]["generated_source_sha256"])
        if recipe_identity != identity or artifact["tools"] != focused.tool_fingerprint(env):
            raise ValueError("cached native ELF source/tool/environment identity differs")
        guard.assert_frozen()
    metadata["artifact"] = artifact
    regions = previous["regions"] if previous else []
    contracts = {cell["index"]: cell for cell in inventory}
    for row in regions:
        if row["index"] not in contracts:
            raise ValueError("resume region is outside the selected native contracts")
        verify_region(row, artifact, restore=True)
        verify_native_parity(row, contracts[row["index"]])
    if len({(row["index"], row["engine"]) for row in regions}) != len(regions):
        raise ValueError("duplicate native region checkpoints")
    checkpoint(output, metadata, regions, args.commit_checkpoints)
    completed = {(row["index"], row["engine"]) for row in regions}
    for cell in inventory:
        engines = ["baseline"]
        if cell["reference_status"] in ("parity", "semantic-mismatch"):
            engines.append("reference")
        for engine in engines:
            if (cell["index"], engine) in completed:
                continue
            name = f"{engine}.case{cell['index']:03}"
            home = profile_root / name
            log = output / f"{name}.log"
            invocation = [artifact["path"], f"*::{engine}::case{cell['index']:03}",
                          "--save-summary=json", "--nocapture", "--home", str(home)]
            guard.assert_frozen()
            verify_generated_sources(artifact["identity"]["generated_source_sha256"])
            code, attestation = collect(artifact, invocation, env, log, home)
            guard.assert_frozen()
            row = {"index": cell["index"], "engine": engine,
                   "exit_code": code, "attestation": attestation,
                   "log": str(log.relative_to(ROOT)), "log_sha256": digest(log),
                   "oracle_logs": {str(path.relative_to(ROOT)): digest(path)
                                   for path in sorted(home.rglob("*.log"))}}
            raw = output / "raw" / f"{name}.tar.gz"
            raw.parent.mkdir(parents=True, exist_ok=True)
            temporary = raw.with_suffix(".tmp")
            with tarfile.open(temporary, "w:gz") as bundle:
                for path in [log, *(ROOT / profile["path"] for profile in attestation["profiles"]),
                             *(ROOT / relative for relative in row["oracle_logs"])]:
                    bundle.add(path, arcname=str(path.relative_to(ROOT)), recursive=False)
            temporary.replace(raw)
            row["durable_raw_archive"] = {
                "path": str(raw.relative_to(ROOT)), "sha256": digest(raw),
                "elf_sha256": artifact["sha256"],
            }
            regions.append(row)
            try:
                verify_region(row, artifact)
                row["parity_certificates"] = verify_native_parity(row, cell)
            except ValueError as error:
                row["validation_error"] = str(error)
                checkpoint(output, metadata, regions, args.commit_checkpoints)
                raise
            checkpoint(output, metadata, regions, args.commit_checkpoints)
            print(name, code, flush=True)
    metadata["regions"] = regions
    metadata["exit_code"] = 0 if all(row["exit_code"] == 0 for row in regions) else 1
    metadata["source_unchanged"] = before == sources()
    metadata["tools_unchanged"] = artifact["tools"] == focused.tool_fingerprint(env)
    metadata["executables_sha256"] = {artifact["path"]: artifact["sha256"]}
    records = {}
    for row in regions:
        if row["exit_code"] != 0:
            continue
        verify_region(row, artifact)
        verify_native_parity(row, contracts[row["index"]])
        profile = row["attestation"]["profiles"][0]
        path = ROOT / profile["path"]
        data = path.read_bytes()
        text = data.decode()
        events = re.search(r"^events: (.+)$", text, re.M)
        summary = re.search(r"^summary: (.+)$", text, re.M)
        relative = str(path.relative_to(profile_root))
        key = (row["engine"], row["index"])
        assert key not in records, (key, relative)
        records[key] = {
            "Ir": int(summary[1].split()[events[1].split().index("Ir")]),
            "profile": relative, "profile_sha256": digest(path),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in text.splitlines() if line.startswith("cmd:")),
        }
    cells = []
    original_baselines = {}
    if args.stage != "baseline":
        original_baselines = {
            row["canonical_id"]: row["baseline1f"]
            for row in json.loads(
                (ROOT / "benches/performance_runs/features_warmed/results.json").read_text())
        }
    for original in inventory:
        cell = dict(original)
        index = cell["index"]
        measured = records.get(("baseline", index))
        if args.stage != "baseline":
            cell["baseline1f"] = original_baselines[cell["canonical_id"]]
            cell[args.stage] = measured
        else:
            cell["baseline1f"] = measured
        cell["current_regex"] = records.get(("reference", index))
        cell["final_combined"] = None
        cell["historical_process_subtracted_Ir_not_comparable"] = canonical["counts"][cell["canonical_id"]]
        cell["region_outcomes"] = [row for row in regions if row["index"] == index]
        cell["status"] = ("measured" if measured and measured["Ir"] > 0
                          and cell["baseline_status"] == "parity" and all(
            row["exit_code"] == 0 for row in cell["region_outcomes"]) else "measurement-failure")
        cell["paired_status"] = (
            "matched" if cell["status"] == "measured" and cell["reference_status"] == "parity"
            and cell["current_regex"] and cell["current_regex"]["Ir"] > 0
            else "unpaired-or-failed")
        cells.append(cell)
    metadata["totals"] = {
        "canonical_source_cells": len(cells),
        "baseline_regions" if args.stage == "baseline" else f"{args.stage}_regions":
            sum(c["baseline1f" if args.stage == "baseline" else args.stage] is not None
                for c in cells),
        "baseline_expected_parity": sum(c["baseline_status"] == "parity" for c in cells),
        "reference_regions": sum(c["current_regex"] is not None for c in cells),
        "reference_parity": sum(c["reference_status"] == "parity" for c in cells),
        "unsupported_semantic": sum(c["reference_status"] == "unsupported-semantic" for c in cells),
        "reference_compile_failure": sum(c["reference_status"] == "compile-failure" for c in cells),
        "reference_semantic_mismatch": sum(c["reference_status"] == "semantic-mismatch" for c in cells),
        "paired_positive_ir": sum(c["paired_status"] == "matched" for c in cells),
        "strict_wins": sum(
            c["paired_status"] == "matched"
            and c["baseline1f" if args.stage == "baseline" else args.stage]["Ir"] < c["current_regex"]["Ir"]
            for c in cells),
        "ties": sum(
            c["paired_status"] == "matched"
            and c["baseline1f" if args.stage == "baseline" else args.stage]["Ir"] == c["current_regex"]["Ir"]
            for c in cells),
        "losses": sum(
            c["paired_status"] == "matched"
            and c["baseline1f" if args.stage == "baseline" else args.stage]["Ir"] > c["current_regex"]["Ir"]
            for c in cells),
        "cold_cells_measured": 0,
    }
    (output / "results.json").write_text(json.dumps(cells, indent=2) + "\n")
    (output / "provenance.json").write_text(json.dumps(metadata, indent=2) + "\n")
    assert metadata["exit_code"] == 0, "Gungraun collection failed; inspect retained region logs"
    assert metadata["source_unchanged"], "source changed during collection"
    assert metadata["tools_unchanged"], "tools changed during collection"
    assert metadata["totals"][
        "baseline_regions" if args.stage == "baseline" else f"{args.stage}_regions"] == len(indices)
    guard.assert_frozen()
    assert metadata["totals"]["reference_regions"] == sum(
        c["reference_status"] in ("parity", "semantic-mismatch") for c in cells)
    subprocess.run(
        [sys.executable, str(PACKAGE / "export_inputs.py"), "--output", str(output)],
        cwd=ROOT, env=env, check=True,
    )
    guard.assert_frozen()
    metadata = json.loads((output / "provenance.json").read_text())
    focused.atomic_json(output / "provenance.json", metadata)
    exported = json.loads((output / "results.json").read_text())
    compact_cells = []
    prefix = ("baseline" if args.stage == "baseline" else
              "family_candidate" if args.stage == "candidate" else "final")
    for cell in exported:
        measured = cell["baseline1f" if args.stage == "baseline" else args.stage]
        reference_region = cell["current_regex"]
        parity = ("not_run" if cell["status"] != "measured" else
                  "matched" if cell["reference_status"] == "parity" else
                  "mismatch" if cell["reference_status"] == "semantic-mismatch" else
                  "source_expected_only")
        compact = stage_fields(
            args.stage, cell, measured["Ir"] if measured else None,
            reference_region["Ir"] if reference_region else None, artifact,
            {"regexity": measured, "reference": reference_region}, parity,
        )
        compact.update({
            "id": cell["canonical_id"], "family": "features",
            "iterations": cell["reps"], "comparison_stage": args.stage,
            "baseline_regexity_ir": cell["baseline1f"]["Ir"],
            f"{prefix}_reference_ir": reference_region["Ir"] if reference_region else None,
            f"{prefix}_status": cell["status"], "parity": parity,
            "reference_comparison": cell["reference_status"],
            "parity_evidence": {key: cell[key] for key in (
                "expected", "baseline_answer", "reference_answer",
                "baseline_status", "reference_status")},
        })
        compact_cells.append(compact)
    focused.atomic_json(output / "measurements.json", {
        "schema": "regexity-cell-results-v1", "stage": args.stage,
        "comparison_stage": args.stage, "production_ref": args.production_ref,
        "production_fingerprint": guard.identity["production_fingerprint"],
        "native_source_identity": guard.identity,
        "provenance": json.loads((output / "provenance.json").read_text()),
        "cells": compact_cells, "final_combined": None,
    })
    if args.commit_checkpoints:
        paths = [path for path in output.iterdir() if path.is_file()
                 and path.suffix == ".json"]
        paths.extend((output / "inputs").glob("*.bin.gz"))
        subprocess.run(["git", "add", "--", *(str(path) for path in paths)], cwd=ROOT, check=True)
        staged = command(["git", "diff", "--cached", "--name-only"])
        if not set(staged.splitlines()).issubset({str(path.relative_to(ROOT)) for path in paths}):
            raise ValueError("refusing final commit with unrelated staged paths")
        if staged:
            subprocess.run([
                "git", "commit", "-m", "Retain completed native selection reports and exact inputs",
                "-m", "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>",
            ], cwd=ROOT, check=True)
    print(json.dumps(metadata["totals"], indent=2))


if __name__ == "__main__":
    main()
