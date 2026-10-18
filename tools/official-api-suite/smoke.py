#!/usr/bin/env python3
"""J1 native parity smoke without Valgrind; never emits measurement admission."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from run import (
    PACKAGE, ROOT, TARGETS, generated_sources, inventory, record, registry,
    sources, verify_input, verify_original_sources,
)
from native_source import (
    add_stage_arguments, configure_stage, environment, locked, require_committed_source, save, sha,
)
from pike_native import production_fingerprint


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--case", action="append", required=True, help="target:original-index")
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--evidence", type=Path)
    args = parser.parse_args()
    args.production_ref = configure_stage(parser, args)
    for key in ("output", "target_dir"):
        path = getattr(args, key).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("smoke artifacts must remain below target/")
        setattr(args, key, path)
    if args.evidence:
        args.evidence = args.evidence.resolve()
        if (args.evidence.parent != ROOT / "benches/performance_runs"
                or not args.evidence.name.startswith("official_api_suite_")
                or args.evidence.suffix != ".json" or args.evidence.exists()):
            parser.error("evidence requires a fresh owned official_api_suite_*.json path")
    verify_original_sources()
    committed = subprocess.check_output(
        ["git", "ls-files", "--", str(PACKAGE.relative_to(ROOT))], cwd=ROOT, text=True).splitlines()
    if subprocess.check_output(["git", "diff", "HEAD", "--", *committed], cwd=ROOT):
        raise ValueError("commit the collector before native smoke")
    bound = set(sources()) | {ROOT / path for path in committed}
    identity = {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sorted(bound)
                if path.is_file() and "__pycache__" not in path.parts}
    args.output.mkdir(parents=True, exist_ok=False)
    evidence = {
        "schema": "regexity-original-api-native-smoke-v1",
        "production_ref": args.production_ref,
        "production_fingerprint": production_fingerprint(),
        "source_sha256": identity, "inventory": inventory(),
        "measurement_status": "not-run", "actual_Ir_rows": 0,
        "global_coverage_complete": False, "cases": [],
        "compiler": subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True),
    }
    for selection in args.case:
        target, index = selection.rsplit(":", 1)
        index = int(index)
        row = registry(target)[index]
        directory = args.output / f"{target}-{index}"
        directory.mkdir()
        env = os.environ.copy()
        env.update(CARGO_BUILD_JOBS="1", CARGO_TARGET_DIR=str(args.target_dir),
                   REGEXITY_MUTANTS="1", RUSTC_WRAPPER="", API_SUITE_ENGINE="ours",
                   API_SUITE_TARGET=target, API_SUITE_INDEX=str(index),
                   API_SUITE_SELECTOR=row["selector"])
        invocation = [
            "cargo", "build", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
            "--no-default-features", "--features", TARGETS[target][0],
            "--bin", "native_parity", "-j", "1", "--message-format=json",
        ]
        build_log = directory / "native_parity-build.log"
        require_committed_source(args.production_ref)
        with locked(args.target_dir / ".native-source-snapshot.lock"):
            with build_log.open("w") as stream:
                subprocess.run(invocation, cwd=ROOT, env=env, stdout=stream,
                               stderr=subprocess.STDOUT, check=True)
            records = [json.loads(line) for line in build_log.read_text().splitlines()
                       if line.startswith("{")]
            binaries = [Path(row["executable"]) for row in records
                        if row.get("reason") == "compiler-artifact" and row.get("executable")
                        and row["target"]["name"] == "native_parity"]
            if len(binaries) != 1:
                raise ValueError("missing unique actual native parity executable")
            binary = directory / "native_parity"
            shutil.copyfile(binaries[0], binary)
            binary.chmod(0o555)
            generated = generated_sources(directory, "native_parity")
        log = directory / "parity.log"
        with log.open("w") as stream:
            subprocess.run([str(binary)], cwd=ROOT, env=env, stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
        require_committed_source(args.production_ref)
        for relative, expected in identity.items():
            if sha((ROOT / relative).read_bytes()) != expected:
                raise ValueError("source changed during native smoke")
        certificate = record(log, "API_SUITE_PARITY ")
        verify_input(certificate["input"], target, index)
        evidence["cases"].append({
            "target": target, "case_index": index, "selector": row["selector"],
            "status": "native-parity-pass", "parity": certificate,
            "environment": environment(env) | {
                key: value for key, value in env.items() if key.startswith("API_SUITE_")},
            "invocation": invocation, "native_invocation": [str(binary)],
            "binary_sha256": sha(binary.read_bytes()), "binary": str(binary.relative_to(ROOT)),
            "build_log": str(build_log.relative_to(ROOT)),
            "build_log_sha256": sha(build_log.read_bytes()),
            "parity_log": str(log.relative_to(ROOT)), "parity_log_sha256": sha(log.read_bytes()),
            "generated_source_sha256": generated,
        })
        save(args.output / "smoke.json", evidence)
        print(f"{target}:{index} {row['selector']}: native parity PASS", flush=True)
    if args.evidence:
        save(args.evidence, evidence)


if __name__ == "__main__":
    main()
