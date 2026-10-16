#!/usr/bin/env python3
"""Compare the one-pass start scan with preserved actual capture baselines."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/onepass-start-direct-first"
BASELINE = Path(__file__).with_name("capture_replay.json")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, default=WORK)
    parser.add_argument("--output", type=Path,
                        default=Path(__file__).with_name("onepass_start_scan.json"))
    args = parser.parse_args()
    work = args.work.resolve()
    destination = args.output.resolve()
    if not work.is_relative_to(ROOT) or not destination.is_relative_to(ROOT):
        parser.error("work and output paths must be inside the repository")
    baseline = json.loads(BASELINE.read_text())
    corpus = baseline["corpus"]
    env = os.environ.copy()
    env["PATH"] = str(ROOT / "target/onepass-tools/installed/bin") + ":" + env["PATH"]
    env["RUSTC_WRAPPER"] = ""
    work.mkdir(parents=True, exist_ok=True)
    cases = []
    for pattern in corpus["patterns"]:
        if pattern["id"] not in ("heldout_small_optional", "heldout_large_optional"):
            continue
        for length in corpus["lengths"]:
            for regime in ("late", "miss", "dense"):
                name = f'{pattern["id"]}-{length}-{regime}'
                sample = pattern["sample"]
                text = {
                    "late": "~" * (length - len(sample)) + sample,
                    "miss": "~" * length,
                    "dense": (sample + "~") * (length // (len(sample) + 1)),
                }[regime]
                haystack = work / f"{name}.txt"
                haystack.write_text(text)
                output = work / name
                if not (output / "instructions.json").exists():
                    subprocess.run([
                        sys.executable, "tools/focused-instructions/run.py",
                        "--pattern", pattern["pattern"], "--haystack", str(haystack),
                        "--regime", f"{length}-{regime}", "--output", str(output),
                        "--operations", "captures", "find", "--target-dir",
                        str(ROOT / "tools/focused-instructions/target"),
                    ], cwd=ROOT, env=env, check=True)
                provenance = json.loads((output / "provenance.json").read_text())
                old = next(case for case in baseline["cases"] if case["id"] == name)
                assert provenance["input_sha256"] == old["input_sha256"]
                assert provenance["source_unchanged"] and provenance["exit_code"] == 0
                raw = json.loads((output / "instructions.json").read_text())
                pairs = {}
                for record in raw:
                    engine, operation = record["profile"].split("/")[-2].split(".")
                    pairs.setdefault(operation, {})[engine] = record["Ir"]
                comparisons = {}
                for operation, pair in pairs.items():
                    comparisons[operation] = {
                        "baseline": old["Ir"][operation],
                        "candidate": pair,
                        "candidate_over_baseline": pair["regexity"] / old["Ir"][operation]["regexity"],
                        "candidate_over_reference": pair["regexity"] / pair["reference"],
                    }
                cases.append({
                    "id": name, "pattern": pattern["pattern"], "comparisons": comparisons,
                    "provenance": provenance, "raw_profiles": raw,
                    "parity_log": (output / "run.log").read_text(),
                    "profile_sha256": {
                        str(path.relative_to(output)): hashlib.sha256(path.read_bytes()).hexdigest()
                        for path in sorted((output / "gungraun").rglob("*.out"))
                    },
                })
                report = {
                    "schema": "onepass-start-scan-v1",
                    "baseline_report": str(BASELINE.relative_to(ROOT)),
                    "baseline_report_sha256": hashlib.sha256(BASELINE.read_bytes()).hexdigest(),
                    "baseline_commit": baseline["matcher_commit"],
                    "candidate_commits": ["f3a8bbe", "bbe0853", "direct-first follow-up"],
                    "measurement": "Actual warmed Gungraun function Ir; setup excluded; no subtraction.",
                    "limitations": [
                        "Bounded training-family evidence, not unseen-pattern dominance or B10 certification.",
                        "Baseline preserved from independent worker; candidate reference drift retained.",
                        "Single warm run per cell; raw profiles remain in target with hashes retained here.",
                    ],
                    "cases": cases,
                }
                destination.write_text(json.dumps(report, indent=2) + "\n")
                print(name, comparisons, flush=True)


if __name__ == "__main__":
    main()
