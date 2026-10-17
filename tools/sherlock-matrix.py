#!/usr/bin/env python3
"""Collect bounded original Sherlock or stress batches with separate contracts."""

import argparse
from collections import Counter
import gzip
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import stat
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from native_source import digest, instruction_count, save, sha
from native_region_artifact import profile_header_sha256

_stress_spec = importlib.util.spec_from_file_location(
    "matrix_original_stress", ROOT / "tools/stress-warmed/run.py")
_stress = importlib.util.module_from_spec(_stress_spec)
_stress_spec.loader.exec_module(_stress)


def case_directory(base, suite, comparison, index):
    return base / comparison / f"{index:02}" if suite == "sherlock" else base / f"{index:02}"


def verify_stress_lifecycle(record):
    if record["schema"] != "regexity-original-stress-native-v2":
        raise ValueError("warmed historical stress cannot stand in for original setup")
    if record["recipe"]["lifecycle"] != (
            "Original selected setup does not search selected; reference retains its original presearch"):
        raise ValueError("stress lifecycle does not preserve the original setup")
    if not record["oracle"]["artifact"] or not record["oracle"]["log_sha256"]:
        raise ValueError("original stress requires separate-process native parity evidence")


def retained_path(relative):
    path = ROOT / relative
    if Path(relative).is_absolute() or not path.resolve().is_relative_to(ROOT / "target"):
        raise ValueError("retained native evidence must remain below target/")
    if path.is_symlink() or not path.is_file():
        raise ValueError("retained native evidence is missing or is a symlink")
    return path


def verify_stress_artifact(record, artifact, recipe):
    if (artifact["frozen"] != digest(record["source_identity"]) or
            artifact["recipe"] != digest(recipe) or
            artifact["environment"] != record["source_identity"]["environment"]):
        raise ValueError("retained stress executable source/recipe/environment binding differs")
    path = retained_path(artifact["path"])
    data = path.read_bytes()
    if not data.startswith(b"\x7fELF") or sha(data) != artifact["sha256"]:
        raise ValueError("retained stress executable bytes differ")
    mode = path.stat().st_mode
    if not stat.S_ISREG(mode) or mode & 0o222 or not mode & 0o111:
        raise ValueError("retained stress executable must be a read-only executable file")
    if path.parent.stat().st_mode & 0o077:
        raise ValueError("retained stress executable directory must be private")
    certificate = retained_path(
        str(path.parent.relative_to(ROOT) / f"{artifact['name']}-executable.json"))
    if json.loads(certificate.read_text()) != artifact:
        raise ValueError("retained stress executable certificate differs")
    return path


def verify_stress_evidence(record):
    verify_stress_lifecycle(record)
    for relative, expected in record["source_identity"]["source_sha256"].items():
        path = ROOT / relative
        if (Path(relative).is_absolute() or not path.resolve().is_relative_to(ROOT) or
                not path.is_file() or sha(path.read_bytes()) != expected):
            raise ValueError("retained stress source differs from the current frozen harness")
    binary = verify_stress_artifact(record, record["artifact"], record["recipe"])
    oracle = record["oracle"]
    oracle_binary = verify_stress_artifact(
        record, oracle["artifact"],
        record["recipe"] | {"purpose": "Separate-process exact original reduction parity"})
    if oracle["command"] != [str(oracle_binary)]:
        raise ValueError("retained oracle invocation differs from its private executable")
    oracle_log = retained_path(oracle["log"])
    if sha(oracle_log.read_bytes()) != oracle["log_sha256"]:
        raise ValueError("retained oracle log differs")
    if _stress.read_parity(oracle_log) != record["parity"]:
        raise ValueError("retained oracle parity differs")
    if set(record["profiles"]) != {"regexity", "reference"}:
        raise ValueError("original stress requires both native arms")
    for engine, profile in record["profiles"].items():
        raw_path = retained_path(profile["profile"])
        raw = raw_path.read_bytes()
        if (sha(raw) != profile["profile_sha256"] or
                profile_header_sha256(raw) != profile["header_sha256"] or
                instruction_count(raw, raw_path) != profile["Ir"] or
                profile["executable_sha256"] != record["artifact"]["sha256"] or
                profile["identity_sha256"] != digest(record["artifact"])):
            raise ValueError("retained native stress profile counter or certificate differs")
        commands = [line for line in raw.decode().splitlines() if line.startswith("cmd:")]
        if commands != [profile["command"]]:
            raise ValueError("retained native stress profile command differs")
        command = shlex.split(profile["command"].removeprefix("cmd:"))
        if not command or command[0] != str(binary):
            raise ValueError("retained native stress profile identifies the wrong executable")
        invocation = record["commands"][engine]
        home = binary.parent.parent / engine
        if (len(invocation) != 5 or invocation[0] != str(binary) or
                invocation[1] != _stress.selection(record["parity"]["index"], engine) or
                invocation[2:4] != ["--nocapture", "--home"] or
                invocation[4] != str(home) or not raw_path.is_relative_to(home)):
            raise ValueError("retained native stress invocation differs from its named region")
        _stress.verify_setup(
            home.parent / f"{engine}.log", engine, record["parity"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", choices=("sherlock", "stress"), default="sherlock")
    parser.add_argument("--start", type=int, required=True)
    parser.add_argument("--end", type=int, required=True, help="inclusive case index")
    parser.add_argument("--production-ref", required=True)
    parser.add_argument("--expected-source-fingerprint", required=True)
    args = parser.parse_args()
    source_names = (("suite.rs",) if args.suite == "sherlock" else
                    ("stress_suite.rs", "stress2_suite.rs", "stress3_suite.rs"))
    names = [name for source in source_names for name in re.findall(
        r'^\s+\w+,\s+"([^"]+)",',
        (ROOT / "crates/regexity/benches" / source).read_text(), re.MULTILINE)]
    if args.suite == "stress":
        names.append("large_literal_set")
    expected_cases = 39 if args.suite == "sherlock" else 30
    if len(names) != expected_cases or not 0 <= args.start <= args.end < len(names):
        parser.error(f"expected {expected_cases} original cases and a valid inclusive batch range")
    comparisons = ("original", "borrowed") if args.suite == "sherlock" else ("original",)
    base = ROOT / "target" / f"{args.suite}-matrix"
    stem = f"sswork_{args.suite}_{args.start:02}_{args.end:02}"
    destination = ROOT / "benches/performance_runs"
    outputs = [destination / (stem + suffix) for suffix in
               (".json", "_measurements.json.gz", "_raw.tar.gz")]
    if any(path.exists() for path in outputs):
        parser.error("historical batch evidence is immutable; choose an unused range")
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "1"
    for index in range(args.start, args.end + 1):
        for comparison in comparisons:
            directory = case_directory(base, args.suite, comparison, index)
            measurement = directory / "measurement.json"
            if measurement.exists():
                record = json.loads(measurement.read_text())
                if args.suite == "stress":
                    verify_stress_evidence(record)
                if record["source_identity"]["production_ref"] != args.production_ref:
                    raise ValueError("existing measurement has a different production pin")
                if record["source_identity"]["production_fingerprint"] != args.expected_source_fingerprint:
                    raise ValueError("existing measurement has a different source fingerprint")
                continue
            directory.mkdir(parents=True, exist_ok=True)
            command = [
                sys.executable, str(ROOT / "tools" / f"{args.suite}-warmed/run.py"),
                "--stage", "candidate", "--production-ref", args.production_ref,
                "--expected-source-fingerprint", args.expected_source_fingerprint,
                "--case-index", str(index),
                "--output", str(directory),
                "--target-dir", str(ROOT / "target" / f"{args.suite}-build"),
            ]
            if args.suite == "sherlock":
                command.extend(["--comparison", comparison])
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
        for comparison in comparisons:
            directory = case_directory(base, args.suite, comparison, index)
            row = {"case_index": index, "name": name, "comparison": comparison,
                   "operation": "Count",
                   "temperature": "original_setup" if args.suite == "stress" else "warmed",
                   "status": "unmeasured"}
            measurement = directory / "measurement.json"
            if measurement.exists():
                record = json.loads(measurement.read_text())
                if args.suite == "stress":
                    verify_stress_evidence(record)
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
                           iterations=parity["iterations"],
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
            for comparison in comparisons:
                directory = case_directory(base, args.suite, comparison, index)
                for path in sorted(directory.rglob("*")):
                    if path.is_file() and (args.suite == "stress" or
                                           path.suffix in (".json", ".log", ".out") or
                                           path.name.endswith(".summary.json")):
                        archive.add(path, arcname=str(path.relative_to(ROOT)), recursive=False)
    counts = {comparison: dict(Counter(row.get("result", row["status"]) for row in rows
                                      if row["comparison"] == comparison))
              for comparison in comparisons}
    contracts = {
        "original": "Unchanged official by-value bodies, including native repetitions and input destruction.",
    }
    if args.suite == "stress":
        contracts["original"] += (
            " Exact original setup, no added selected warmup; native parity in a separate process.")
    if args.suite == "sherlock":
        contracts["borrowed"] = (
            "Separate borrowed-input search companion; neither input is destroyed in-region.")
    save(outputs[0], {
        "schema": f"regexity-official-{args.suite}-matrix-v1",
        "production_ref": args.production_ref,
        "production_fingerprint": args.expected_source_fingerprint,
        "orchestrator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "batch": {"start": args.start, "end": args.end},
        "contracts": contracts,
        "measurement": (
            "Actual positive original-setup Gungraun Callgrind Ir; no added warmup, timing proxy or subtraction."
            if args.suite == "stress" else
            "Actual positive warmed Gungraun Callgrind Ir; no timing proxy or subtraction."),
        "counts": counts, "rows": rows,
        "artifacts": {path.name: sha(path.read_bytes()) for path in outputs[1:]},
        "raw_scope": (
            "This bounded batch; private native and separate-oracle executables, metadata, build logs and raw profiles."
            if args.suite == "stress" else
            "This bounded batch; executable metadata/build logs retained, binaries omitted."),
        "measurement_scope": "Cumulative source-identical matrix, including explicit unmeasured/failure cells.",
        "global_coverage_complete": False,
    })
    print(json.dumps(counts, sort_keys=True), flush=True)


if __name__ == "__main__":
    main()
