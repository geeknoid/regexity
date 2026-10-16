#!/usr/bin/env python3
"""Retain exact feature contracts, named-region counters and fingerprints, not traces."""
import argparse
import gzip
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from canonical_inventory import PIN
from family_replay import materialize, save, sha

HERE = ROOT / "benches/performance_runs/features_warmed"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw-ref", required=True,
                        help="already-fetched original report ref, used only to verify omitted traces")
    args = parser.parse_args()
    ref = subprocess.check_output(["git", "rev-parse", args.raw_ref], cwd=ROOT, text=True).strip()
    rows = json.loads((HERE / "results.json").read_text())
    metadata = json.loads((HERE / "provenance.json").read_text())
    baseline = json.loads((ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    keys = {key for key in baseline["counts"] if key.startswith("features/")}
    if len(rows) != 157 or {row["canonical_id"] for row in rows} != keys:
        raise ValueError("features results do not cover all 157 original contracts exactly")
    if metadata["baseline_production_commit"] != PIN or metadata["source_unchanged"] is not True:
        raise ValueError("features baseline production provenance is not certified")
    production = ["Cargo.toml", "Cargo.lock"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        production.extend((f"crates/{crate}/src", f"crates/{crate}/Cargo.toml"))
    subprocess.run(["git", "diff", "--quiet", PIN, "--", *production], cwd=ROOT, check=True)
    for path, expected in metadata["source_sha256"].items():
        if any(path == prefix or path.startswith(prefix + "/") for prefix in production):
            if sha((ROOT / path).read_bytes()) != expected:
                raise ValueError(f"measured production fingerprint differs: {path}")
    provenance = {key: metadata[key] for key in (
        "rustc", "cargo", "valgrind", "gungraun_runner", "measurement")}
    provenance.update(
        matcher_commit=metadata["measured_commit"],
        source_sha256=sha(json.dumps(metadata["source_sha256"], sort_keys=True).encode()),
        executables=metadata["executables_sha256"],
        source_manifest="benches/performance_runs/features_warmed/provenance.json",
    )
    cells = []
    profiles = 0
    inputs = set()
    for row in rows:
        data = materialize(row["input_recipe"])
        if sha(data) != row["input_sha256"] or len(data) != row["input_bytes"]:
            raise ValueError(f"feature input differs: {row['canonical_id']}")
        inputs.add(sha(data))
        hashes = {}
        for key, engine in (("baseline1f", "regexity"), ("current_regex", "reference")):
            region = row[key]
            if region is None:
                continue
            path = str(HERE.relative_to(ROOT) / "profiles" / (region["profile"] + ".gz"))
            raw = gzip.decompress(subprocess.check_output(
                ["git", "show", ref + ":" + path], cwd=ROOT))
            if sha(raw) != region["profile_sha256"]:
                raise ValueError(f"original named-region profile fingerprint differs: {path}")
            events = re.search(rb"^events: (.+)$", raw, re.M)
            summary = re.search(rb"^summary: (.+)$", raw, re.M)
            if events is None or summary is None:
                raise ValueError(f"original named-region events missing: {path}")
            ir = int(summary[1].split()[events[1].split().index(b"Ir")])
            if ir != region["Ir"]:
                raise ValueError(f"named-region counter differs: {path}")
            hashes[engine] = sha(raw)
            region.pop("durable_profile", None)
            profiles += 1
        cells.append({
            "id": row["canonical_id"], "baseline_keys": row["baseline_keys"],
            "name": row["name"], "family": "features",
            "source": "crates/regexity/benches/feature_cases.rs",
            "pattern": row["pattern"], "patterns": row.get("patterns"),
            "input_sha256": row["input_sha256"], "operation": row["operation"],
            "iterations": row["reps"], "flags": row["flags"],
            "baseline_regexity_ir": row["baseline1f"]["Ir"],
            "current_regex_ir": row["current_regex"]["Ir"] if row["current_regex"] else None,
            "final_regexity_ir": None,
            "baseline_production_identical_to_pin": True,
            "parity": "matched" if row["reference_status"] == "parity" else "source_expected_only",
            "parity_evidence": {
                key: row[key] for key in ("expected", "baseline_answer", "reference_answer",
                                          "baseline_status", "reference_status")},
            "reference_status": row["reference_status"],
            "status": "measured", "profile_sha256": hashes,
        })
    if profiles != 275 or len(inputs) != 20:
        raise ValueError(f"unexpected features evidence totals: {profiles} profiles, {len(inputs)} inputs")
    save(HERE / "results.json", rows)
    save(HERE / "measurements.json", {
        "schema": "regexity-features-compact-measurements-v1", "stage": "baseline",
        "baseline_matcher_commit": PIN, "provenance": provenance, "cells": cells,
        "raw_profile_verification": {
            "source_commit": ref, "verified_regions": profiles,
            "retention": "Ir and SHA-256 retained; raw traces intentionally omitted"},
    })
    audit = json.loads((HERE / "audit.json").read_text())
    audit.pop("raw_profiles_verified_from_git", None)
    audit.update(
        raw_profiles_verified_before_omission=profiles,
        original_raw_profile_commit=ref, raw_profile_files_retained=0,
        compact_region_counters_and_fingerprints=profiles,
        self_contained_unique_inputs_verified=len(inputs),
        evidence_retention="Compact counters/fingerprints and exact input recipes; no raw traces required",
    )
    save(HERE / "audit.json", audit)
    print(f"Compacted {len(cells)} exact cells, {profiles} region counters, {len(inputs)} inputs")


if __name__ == "__main__":
    main()
