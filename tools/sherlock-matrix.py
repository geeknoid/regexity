#!/usr/bin/env python3
"""Collect bounded official Sherlock batches without merging lifetime contracts."""

import argparse
from collections import Counter
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from native_source import save, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--start", type=int, required=True)
    parser.add_argument("--end", type=int, required=True, help="inclusive case index")
    parser.add_argument("--production-ref", required=True)
    parser.add_argument("--expected-source-fingerprint", required=True)
    args = parser.parse_args()
    names = re.findall(
        r'^\s+\w+,\s+"([^"]+)",', (ROOT / "crates/regexity/benches/suite.rs").read_text(),
        re.MULTILINE,
    )
    if len(names) != 39 or not 0 <= args.start <= args.end < len(names):
        parser.error("expected 39 original cases and a valid inclusive batch range")
    base = ROOT / "target/sherlock-matrix"
    stem = f"sswork_sherlock_{args.start:02}_{args.end:02}"
    destination = ROOT / "benches/performance_runs"
    outputs = [destination / (stem + suffix) for suffix in
               (".json", "_measurements.json.gz", "_raw.tar.gz")]
    if any(path.exists() for path in outputs):
        parser.error("historical batch evidence is immutable; choose an unused range")
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "1"
    for index in range(args.start, args.end + 1):
        for comparison in ("original", "borrowed"):
            directory = base / comparison / f"{index:02}"
            measurement = directory / "measurement.json"
            if measurement.exists():
                record = json.loads(measurement.read_text())
                if record["source_identity"]["production_ref"] != args.production_ref:
                    raise ValueError("existing measurement has a different production pin")
                if record["source_identity"]["production_fingerprint"] != args.expected_source_fingerprint:
                    raise ValueError("existing measurement has a different source fingerprint")
                continue
            directory.mkdir(parents=True, exist_ok=True)
            command = [
                sys.executable, str(ROOT / "tools/sherlock-warmed/run.py"),
                "--stage", "candidate", "--production-ref", args.production_ref,
                "--expected-source-fingerprint", args.expected_source_fingerprint,
                "--case-index", str(index), "--comparison", comparison,
                "--output", str(directory), "--target-dir", str(ROOT / "target/sherlock-build"),
            ]
            save(directory / "collection-command.json", command)
            with (directory / "collection.log").open("w") as log:
                try:
                    result = subprocess.run(command, cwd=ROOT, env=env, stdout=log,
                                            stderr=subprocess.STDOUT, timeout=900, check=False)
                except subprocess.TimeoutExpired:
                    save(directory / "failure.json", {"status": "collection_timeout", "seconds": 900})
                    print(f"{index:02} {comparison}: collection_timeout", flush=True)
                    continue
            if result.returncode:
                save(directory / "failure.json", {
                    "status": "collection_failed", "returncode": result.returncode,
                    "details": (directory / "collection.log").read_text(),
                })
            print(f"{index:02} {comparison}: exit {result.returncode}", flush=True)

    rows, measurements = [], []
    for index, name in enumerate(names):
        for comparison in ("original", "borrowed"):
            directory = base / comparison / f"{index:02}"
            row = {"case_index": index, "name": name, "comparison": comparison,
                   "operation": "Count", "temperature": "warmed", "status": "unmeasured"}
            measurement = directory / "measurement.json"
            if measurement.exists():
                record = json.loads(measurement.read_text())
                identity = record["source_identity"]
                if (identity["production_ref"] != args.production_ref or
                        identity["production_fingerprint"] != args.expected_source_fingerprint):
                    raise ValueError("matrix cannot combine different source identities")
                parity = record["parity"]
                if parity["index"] != index or parity["name"] != name:
                    raise ValueError("measurement selector does not match the original registry")
                if not parity["regexity"] == parity["reference"] == parity["expected"]:
                    raise ValueError("successful measurement contains a parity gap")
                ours, reference = (record["profiles"][engine]["Ir"]
                                   for engine in ("regexity", "reference"))
                if type(ours) is not int or type(reference) is not int or min(ours, reference) <= 0:
                    raise ValueError("successful measurement requires positive integer Ir")
                for profile in record["profiles"].values():
                    if sha((ROOT / profile["profile"]).read_bytes()) != profile["profile_sha256"]:
                        raise ValueError("raw profile no longer matches its measurement")
                row.update(status="measured", result="win" if ours < reference else
                           "loss" if ours > reference else "tie",
                           regexity_Ir=ours, reference_Ir=reference,
                           expected_matches=parity["expected"],
                           measurement_sha256=sha(measurement.read_bytes()))
                measurements.append(record)
            elif (directory / "failure.json").exists():
                row.update(json.loads((directory / "failure.json").read_text()))
            rows.append(row)

    with gzip.GzipFile(filename=str(outputs[1]), mode="wb", mtime=0) as stream:
        stream.write(json.dumps(measurements, sort_keys=True, separators=(",", ":")).encode() + b"\n")
    with tarfile.open(outputs[2], "w:gz") as archive:
        for index in range(args.start, args.end + 1):
            for comparison in ("original", "borrowed"):
                directory = base / comparison / f"{index:02}"
                for path in sorted(directory.rglob("*")):
                    if path.is_file() and (path.suffix in (".json", ".log", ".out") or
                                           path.name.endswith(".summary.json")):
                        archive.add(path, arcname=str(path.relative_to(ROOT)), recursive=False)
    counts = {comparison: dict(Counter(row.get("result", row["status"]) for row in rows
                                      if row["comparison"] == comparison))
              for comparison in ("original", "borrowed")}
    save(outputs[0], {
        "schema": "regexity-official-sherlock-matrix-v1",
        "production_ref": args.production_ref,
        "production_fingerprint": args.expected_source_fingerprint,
        "orchestrator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "batch": {"start": args.start, "end": args.end},
        "contracts": {
            "original": "Unchanged official by-value bodies, including reference input destruction.",
            "borrowed": "Separate borrowed-input search companion; neither input is destroyed in-region.",
        },
        "measurement": "Actual positive warmed Gungraun Callgrind Ir; no timing proxy or subtraction.",
        "counts": counts, "rows": rows,
        "artifacts": {path.name: sha(path.read_bytes()) for path in outputs[1:]},
        "raw_scope": "This bounded batch; executable metadata/build logs retained, binaries omitted.",
        "measurement_scope": "Cumulative source-identical matrix, including explicit unmeasured/failure cells.",
        "global_coverage_complete": False,
    })
    print(json.dumps(counts, sort_keys=True), flush=True)


if __name__ == "__main__":
    main()
