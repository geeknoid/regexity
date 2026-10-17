#!/usr/bin/env python3
"""Verify portable batch raw archives; summarize one frozen warmed Count scope."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import shlex
import subprocess
import tarfile

from corpus_batch_measure import load, production_fingerprint, save
from corpus_source_measure import materialize

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
DRIVERS = {
    name: HERE / name for name in (
        "corpus_batch_measure.py", "corpus_source_measure.py", "family_replay.py",
        "native_region_artifact.py", "pike_native.py",
    )
}
DRIVERS.update({
    "run.py": ROOT / "tools/focused-instructions/run.py",
    "native_source.py": ROOT / "tools/native_source.py",
})


def sha(data):
    return hashlib.sha256(data).hexdigest()


def inside(path):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("coverage paths must remain inside checkout")
    return path


def committed(reference, relative):
    return subprocess.check_output(
        ["git", "show", f"{reference}:{relative}"], cwd=ROOT,
    )


def verify_report(report, manifest_path, resources):
    if (report["manifest_sha256"] != sha(manifest_path.read_bytes())
            or report["tools"]["valgrind"] != "valgrind-3.26.0"
            or not re.search(r"\b0\.19\.4\b", report["tools"]["gungraun_runner"])):
        raise ValueError("manifest or pinned measurement tool version differs")
    for name in ("valgrind", "gungraun-runner", "cargo", "rustc", "rustc_driver"):
        if (name not in report["tool_sha256"]
                or report["tool_sha256"][name]["sha256"] != resources["tools"][name]["sha256"]):
            raise ValueError(f"{name} executable hash differs from pinned tools")
    engines = report["tool_sha256"]["callgrind"]
    pinned_engines = resources["tools"]["callgrind"]
    if (len({Path(path).name for path in engines}) != len(engines)
            or {Path(path).name: value for path, value in engines.items()}
            != {Path(path).name: value for path, value in pinned_engines.items()}):
        raise ValueError("Callgrind engine/preload hashes differ from pinned tools")
    override = report["tool_sha256"].get("runner_override")
    if override is not None and override["sha256"] != resources["tools"]["gungraun-runner"]["sha256"]:
        raise ValueError("runner override differs from pinned Gungraun executable")
    if production_fingerprint(report["source_sha256"]) != report["production_fingerprint"]:
        raise ValueError("production fingerprint does not match source map")
    for relative, digest in report["source_sha256"].items():
        reference = (report["production_ref"] if relative.startswith("crates/")
                     else report["controller_commit"])
        if sha(committed(reference, relative)) != digest:
            raise ValueError(f"source bytes differ from committed identity: {relative}")
    if set(report["driver_sha256"]) != set(DRIVERS):
        raise ValueError("unknown or incomplete batch collector identity")
    for name, digest in report["driver_sha256"].items():
        if sha(committed(report["controller_commit"], DRIVERS[name].relative_to(ROOT))) != digest:
            raise ValueError(f"collector bytes differ from committed identity: {name}")
    return {
        "production_fingerprint": report["production_fingerprint"],
        "production_ref": report["production_ref"],
        "harness_sources": {key: value for key, value in report["source_sha256"].items()
                            if key.startswith("tools/corpus-instructions/")},
        "measurement": report["measurement"],
        "tools": report["tools"],
    }


def verify_cell(cell, report, manifest):
    prefix = {"baseline": "", "candidate": "family_candidate_", "final": "final_"}[report["stage"]]
    ours_key = "baseline_regexity_ir" if not prefix else prefix + "regexity_ir"
    reference_key = "current_regex_ir" if not prefix else prefix + "reference_ir"
    if (cell["parity"] != "matched" or cell["compile_outcome"]["status"] != "compiled"
            or cell["expression_index"] not in cell["build_indexes"]):
        raise ValueError(f"measured cell lacks compile/parity certificate: {cell['id']}")
    expected_attestation = {"sha256": cell["executable_sha256"], "mode": "0o555"}
    attestation = cell["executable_attestation"]
    if any(attestation.get(key) != expected_attestation for key in ("before", "after")):
        raise ValueError("paired executable before/after identity differs")
    record = cell["durable_raw_archive"]
    archive = inside(ROOT / record["path"])
    if (sha(archive.read_bytes()) != record["sha256"]
            or record["elf_sha256"] != cell["executable_sha256"]):
        raise ValueError("durable raw archive or executable digest differs")
    raw = cell[prefix + "raw_profiles"]
    if set(raw) != {"regexity", "reference"}:
        raise ValueError("incomplete named-region profile pair")
    with tarfile.open(archive, "r:gz") as bundle:
        members = bundle.getmembers()
        names = [member.name for member in members]
        if (len(set(names)) != len(names) or set(names) != set(record["members"])
                or any(not member.isfile() for member in members)):
            raise ValueError("unexpected or duplicate durable archive members")
        payload = {member.name: bundle.extractfile(member).read() for member in members}
    profiles = {value["profile"] for value in raw.values()}
    haystacks = [name for name in payload if name.endswith("/haystack.txt")]
    logs = [name for name in payload if name.endswith("/driver.log")]
    if (len(haystacks) != 1 or len(logs) != 1
            or set(payload) != profiles | set(haystacks) | set(logs)):
        raise ValueError("archive does not contain exactly both profiles, input and oracle log")
    data = payload[haystacks[0]]
    if (data != materialize(manifest["inputs"][cell["input_recipe_ref"]])
            or sha(data) != cell["input_sha256"] or len(data) != cell["input_bytes"]):
        raise ValueError("retained input differs from declared recipe")
    log = payload[logs[0]].decode()
    counts = re.findall(r"CORPUS_PARITY Count regexity=(\d+) reference=(\d+)", log)
    spans = re.findall(r"CORPUS_SPANS matched=(\d+)", log)
    if not counts or not spans or any(a != b for a, b in counts):
        raise ValueError("oracle Count or ordered-span parity evidence missing/disagrees")
    if len({int(value) for pair in counts for value in pair} | set(map(int, spans))) != 1:
        raise ValueError("Count and ordered-span totals disagree")
    for engine, key in (("regexity", ours_key), ("reference", reference_key)):
        profile = raw[engine]
        data = payload[profile["profile"]]
        lines = data.decode().splitlines()
        commands = [line for line in lines if line.startswith("cmd:")]
        events = [line.split()[1:] for line in lines if line.startswith("events:")]
        summaries = [line.split()[1:] for line in lines if line.startswith("summary:")]
        header = []
        for line in data.splitlines(keepends=True):
            if line.startswith((b"ob=", b"fl=", b"fn=")):
                break
            header.append(line)
        if (len(commands) != 1 or commands[0] != profile["command"]
                or len(events) != 1 or len(summaries) != 1 or "Ir" not in events[0]
                or len(events[0]) != len(summaries[0])):
            raise ValueError("malformed or substituted named-region raw profile")
        invocation = shlex.split(commands[0].removeprefix("cmd:"))
        if (not invocation or not Path(invocation[0]).is_absolute()
                or not invocation[0].endswith("/" + cell["measured_executable"])
                or engine not in Path(profile["profile"]).parts
                or int(summaries[0][events[0].index("Ir")]) != cell[key]
                or type(cell[key]) is not int or cell[key] <= 0
                or type(profile["Ir"]) is not int or profile["Ir"] != cell[key]
                or sha(data) != profile["sha256"]
                or sha(b"".join(header)) != profile["header_sha256"]
                or profile["executable_attestation"] != attestation):
            raise ValueError("raw Ir/profile/paired executable certificate differs")
    return (cell[ours_key], cell[reference_key])


def summarize(paths, manifest_path, resources_path):
    manifest = load(manifest_path)
    declared = {cell["id"]: cell for cell in manifest["cells"]}
    resources = load(resources_path)
    outcomes, scopes, reports = {}, [], []
    contract_keys = (
        "expression_index", "pattern", "pattern_sha256", "operation", "dialect", "regime",
        "iterations", "input_sha256", "input_bytes", "input_recipe_ref",
    )
    for path in paths:
        report = load(inside(path))
        scope = verify_report(report, manifest_path, resources)
        if scopes and scope != scopes[0]:
            raise ValueError("cannot combine different source/harness/measurement/tool scopes")
        scopes.append(scope)
        reports.append({"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())})
        for cell in report["cells"]:
            contract = declared[cell["id"]]
            if any(cell.get(key) != contract.get(key) for key in contract_keys):
                raise ValueError(f"cell differs from declared operation contract: {cell['id']}")
            pair = verify_cell(cell, report, manifest) if cell["status"] == "measured" else None
            outcome = {"status": cell["status"], "pair": pair}
            prior = outcomes.get(cell["id"])
            if prior and prior["status"] != "unmeasured" and outcome["status"] != "unmeasured":
                if prior != outcome:
                    raise ValueError(f"conflicting duplicate cell evidence: {cell['id']}")
            if prior is None or outcome["status"] != "unmeasured":
                outcomes[cell["id"]] = outcome
    pairs = {key: value["pair"] for key, value in outcomes.items() if value["pair"] is not None}
    statuses = Counter(value["status"] for value in outcomes.values())
    return {
        "schema": "regexity-verified-corpus-batch-summary-v1",
        "scope": scopes[0], "reports": reports, "declared": len(declared),
        "observed_unique": len(outcomes), "observed_statuses": dict(statuses),
        "warm_measured": len(pairs), "cold_measured": 0,
        "without_measured_pair": len(declared) - len(pairs),
        "wins": sum(ours < reference for ours, reference in pairs.values()),
        "losses_including_ties": sum(ours >= reference for ours, reference in pairs.values()),
        "losses": [{"id": key, "regexity_ir": pair[0], "regex_ir": pair[1]}
                   for key, pair in pairs.items() if pair[0] >= pair[1]],
        "applicability": "Unresolved cells remain in inventory; failures are never speed wins.",
        "evidence_scope": "Portable raw profiles and recorded paired ELF attestations; "
                          "not executable restoration or independent offline oracle replay.",
        "native_noncorpus_measured": 0,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, action="append", required=True)
    parser.add_argument("--manifest", type=Path, default=HERE / "sswork_all_expression_contracts.json.gz")
    parser.add_argument("--resources", type=Path, default=HERE / "sswork_pinned_tools.json")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = summarize([inside(path) for path in args.report],
                       inside(args.manifest), inside(args.resources))
    save(inside(args.output), result)
    print(json.dumps({key: result[key] for key in (
        "declared", "warm_measured", "cold_measured", "wins", "losses_including_ties",
        "without_measured_pair", "observed_statuses",
    )}, sort_keys=True))


if __name__ == "__main__":
    main()
