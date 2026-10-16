"""Original source-table suite dispatch; never replace a native wrapper with Count."""

import json
from pathlib import Path
import re
import subprocess
import sys

from family_replay import ROOT, load, save, sha

sys.path.insert(0, str(ROOT / "tools"))
from native_source import FrozenSource


PACKAGE = ROOT / "tools/sherlock-warmed"


def sherlock_index(original):
    if (original["family"] != "sherlock"
            or original.get("grain") != "native_engine_record"
            or original["operation"] != "count"):
        return None
    match = re.fullmatch(r"cases_(\d+)", original["native_descriptor"]["gungraun_id"])
    if match is None or original.get("iterations") != 1:
        raise ValueError("original Sherlock descriptor or repetition contract differs")
    return int(match[1])


def sherlock_result(directory, original, args, index):
    measured = load(directory / "measurement.json")
    target = Path(measured["source_identity"]["environment"]["CARGO_TARGET_DIR"]).resolve()
    if not target.is_relative_to(ROOT / "target"):
        raise ValueError("original Sherlock build target must remain inside checkout target/")
    env = args.env.copy()
    env.update(CARGO_TARGET_DIR=str(target),
               CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               REGEXITY_ORIGINAL_SHERLOCK_INDEX=str(index))
    guard = FrozenSource(args, args.production_ref, PACKAGE, env, extra=(
        ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "tools/focused-instructions/run.py",
        *(ROOT / "crates/regexity/benches" / name
          for name in ("sherlock.rs", "suite.rs", "instruction_label.rs", "sherlock.txt")),
    ))
    guard.resume(measured["source_identity"])
    if measured["source_unchanged"] is not True:
        raise ValueError("original Sherlock collection lacks frozen source attestation")
    for path, record in original["native_recipe"]["sources"].items():
        if sha((ROOT / path).read_bytes()) != record["sha256"]:
            raise ValueError(f"original canonical Sherlock source changed: {path}")
    parity = measured["parity"]
    source_pattern = ("(?i)" if parity["case_insensitive"] else "") + parity["pattern"]
    key = original["native_key"].split("/")
    if (len(key) != 4 or key[:2] != ["sherlock", "sherlock"]
            or key[2] not in ("regexity", "regex-crate") or key[3] != parity["name"]
            or parity["index"] != index or source_pattern != original["pattern"]
            or parity["input_sha256"] != original["input_sha256"]
            or parity["input_bytes"] != original["input_bytes"]
            or parity["iterations"] != original["iterations"]
            or parity["unicode"] is not True
            or parity["regexity"] != parity["expected"]
            or parity["reference"] != parity["expected"]):
        raise ValueError("original Sherlock source/input/options/oracle contract differs")
    for engine in ("regexity", "reference"):
        prefix = "ORIGINAL_SHERLOCK "
        records = {line.split(prefix, 1)[1]
                   for line in (directory / f"{engine}.log").read_text().splitlines()
                   if prefix in line}
        if len(records) != 1 or json.loads(records.pop()) != parity:
            raise ValueError("original Sherlock native oracle log differs")
    artifact, profiles = measured["artifact"], measured["profiles"]
    guard.verify_binary(artifact, measured["recipe"])
    if (set(profiles) != {"regexity", "reference"}
            or any(profile["Ir"] <= 0 for profile in profiles.values())):
        raise ValueError("original Sherlock requires both actual positive region counters")
    guard.verify_profiles(profiles, artifact)
    for engine in profiles:
        command = measured["commands"][engine]
        if command[:2] != [str(ROOT / artifact["path"]), f"*::{engine}"]:
            raise ValueError("original Sherlock named-region selector differs")
    ours, other = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
    return {
        "status": "measured", "parity": "matched", "parity_evidence": parity,
        "final_regexity_ir": ours, "current_regex_ir": other, "final_reference_ir": other,
        "final_raw_profiles": profiles,
        "comparison": "win" if ours < other else "loss" if ours > other else "tie",
        "provenance": {
            "production_ref": args.production_ref,
            "production_fingerprint": args.expected_source_fingerprint,
            "source_sha256": guard.identity["source_sha256"],
            "tools": guard.identity["tools"], "environment": guard.identity["environment"],
            "executables": {"paired": artifact["sha256"]}, "executable": artifact,
            "executable_mode": "0o555", "private_directory_mode": "0o700",
            "compile_options": {"case_insensitive": parity["case_insensitive"], "unicode": True,
                                "iterations": 1, "original_functions": measured["recipe"]["functions"]},
            "input_sha256": parity["input_sha256"], "measurement": measured["measurement"],
            "original_recipe": measured["recipe"], "commands": measured["commands"],
        },
    }


def run_suites(cells, originals, args, report):
    report["original_suites_adapter_sha256"] = sha(Path(__file__).read_bytes())
    for row in cells:
        if row["status"] in ("measured", "blocked_source_exclusion_not_approved"):
            continue
        original = originals[row["id"]]
        index = sherlock_index(original)
        if index is None:
            continue
        directory = args.work / "original-sherlock" / sha(row["id"].encode())
        directory.mkdir(parents=True, exist_ok=True)
        output = directory / "measurement"
        invocation = [
            sys.executable, str(PACKAGE / "run.py"), "--case-index", str(index),
            "--stage", "final", "--production-ref", args.production_ref,
            "--approved-combined-source-ref", args.production_ref,
            "--expected-source-fingerprint", args.expected_source_fingerprint,
            "--output", str(output), "--target-dir", str(args.target_dir / "original-sherlock"),
        ]
        row["attempts"] = [{"adapter": "original-sherlock-source-table", "case_index": index,
                             "native_proof_sha256": row["native_proof_sha256"]}]
        save(args.output, report)
        if not (output / "measurement.json").exists():
            log = directory / "driver.log"
            with log.open("w") as stream:
                process = subprocess.run(invocation, cwd=ROOT, env=args.env, stdout=stream,
                                         stderr=subprocess.STDOUT, check=False)
            if process.returncode:
                diagnostic = log.read_text()
                row.update(
                    status="compile_failure" if "NativeBuildFailure" in diagnostic
                    else "collection_failure",
                    reason=f"original Sherlock source adapter exited {process.returncode}",
                    diagnostic_sha256=sha(log.read_bytes()),
                )
                save(args.output, report)
                continue
        row.update(sherlock_result(output, original, args, index))
        row.pop("reason", None)
        report["source_unchanged"] = True
        save(args.output, report)
