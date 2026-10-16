"""Dispatch canonical feature cells through their original warmed source adapter."""

import importlib.util
import json
from pathlib import Path
import re
import shlex
import subprocess
import sys

from family_replay import ROOT, load, materialize, save, sha
from native_region_artifact import focused, profile_header_sha256, verify
from native_source import require_committed_source


PACKAGE = ROOT / "tools/features-warmed"


def case_indices():
    spec = importlib.util.spec_from_file_location("original_features_generator", PACKAGE / "generate.py")
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    keys = ["features/features/feature/" + row[3] for row in generator.rows()]
    source = (ROOT / "crates/regexity/benches/feature_cases.rs").read_text()
    sets = source.split("pub static SET_FEATURES:", 1)[1]
    keys.extend("features/features/set/" + name for name in re.findall(r'name: "([^"]+)"', sets))
    if len(keys) != 157 or len(set(keys)) != 157:
        raise ValueError("original feature registry must contain 157 unique cases")
    return {key: index for index, key in enumerate(keys)}


def result(directory, original, args):
    report = load(directory / "measurements.json")
    metadata = report["provenance"]
    identity = report["native_source_identity"]
    if (identity["production_ref"] != args.production_ref
            or identity["production_fingerprint"] != args.expected_source_fingerprint
            or metadata["measured_commit"] != args.production_ref
            or metadata["source_unchanged"] is not True
            or metadata["tools_unchanged"] is not True):
        raise ValueError("original feature evidence lacks the requested frozen source identity")
    require_committed_source(args.production_ref)
    for path, expected in metadata["source_sha256"].items():
        if sha((ROOT / path).read_bytes()) != expected:
            raise ValueError(f"original feature source changed: {path}")
    if len(report["cells"]) != 1:
        raise ValueError("independent feature collection must contain exactly one original cell")
    measured = report["cells"][0]
    if measured["canonical_id"] != original["native_key"]:
        raise ValueError("feature result does not identify the original source cell")
    for field in ("operation", "pattern", "flags", "reps", "input_bytes", "input_sha256"):
        if measured[field] != original[field]:
            raise ValueError(f"original feature contract differs: {field}")
    if materialize(measured["input_recipe"]) != materialize(original["input_recipe"]):
        raise ValueError("original feature input recipes differ")
    artifact = metadata["artifact"]
    verify(artifact)
    if artifact["tools"] != focused.tool_fingerprint():
        raise ValueError("original feature tool identity changed")
    parity = {key: measured[key] for key in (
        "expected", "baseline_answer", "reference_answer", "baseline_status", "reference_status",
    )}
    if measured["baseline_status"] != "parity" or measured["reference_status"] == "semantic-mismatch":
        return {"status": "semantic_failure", "reason": "original feature oracle mismatch",
                "parity_evidence": parity}
    if measured["reference_status"] != "parity":
        return {"status": "unsupported_reference",
                "reason": measured.get("reference_error") or measured["reference_status"],
                "parity_evidence": parity}
    profiles = measured["final_profiles"]
    if set(profiles) != {"regexity", "reference"} or any(value is None for value in profiles.values()):
        raise ValueError("original feature evidence lacks both engine profiles")
    region_guards = metadata["regions"]
    if (len(region_guards) != 2 or any(region["exit_code"] != 0 for region in region_guards)
            or any(region["attestation"][key] != artifact["sha256"]
                   for region in region_guards for key in (
                       "executable_sha256_before", "executable_sha256_after"))):
        raise ValueError("original feature evidence lacks paired immutable executable guards")
    for profile in profiles.values():
        matches = [record for region in region_guards
                   for record in region["attestation"]["profiles"]
                   if record["sha256"] == profile["profile_sha256"]]
        if len(matches) != 1:
            raise ValueError("feature profile does not identify one attested named region")
        data = (ROOT / matches[0]["path"]).read_bytes()
        if (sha(data) != profile["profile_sha256"]
                or profile_header_sha256(data) != profile["header_sha256"]):
            raise ValueError("original feature profile or header changed")
        lines = data.decode().splitlines()
        command = next(line for line in lines if line.startswith("cmd:"))
        events = next(line.split()[1:] for line in lines if line.startswith("events:"))
        counts = next(line.split()[1:] for line in lines if line.startswith("summary:"))
        if (command != profile["command"]
                or shlex.split(command.removeprefix("cmd:"))[0] != artifact["path"]
                or int(counts[events.index("Ir")]) != profile["Ir"]):
            raise ValueError("original feature profile executable or instruction count differs")
    verify(artifact)
    ours, other = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
    return {
        "status": "measured", "parity": "matched", "parity_evidence": parity,
        "final_regexity_ir": ours, "current_regex_ir": other, "final_reference_ir": other,
        "final_raw_profiles": profiles,
        "comparison": "win" if ours < other else "loss" if ours > other else "tie",
        "provenance": {
            "production_ref": args.production_ref,
            "production_fingerprint": args.expected_source_fingerprint,
            "source_sha256": metadata["source_sha256"], "tools": artifact["tools"],
            "executables": {"paired": artifact["sha256"]}, "executable": artifact,
            "executable_mode": "0o555", "private_directory_mode": "0o700",
            "compile_options": {"original_flags": measured["flags"], "reps": measured["reps"]},
            "input_sha256": measured["input_sha256"], "guards": region_guards,
            "measurement": metadata["measurement"],
        },
    }


def run_features(cells, originals, args, report):
    indices = case_indices()
    report["features_adapter_sha256"] = sha(Path(__file__).read_bytes())
    for row in cells:
        original = originals[row["id"]]
        if original["family"] != "features" or row["status"] == "measured":
            continue
        index = indices[original["native_key"]]
        directory = args.work / "features" / sha(row["id"].encode())
        directory.mkdir(parents=True, exist_ok=True)
        output = directory / "measurement"
        invocation = [
            sys.executable, str(PACKAGE / "run.py"), "--case-index", str(index),
            "--stage", "final", "--production-ref", args.production_ref,
            "--approved-combined-source-ref", args.production_ref,
            "--expected-source-fingerprint", args.expected_source_fingerprint,
            "--output", str(output), "--profiles", str(directory / "profiles"),
            "--target-dir", str(args.target_dir),
        ]
        row["attempts"] = [{"adapter": "original-features-warmed", "case_index": index,
                            "native_proof_sha256": row["native_proof_sha256"]}]
        save(args.output, report)
        if not (output / "measurements.json").exists():
            log = directory / "driver.log"
            with log.open("w") as stream:
                process = subprocess.run(invocation, cwd=ROOT, env=args.env, stdout=stream,
                                         stderr=subprocess.STDOUT, check=False)
            if process.returncode:
                row.update(status="collection_failure",
                           reason=f"original feature adapter exited {process.returncode}",
                           diagnostic_sha256=sha(log.read_bytes()))
                save(args.output, report)
                continue
        row.update(result(output, original, args))
        if row["status"] == "measured":
            row.pop("reason", None)
            report["source_unchanged"] = True
        save(args.output, report)
