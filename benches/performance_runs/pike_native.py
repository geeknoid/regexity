#!/usr/bin/env python3
"""Replay every original public Count attribution scope with native forced backends."""

import argparse
import base64
from collections import Counter
import fcntl
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib
import zlib

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "tools/pike-instructions"
REPORT = ROOT / "benches/performance_runs/pike_count_baseline.json"
BASELINE = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
OWNER = "01a142e0-7aad-716c-ae3f-3b7128615f7b"
SCANNER = ["user-agent", "scanner-short", "scanner-nullable", "scanner-positive"]
PUBLISH = None
COMMIT_CHECKPOINTS = False
PRODUCTION = ["crates/regexity/src", "crates/regexity_macros/src",
              "crates/regexity_macros_impl/src", "Cargo.toml", "Cargo.lock",
              "rust-toolchain", "rust-toolchain.toml", ".cargo/config.toml"]
for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
    PRODUCTION.extend([f"crates/{crate}/Cargo.toml", f"crates/{crate}/build.rs"])


def sha(data):
    return hashlib.sha256(data).hexdigest()


def command(args, **kwargs):
    return subprocess.check_output(args, cwd=ROOT, text=True, **kwargs).strip()


def write_json(path, value):
    data = (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()
    staging = ROOT / "target/pike-checkpoint-staging"
    staging.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=staging, delete=False) as temporary:
        temporary.write(gzip.compress(data, mtime=0) if path.suffix == ".gz" else data)
        temporary.flush()
        os.fsync(temporary.fileno())
    Path(temporary.name).replace(path)


def save(path, value):
    write_json(path, value)
    if path == REPORT and PUBLISH is not None and path != PUBLISH:
        save(PUBLISH, value)
    if COMMIT_CHECKPOINTS and path == PUBLISH:
        commit_checkpoint()


def commit_checkpoint():
    with (ROOT / "target/pike-checkpoint.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        _commit_checkpoint()


def _commit_checkpoint():
    subprocess.run(["git", "add", "-A"], cwd=ROOT, check=True)
    unchanged = subprocess.run(["git", "diff", "--cached", "--quiet"], cwd=ROOT)
    if unchanged.returncode == 1:
        subprocess.run([
            "git", "commit", "-m", "Checkpoint frozen native Pike family instruction evidence",
            "-m", "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>",
        ], cwd=ROOT, check=True)
    elif unchanged.returncode:
        raise RuntimeError("cannot inspect measurement checkpoint staging state")


def require_source(reference):
    if command(["git", "diff", reference, "--", *PRODUCTION]):
        raise RuntimeError(f"production source differs from frozen pin {reference}")
    if command(["git", "ls-files", "--others", "--exclude-standard", "--", *PRODUCTION]):
        raise RuntimeError("untracked production source is not covered by the frozen pin")


def production_fingerprint():
    files = []
    for relative in PRODUCTION:
        path = ROOT / relative
        if path.is_dir():
            files.extend(p for p in path.rglob("*") if p.is_file())
        elif path.is_file():
            files.append(path)
    hashes = {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in files}
    return sha(json.dumps(hashes, sort_keys=True, separators=(",", ":")).encode())


def add_stage_arguments(parser):
    parser.add_argument("--candidate", action="store_true",
                        help="legacy candidate alias; never publishes final counters")
    parser.add_argument("--stage", choices=("baseline", "candidate", "final"))
    parser.add_argument("--source-ref", default="HEAD")
    parser.add_argument("--expected-source-sha256")
    parser.add_argument("--approved-combined-source-ref",
                        help="parent-approved full combined revision, required for final")
    parser.add_argument("--print-source-fingerprint", action="store_true")


def configure_stage(parser, args):
    if args.candidate and args.stage not in (None, "candidate"):
        parser.error("--candidate cannot be combined with a different --stage")
    args.stage = args.stage or ("candidate" if args.candidate else "baseline")
    args.candidate = args.stage != "baseline"
    source_ref = command(["git", "rev-parse", args.source_ref])
    require_source(source_ref)
    fingerprint = production_fingerprint()
    if args.print_source_fingerprint:
        return source_ref, fingerprint
    if args.candidate and not getattr(args, "generate_only", False):
        if not re.fullmatch(r"[0-9a-f]{40}", args.source_ref):
            parser.error("explicit candidate/final stages require a full --source-ref")
        if args.expected_source_sha256 is None:
            parser.error("explicit candidate/final stages require --expected-source-sha256")
    if args.expected_source_sha256 is not None and args.expected_source_sha256 != fingerprint:
        parser.error("full production source fingerprint differs from the approved expectation")
    if args.stage == "final":
        if args.approved_combined_source_ref != source_ref:
            parser.error("final requires --approved-combined-source-ref matching the full source pin")
    elif args.approved_combined_source_ref is not None:
        parser.error("--approved-combined-source-ref is only valid for --stage final")
    if not args.candidate and not getattr(args, "generate_only", False):
        require_source(BASELINE)
    return source_ref, fingerprint


def native_profiles(home):
    from p12_replay import raw_instructions
    return raw_instructions(home)


def native_guard(args, reference, env):
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import FrozenSource
    args.expected_source_fingerprint = args.expected_source_sha256
    return FrozenSource(args, reference, PACKAGE, env, extra=(
        Path(__file__), ROOT / "benches/performance_runs/pike_existing.py",
        ROOT / "benches/performance_runs/p12_replay.py",
        ROOT / "benches/performance_runs/canonical_inventory.py",
        ROOT / "benches/performance_runs/family_replay.py",
        ROOT / "crates/regexity/benches/pike_count_attribution.rs",
        ROOT / "crates/regexity/benches/pike_attribution.rs",
    ))


def native_invocation(guard, binary, record, env, home, log, selection, contract):
    from native_source import NativeProfileFailure
    contract_path = Path(contract["path"])
    if sha(contract_path.read_bytes()) != contract["sha256"]:
        raise ValueError("native runtime contract changed before its invocation")
    code = 0
    try:
        command = guard.profile(binary, record, env, home, log, selection)
    except NativeProfileFailure as error:
        code = error.returncode
        command = [str(binary), selection, "--nocapture", "--home", str(home)]
    if sha(contract_path.read_bytes()) != contract["sha256"]:
        raise ValueError("native runtime contract changed during its invocation")
    return {
        "exit_code": code, "command": command, "binary": record, "contract": contract,
        "executable_sha256_before": record["sha256"],
        "executable_sha256_after": record["sha256"],
        "executable_mode": oct(binary.stat().st_mode & 0o777),
        "private_directory_mode": oct(binary.parent.stat().st_mode & 0o777),
    }


def verify_native_invocation(proof, binary, record, home, selection, contract):
    if (proof.get("binary") != record or proof.get("contract") != contract
            or proof.get("command") != [
                str(binary), selection, "--nocapture", "--home", str(home)]
            or proof.get("executable_sha256_before") != record["sha256"]
            or proof.get("executable_sha256_after") != record["sha256"]
            or proof.get("executable_mode") != "0o555"
            or proof.get("private_directory_mode") != "0o700"):
        raise ValueError("cached native invocation differs from its immutable source contract")


def inventory():
    scopes = {
        "default": (["user-agent", "lazy-capture", "compact-capture", "nullable-capture"],
                    [256, 257, 4096, 4097], ["background", "sparse", "dense", "unicode"],
                    ["selected", "nfa", "cps", "regex"]),
        "floor": (["floor-assignment", "floor-separator"], [256, 257, 4096, 4097],
                  ["background", "sparse", "dense", "unicode"], ["selected", "nfa", "cps", "regex"]),
        "unbanded": (["floor-fixed", "floor-partition"], [9, 41, 256, 4096],
                     ["background", "sparse", "dense", "unicode"],
                     ["selected", "nfa", "requested-cps", "regex"]),
    }
    for scope in ["scanner", "scanner-alternatives", "scanner-normalized", "scanner-rejections"]:
        variants = ["selected", "nfa", "cps", "regex"]
        if scope == "scanner-alternatives":
            variants += ["count-cps"]
        if scope in ("scanner-normalized", "scanner-rejections"):
            variants = ["selected", "nfa", "cps", "count-cps"]
        regimes = ["background", "sparse", "dense", "unicode", "unicode-dense"]
        if scope == "scanner-rejections":
            regimes = ["prefix-only", "suffix-only", "failed-candidates", "long-decoys", "mixed-decoys"]
        scopes[scope] = (SCANNER, [256, 257, 4096, 8192], regimes, variants)
    cells = []
    for scope, (families, lengths, regimes, variants) in scopes.items():
        for family in families:
            for regime in regimes:
                for length in lengths:
                    for variant in variants:
                        cells.append({
                            "id": f"source/pike_count_attribution/{scope}/{family}/{regime}/{length}/{variant}",
                            "native_key": f"pike_count_attribution/{scope}/{family}/{regime}/{length}/{variant}",
                            "source_family": "pike_count_attribution",
                            "grain": "native_engine_record",
                            "coverage": "canonical_existing_source_contract",
                            "measurement_owner": OWNER, "dialect": "Rust",
                            "scope": scope, "family": family, "bytes": length, "regime": regime,
                            "variant": variant, "operation": "count", "iterations": 1,
                            "source": "tools/expression-bench/pike_count_attribution.sh",
                            "status": "unmeasured", "parity": "not_run",
                            "baseline_regexity_ir": None, "current_regex_ir": None,
                            "final_regexity_ir": None,
                        })
    return cells


def key(cell):
    return cell["family"], cell["regime"], cell["bytes"]


def main():
    global REPORT, PUBLISH, COMMIT_CHECKPOINTS
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generate-only", action="store_true")
    add_stage_arguments(parser)
    parser.add_argument("--publish", type=Path)
    parser.add_argument("--commit-checkpoints", action="store_true")
    parser.add_argument("--work", type=Path, default=ROOT / "target/pike-native-baseline")
    args = parser.parse_args()
    source_ref, fingerprint = configure_stage(parser, args)
    if args.print_source_fingerprint:
        print(fingerprint)
        return
    if args.publish:
        PUBLISH = args.publish.resolve()
        if not PUBLISH.is_relative_to(ROOT):
            parser.error("publish destination must be inside repository")
    if args.commit_checkpoints and not args.publish:
        parser.error("--commit-checkpoints requires --publish")
    COMMIT_CHECKPOINTS = args.commit_checkpoints
    work = args.work.resolve()
    if not work.is_relative_to(ROOT):
        parser.error("work must be inside repository")
    work.mkdir(parents=True, exist_ok=True)
    baseline = json.loads(REPORT.read_text()) if args.candidate else None
    REPORT = work / "measurements.json"
    cells = inventory()
    if baseline is not None:
        originals = {cell["id"]: cell for cell in baseline["cells"]}
        if set(originals) != {cell["id"] for cell in cells}:
            raise RuntimeError("candidate and baseline source inventories differ")
        for cell in cells:
            cell.update(
                baseline_regexity_ir=originals[cell["id"]]["baseline_regexity_ir"],
                baseline_current_regex_ir=originals[cell["id"]]["current_regex_ir"],
                family_candidate_ir=None,
            )
    manifest = work / "inputs.json"
    unique = {key(cell): {k: cell[k] for k in ("family", "regime", "bytes")} for cell in cells}
    save(manifest, list(unique.values()))
    families = sorted({cell["family"] for cell in cells})
    report = {
        "schema": "regexity-native-pike-count-v1",
        "required_baseline_matcher": BASELINE,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction; no normalization",
        "source_contract": "native original Count function pointers; force_backend and force_operation preserved",
        "profile_root": str((work / "profiles").relative_to(ROOT)),
        "cells": cells, "static_costs": [], "inputs": {},
        "provenance": {
            "frozen_production_ref": source_ref,
            "source_fingerprint_sha256": fingerprint,
            "expected_source_fingerprint_sha256": args.expected_source_sha256,
            "approved_combined_source_ref": args.approved_combined_source_ref,
            "comparison_stage": args.stage,
        },
        "summary": {"source_engine_records": len(cells), "unique_inputs": len(unique)},
    }
    report["comparison_stage"] = args.stage
    if args.generate_only:
        save(REPORT, report)
        return
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/pike-build"))
    guard = native_guard(args, source_ref, env)
    from native_source import NativeBuildFailure, writable_output
    writable_output(REPORT)
    if PUBLISH is not None:
        writable_output(PUBLISH)
    report["native_source_identity"] = guard.identity
    production = command(["git", "diff", BASELINE, "--",
                          "crates/regexity/src", "crates/regexity_macros/src",
                          "crates/regexity_macros_impl/src"])
    if production and not args.candidate:
        raise RuntimeError("production source differs from required baseline")
    provenance = report["provenance"]
    provenance.update(
        git_head=command(["git", "rev-parse", "HEAD"]),
        frozen_production_ref=source_ref,
        source_fingerprint_sha256=fingerprint,
        expected_source_fingerprint_sha256=args.expected_source_sha256,
        approved_combined_source_ref=args.approved_combined_source_ref,
        comparison_stage=args.stage,
        git_status=command(["git", "status", "--porcelain"]),
        production_diff_sha256=sha(production.encode()),
        rustc=command(["rustc", "-vV"]),
        cargo=command(["cargo", "-V"]),
        valgrind=command(["valgrind", "--version"]),
        gungraun_runner=command(["gungraun-runner", "--version"]),
        lock_sha256=sha((PACKAGE / "Cargo.lock").read_bytes()),
        regex_version=next(package["version"] for package in
                           tomllib.loads((PACKAGE / "Cargo.lock").read_text())["package"]
                           if package["name"] == "regex"),
        valgrind_archive_sha256=sha((ROOT / "target/tools/valgrind-3.26.0.tar.bz2").read_bytes()),
        baseline_contract_sha256=sha(subprocess.check_output(
            ["git", "show", f"{BASELINE}:crates/regexity/benches/pike_count_attribution.rs"], cwd=ROOT)),
        build_profile="release opt-level=3 codegen-units=1 fat-LTO; build-override opt-level=2",
        rustflags=env.get("RUSTFLAGS", ""),
        cargo_encoded_rustflags=env.get("CARGO_ENCODED_RUSTFLAGS", ""),
        cargo_config_sha256=sha((ROOT / ".cargo/config.toml").read_bytes())
        if (ROOT / ".cargo/config.toml").exists() else None,
        source_sha256={str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in [
            ROOT / "crates/regexity/benches/pike_count_attribution.rs",
            PACKAGE / "benches/native.rs", PACKAGE / "src/lib.rs",
            PACKAGE / "src/plans.rs", PACKAGE / "Cargo.toml",
        ] + [
            p for crate in ("regexity", "regexity_macros", "regexity_macros_impl")
            for p in (ROOT / "crates" / crate / "src").rglob("*") if p.is_file()
        ]},
    )
    identity = guard.identity
    identity_path = work / "resume-identity.json"
    if identity_path.exists():
        guard.resume(json.loads(identity_path.read_text()))
    elif (work / "plans.jsonl").exists():
        raise RuntimeError("existing work has no source/tool resume identity")
    else:
        save(identity_path, identity)
    if not REPORT.exists() and (PUBLISH is None or not PUBLISH.exists()):
        save(REPORT, report)
    plan_build_log = work / "plans-build.log"
    try:
        executable, plan_executable = guard.build(
            ["cargo", "build", "--locked", "--release", "--manifest-path",
             str(PACKAGE / "Cargo.toml"), "--bin", "plans"],
            env, work / "executables", "plans", {"manifest_sha256": sha(manifest.read_bytes())})
    except NativeBuildFailure as error:
        plan_build_log = work / "executables/plans-build.log"
        for cell in cells:
            cell.update(status="compile_failure", reason=str(error),
                        diagnostic_sha256=sha(plan_build_log.read_bytes()),
                        diagnostic_path=str(plan_build_log.relative_to(ROOT)))
        report["summary"]["status_counts"] = dict(Counter(c["status"] for c in cells))
        save(REPORT, report)
        return 1
    report["plans_executable"] = plan_executable
    plan_log = work / "plans.jsonl"
    if not plan_log.exists():
        guard.assert_frozen()
        guard.verify_binary(plan_executable)
        with plan_log.open("w") as output:
            subprocess.run([str(executable), str(manifest), ",".join(families)],
                           cwd=ROOT, env=env, stdout=output, check=True)
        guard.assert_frozen()
        guard.verify_binary(plan_executable)
        save(work / "plans-proof.json", {
            "binary": plan_executable, "manifest_sha256": sha(manifest.read_bytes()),
            "output_sha256": sha(plan_log.read_bytes())})
    plan_proof = json.loads((work / "plans-proof.json").read_text())
    if plan_proof != {
            "binary": plan_executable, "manifest_sha256": sha(manifest.read_bytes()),
            "output_sha256": sha(plan_log.read_bytes())}:
        raise ValueError("retained native materializer recipe or output changed")
    for line in plan_log.read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") == "static_codegen":
            result = row["result"]
            row["compile_status"] = "success" if "Ok" in result else "failure"
            if "Ok" in result:
                facts = re.match(r"source_bytes=(\d+) primary=(\w+) count=(\w+)", result["Ok"])
                if not facts:
                    raise ValueError(f"unrecognized native codegen facts: {result}")
                row.update(generated_source_bytes=int(facts[1]),
                           primary_backend=facts[2], count_backend=facts[3])
            row.update(
                id=f"source/pike_count_attribution/static/{row['family']}/{row['variant']}",
                measurement_owner=OWNER, source_family="pike_count_attribution",
                status="static_cost_retained", runtime_kind="not_applicable",
            )
            report["static_costs"].append(row)
            continue
        data = row.pop("text").encode()
        if len(data) != row["bytes"]:
            raise ValueError(f"native materializer byte length mismatch: {row}")
        row.update(input_sha256=sha(data), pattern_sha256=sha(row["pattern"].encode()),
                   input_recipe={"kind": "zlib", "base64": base64.b64encode(zlib.compress(data)).decode()})
        row["input_recipe_sha256"] = sha(json.dumps(
            row["input_recipe"], sort_keys=True, separators=(",", ":")).encode())
        report["inputs"]["/".join(map(str, key(row)))] = row
    plans = {(row["family"], row["variant"]): row for row in report["static_costs"]}
    for cell in cells:
        native_input = report["inputs"]["/".join(map(str, key(cell)))]
        cell.update(
            pattern=native_input["pattern"], pattern_sha256=native_input["pattern_sha256"],
            input_sha256=native_input["input_sha256"],
            input_recipe_sha256=native_input["input_recipe_sha256"],
            source_sha256=provenance["baseline_contract_sha256"],
            input_recipe_ref="/".join(map(str, key(cell))),
        )
        variant = cell["variant"]
        cell["requested_backend"] = {
            "selected": "automatic", "nfa": "Nfa", "cps": "Cps",
            "requested-cps": "Cps", "count-cps": "automatic", "regex": "oracle",
        }[variant]
        cell["requested_count_backend"] = "Cps" if variant == "count-cps" else "automatic"
        if variant != "regex":
            plan = plans[(cell["family"], "cps" if variant == "requested-cps" else variant)]
            cell.update(primary_backend=plan.get("primary_backend"),
                        count_backend=plan.get("count_backend"))
    build_log = work / "build.log"
    try:
        bench, executable_record = guard.build(
            ["cargo", "bench", "--locked", "--manifest-path",
             str(PACKAGE / "Cargo.toml"), "--bench", "native", "--no-run"],
            env, work / "executables", "native", {"manifest_sha256": sha(manifest.read_bytes())})
    except NativeBuildFailure as error:
        build_log = work / "executables/native-build.log"
        for cell in cells:
            cell.update(status="compile_failure", reason=str(error),
                        diagnostic_sha256=sha(build_log.read_bytes()),
                        diagnostic_path=str(build_log.relative_to(ROOT)))
        report["summary"]["status_counts"] = dict(Counter(c["status"] for c in cells))
        save(REPORT, report)
        return 1
    provenance["binary_sha256"] = executable_record["sha256"]
    provenance["benchmark_executable"] = executable_record["path"]
    report["executable_record"] = executable_record
    executable_identity = work / "executable-sha256.json"
    if executable_identity.exists():
        if json.loads(executable_identity.read_text()) != provenance["binary_sha256"]:
            raise RuntimeError("executable changed: cannot reuse previous batch profiles")
    else:
        save(executable_identity, provenance["binary_sha256"])
    measured = {}
    # Keep scanner-only CountCps collection separate from unavailable operations.
    ordered = sorted(unique.values(), key=lambda c: (c["family"] in SCANNER, key(c)))
    batches = []
    for scanner in (False, True):
        group = [c for c in ordered if (c["family"] in SCANNER) == scanner]
        batches.extend(group[i:i + 8] for i in range(0, len(group), 8))
    for index, batch in enumerate(batches):
        guard.assert_frozen()
        directory = work / f"batch-{index:03d}"
        directory.mkdir(exist_ok=True)
        batch_path = directory / "inputs.json"
        save(batch_path, batch)
        home = directory / "gungraun"
        run_log = directory / "run.log"
        env["PIKE_BATCH"] = str(batch_path)
        selection = "*" if batch[0]["family"] in SCANNER else "*::native_*"
        contract = {"path": str(batch_path), "sha256": sha(batch_path.read_bytes()),
                    "cases": batch}
        status_path = directory / "exit.json"
        if not status_path.exists():
            save(status_path, native_invocation(
                guard, bench, executable_record, env, home, run_log, selection, contract))
        exit_record = json.loads(status_path.read_text())
        verify_native_invocation(
            exit_record, bench, executable_record, home, selection, contract)
        raw_profiles = native_profiles(home)
        guard.verify_profiles({str(i): row for i, row in enumerate(raw_profiles)}, executable_record)
        log = run_log.read_text()
        profiles = []
        for raw_profile in raw_profiles:
            profile = ROOT / raw_profile["profile"]
            relative = str(profile.relative_to(home))
            match = re.search(r"(native_selected|native_nfa|native_cps|count_cps|native_reference).*?slot([0-7])", relative)
            if not match:
                raise RuntimeError(f"cannot attribute named region: {relative}")
            variant = {"native_selected": "selected", "native_nfa": "nfa", "native_cps": "cps",
                       "count_cps": "count-cps", "native_reference": "regex"}[match[1]]
            slot = int(match[2])
            if slot >= len(batch):
                continue
            ir = raw_profile["Ir"]
            parity_variant = "selected" if variant == "regex" else variant
            parity = re.search(fr"PIKE_PARITY slot={slot} variant={parity_variant} actual=(\d+) expected=(\d+)", log)
            record = {
                **raw_profile, "Ir": ir,
                "parity": "matched" if parity and parity[1] == parity[2] else "failed",
                "answer": int(parity[1]) if parity else None,
                "archive_profile": f"batch-{index:03d}/{relative}.gz",
                "exit_code": exit_record["exit_code"],
            }
            measured[(key(batch[slot]), variant)] = record
            profiles.append((profile, record["archive_profile"]))
        for cell in cells:
            k = key(cell)
            variant = "cps" if cell["variant"] == "requested-cps" else cell["variant"]
            own = measured.get((k, variant))
            reference = measured.get((k, "regex"))
            if own and reference:
                cell.update(
                    current_regex_ir=reference["Ir"], parity=own["parity"],
                    status=("semantic_failure" if own["parity"] != "matched"
                            else "tool_failure" if own["exit_code"] else "measured"),
                    evidence=own, reference_evidence=reference,
                    input_ref="/".join(map(str, k)),
                    executable_record=executable_record,
                    executable_attestation=exit_record,
                )
                field = ("final_regexity_ir" if args.stage == "final" else
                         "family_candidate_ir" if baseline is not None else "baseline_regexity_ir")
                valid = cell["status"] == "measured"
                cell[field] = own["Ir"] if valid and variant != "regex" else None
                if not valid:
                    cell["diagnostic_named_region_ir"] = {
                        "regexity": own["Ir"], "reference": reference["Ir"]}
                if args.stage != "baseline":
                    prefix = "family_candidate" if args.stage == "candidate" else "final"
                    cell[prefix + "_reference_ir"] = reference["Ir"] if valid else None
            elif k in {key(c) for c in batch}:
                slot = next(i for i, native in enumerate(batch) if key(native) == k)
                parity_variant = "selected" if variant == "regex" else variant
                parity = re.search(
                    fr"PIKE_PARITY slot={slot} variant={parity_variant} actual=(\d+) expected=(\d+)",
                    log)
                failed = parity and parity[1] != parity[2]
                cell.update(
                    status="semantic_failure" if failed else "collection_failure",
                    parity="failed" if failed else "not_run",
                    diagnostic_sha256=sha(log.encode()),
                    diagnostic_path=str(run_log.relative_to(ROOT)),
                    tool_exit_code=exit_record["exit_code"],
                    actual_answer=int(parity[1]) if parity else None,
                    expected_answer=int(parity[2]) if parity else None,
                )
        report["summary"]["status_counts"] = dict(Counter(c["status"] for c in cells))
        report["summary"]["completed_batches"] = index + 1
        save(REPORT, report)
        archive = work / "profiles"
        for profile, name in profiles:
            destination = archive / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            raw = profile.read_bytes()
            if not destination.exists() or gzip.decompress(destination.read_bytes()) != raw:
                with gzip.open(destination, "wb") as output:
                    output.write(raw)
        print(index + 1, len(batches), report["summary"]["status_counts"], flush=True)
    report["summary"]["static_cost_records"] = len(report["static_costs"])
    report["summary"]["unique_named_regions"] = len(measured)
    requested = {
        (key(cell), "cps" if cell["variant"] == "requested-cps" else cell["variant"])
        for cell in cells
    }
    report["supplemental_named_regions"] = [
        {
            "family": native[0], "regime": native[1], "bytes": native[2],
            "variant": variant, "evidence": evidence,
            "current_regex_ir": measured.get((native, "regex"), {}).get("Ir"),
            "reference_status": ("collected" if (native, "regex") in measured
                                 else "missing_named_region"),
            "inventory_kind": (
                "paired_current_regex_oracle_not_an_original_engine_record"
                if variant == "regex"
                else "batch_support_region_not_an_original_source_contract"
            ),
        }
        for (native, variant), evidence in measured.items()
        if (native, variant) not in requested
    ]
    report["summary"]["supplemental_named_regions"] = len(report["supplemental_named_regions"])
    report["summary"]["additional_oracle_regions"] = sum(
        row["variant"] == "regex" for row in report["supplemental_named_regions"]
    )
    report["summary"]["additional_count_cps_regions"] = sum(
        row["variant"] == "count-cps" for row in report["supplemental_named_regions"]
    )
    report["provenance"]["source_unchanged"] = all(
        sha((ROOT / path).read_bytes()) == digest
        for path, digest in provenance["source_sha256"].items()
    )
    if not report["provenance"]["source_unchanged"]:
        raise RuntimeError("native benchmark source changed during collection")
    guard.assert_frozen()
    if baseline is not None:
        field = "final_regexity_ir" if args.stage == "final" else "family_candidate_ir"
        report["summary"]["selected_remaining_losses"] = sum(
            cell["variant"] == "selected"
            and cell["status"] == "measured"
            and cell[field] >= cell["current_regex_ir"]
            for cell in cells
        )
        report["summary"]["forced_remaining_losses"] = sum(
            cell["variant"] not in ("selected", "regex")
            and cell["status"] == "measured"
            and cell[field] >= cell["current_regex_ir"]
            for cell in cells
        )
    save(REPORT, report)
    if args.publish:
        destination = args.publish.resolve()
        if not destination.is_relative_to(ROOT):
            parser.error("publish destination must be inside repository")
        save(destination, report)
    return int(any(c["status"] != "measured" for c in cells))


if __name__ == "__main__":
    raise SystemExit(main())
