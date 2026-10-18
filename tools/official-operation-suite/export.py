#!/usr/bin/env python3
"""Retain complete native smoke files in one content-addressed JSON proof bundle."""

import argparse
import base64
import gzip
import json
from pathlib import Path

from run import ROOT, save, sha, verify_files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--proof", type=Path, action="append", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    if (output.parent != ROOT / "benches/performance_runs"
            or not output.name.startswith("official_operation_suite_")
            or output.suffix != ".json" or output.exists()):
        parser.error("use a new owned official_operation_suite_*.json evidence path")
    records, blobs = [], {}
    for proof in args.proof:
        proof = proof.resolve()
        if not proof.is_relative_to(ROOT / "target"):
            parser.error("proof must remain inside this checkout target/")
        record = json.loads(proof.read_text())
        if record["status"] != "native_smoke_no_Ir" or record["profiles"]:
            raise ValueError("export only actual native smoke, never fabricated measurements")
        verify_files(record["retained_sha256"])
        files = {}
        for path in sorted(proof.parent.rglob("*")):
            if not path.is_file():
                continue
            data = path.read_bytes()
            fingerprint = sha(data)
            files[str(path.relative_to(ROOT))] = {
                "sha256": fingerprint, "bytes": len(data),
                "mode": oct(path.stat().st_mode & 0o777),
            }
            if fingerprint not in blobs:
                blobs[fingerprint] = base64.b64encode(gzip.compress(data, mtime=0)).decode()
        records.append({"proof": record, "files": files})
    save(output, {
        "schema": "regexity-official-operation-suite-native-smoke-archive-v1",
        "encoding": "base64+gzip", "blobs": blobs, "records": records,
        "global_coverage_complete": False, "measured_Ir": None, "all_win": False,
    })


if __name__ == "__main__":
    main()
