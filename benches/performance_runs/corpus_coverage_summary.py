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
from expression_comparability import _recorded_count_evidence, invocation_contract

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
PRODUCTION_ROOTS = {
    "Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml",
    "rust-toolchain", "rust-toolchain.toml",
}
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
COMPARISON_DRIVERS = {
    name: HERE / name for name in (
        "expression_comparability.py", "sswork_rust_syntax_rejection_census.json.gz",
        "sswork_expression_compile_census.json.gz",
    )
}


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


def source_paths(report):
    crates = ("regexity", "regexity_macros", "regexity_macros_impl")
    production = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", report["production_ref"], "--",
         *sorted(PRODUCTION_ROOTS), *(f"crates/{crate}" for crate in crates)],
        cwd=ROOT, text=True,
    ).splitlines()
    controller = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", report["controller_commit"], "--",
         "expressions.json", "tools/expression-bench/loss_cases.tsv", "tools/corpus-instructions"],
        cwd=ROOT, text=True,
    ).splitlines()
    return {
        path for path in production
        if path in PRODUCTION_ROOTS or any(
            path.startswith(f"crates/{crate}/src/")
            or path in (f"crates/{crate}/Cargo.toml", f"crates/{crate}/build.rs")
            for crate in crates)
    } | {
        path for path in controller
        if path in ("expressions.json", "tools/expression-bench/loss_cases.tsv")
        or ("target" not in Path(path).parts and Path(path).suffix in (".rs", ".toml", ".lock"))
    }


def tool_scope(tools):
    return {
        name: ({Path(path).name: digest for path, digest in value.items()}
               if name == "callgrind" else {"sha256": value["sha256"]})
        for name, value in tools.items()
    }


def environment_scope(report):
    root = report["checkout_root"]
    if not isinstance(root, str) or not Path(root).is_absolute() or root == "/":
        raise ValueError("invalid frozen checkout root")
    # Only checkout relocation is normalized; flags and relative paths stay exact.
    return {
        key: re.sub(re.escape(root) + r"(?=/|:|$)", "$CHECKOUT", value)
        if isinstance(value, str) else value
        for key, value in report["environment"].items()
    }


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
    if set(report["source_sha256"]) != source_paths(report):
        raise ValueError("incomplete frozen production/build/harness source path set")
    for relative, digest in report["source_sha256"].items():
        reference = (report["production_ref"] if relative.startswith("crates/") or relative in PRODUCTION_ROOTS
                     else report["controller_commit"])
        if sha(committed(reference, relative)) != digest:
            raise ValueError(f"source bytes differ from committed identity: {relative}")
    comparison_drivers = dict(COMPARISON_DRIVERS)
    census = report.get("comparison_census_source")
    if census is not None:
        path = inside(ROOT / census["path"])
        if sha(committed(report["controller_commit"], path.relative_to(ROOT))) != census["sha256"]:
            raise ValueError("recorded compile census differs from committed controller source")
        if path.name in DRIVERS or path.name in {
                "expression_comparability.py", "sswork_rust_syntax_rejection_census.json.gz"}:
            raise ValueError("compile census basename conflicts with a collector driver")
        comparison_drivers.pop("sswork_expression_compile_census.json.gz")
        comparison_drivers[path.name] = path
        if report["driver_sha256"].get(path.name) != census["sha256"]:
            raise ValueError("compile census driver identity differs")
    required = set(DRIVERS)
    recorded = set(report["driver_sha256"])
    comparison_required = set(COMPARISON_DRIVERS) - {"sswork_expression_compile_census.json.gz"}
    if (not required <= recorded or recorded - required - set(comparison_drivers)
            or (recorded != required and not comparison_required <= recorded)):
        raise ValueError("unknown or incomplete batch collector identity")
    for name, digest in report["driver_sha256"].items():
        path = (DRIVERS | comparison_drivers)[name]
        if sha(committed(report["controller_commit"], path.relative_to(ROOT))) != digest:
            raise ValueError(f"collector bytes differ from committed identity: {name}")
    if report.get("environment_schema") != "regexity-frozen-environment-v2":
        raise ValueError("incomplete legacy environment capture; recollection or proven supplement required")
    if not report.get("builds"):
        if any(cell["status"] == "measured" for cell in report["cells"]):
            raise ValueError("measured report lacks exact generated-source/batch build identities")
    for build_id, build in report["builds"].items():
        identity = build["identity"]
        expected_id = sha(json.dumps({
            "identity": identity, "elf_sha256": build["elf_sha256"],
            "generated_source_sha256": build["generated_source_sha256"],
        }, sort_keys=True, separators=(",", ":")).encode())
        indexes = identity["indexes"]
        if (build_id != expected_id or not indexes or len(set(indexes)) != len(indexes)
                or any(type(index) is not int or index < 0 for index in indexes)
                or identity["sources"] != report["source_sha256"]
                or identity["drivers"] != report["driver_sha256"]
                or identity["tools"] != report["tool_sha256"]
                or identity["environment"] != dict(
                    report["environment"], CORPUS_INDEXES=",".join(map(str, indexes)))):
            raise ValueError("batch build is not bound to the frozen source/tool/environment identities")
        if identity["build"] != [
            "cargo", "bench", "--locked", "--manifest-path",
            str(Path(report["checkout_root"]) / "tools/corpus-instructions/Cargo.toml"),
            "--bench", "corpus", "--no-run", "--message-format=json",
        ]:
            raise ValueError("batch build command differs from the declared native harness")
    return {
        "production_fingerprint": report["production_fingerprint"],
        "production_ref": report["production_ref"],
        "source_sha256": report["source_sha256"],
        "driver_sha256": report["driver_sha256"],
        "environment": environment_scope(report),
        "environment_schema": report["environment_schema"],
        "stage": report["stage"],
        "approved_combined_source_ref": report.get("approved_combined_source_ref"),
        "measurement": report["measurement"],
        "tools": report["tools"],
        "tool_sha256": tool_scope(report["tool_sha256"]),
    }


def verify_cell(cell, report, manifest):
    invocation_record = cell.get("runtime_invocation")
    if not invocation_record:
        raise ValueError("legacy measurement lacks retained runtime invocation binding; recollect")
    if not _recorded_count_evidence(cell, report):
        raise ValueError("measured Count metadata lacks the exact source/build/oracle contract")
    expected_invocation = invocation_contract(cell, report)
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
    if record.get("runtime_invocation_sha256") != invocation_record["sha256"]:
        raise ValueError("archive lacks exact runtime invocation digest")
    build = report["builds"][cell["build_id"]]
    if (build["elf_sha256"] != cell["executable_sha256"]
            or build["identity"]["indexes"] != cell["build_indexes"]
            or record["stage"] != report["stage"] or record["build_id"] != cell["build_id"]
            or record["profile_sha256"] != {
                engine: value["sha256"] for engine, value in cell[prefix + "raw_profiles"].items()}):
        raise ValueError("cell ELF/profile/stage differs from its exact declared pattern batch")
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
    home = Path(cell["measured_profile_directory"])
    haystacks = [str(home.parent / "haystack.txt")]
    logs = [str(home.parent / "driver.log")]
    invocation_path = str(home.parent / "invocation.json")
    generated = build["generated_source"]
    if (invocation_record["path"] != invocation_path
            or any(not Path(path).is_relative_to(home) for path in profiles)
            or any(".." in Path(path).parts for path in profiles)
            or set(payload) != profiles | set(haystacks) | set(logs) | {generated, invocation_path}
            or sha(payload[generated]) != build["generated_source_sha256"]):
        raise ValueError("archive lacks exact cell profiles/input/oracle/invocation/generated source")
    if sha(payload[invocation_path]) != invocation_record["sha256"]:
        raise ValueError("retained runtime invocation digest differs")
    invocation = json.loads(payload[invocation_path])
    expected_invocation.update(
        profiles={
            engine: {key: value[key] for key in ("profile", "sha256", "header_sha256", "Ir", "command")}
            for engine, value in raw.items()},
        oracle_log_sha256=sha(payload[logs[0]]))
    if invocation != expected_invocation:
        raise ValueError("archived actual runtime invocation differs from exact source/input/cell contract")
    data = payload[haystacks[0]]
    if (data != materialize(manifest["inputs"][cell["input_recipe_ref"]])
            or sha(data) != cell["input_sha256"] or len(data) != cell["input_bytes"]):
        raise ValueError("retained input differs from declared recipe")
    log = payload[logs[0]].decode()
    retained_evidence = list(dict.fromkeys(
        line.strip() for line in log.splitlines()
        if "CORPUS_PARITY Count " in line or "CORPUS_SPANS matched=" in line))
    if cell.get(prefix + "parity_evidence") != retained_evidence:
        raise ValueError("recorded Count/span evidence differs from retained oracle log")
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
                or len(set(events[0])) != len(events[0])
                or not events[0].index("Ir") < len(summaries[0]) <= len(events[0])
                or any(not re.fullmatch(r"[0-9]+", value) for value in summaries[0])):
            raise ValueError("malformed or substituted named-region raw profile")
        invocation = shlex.split(commands[0].removeprefix("cmd:"))
        if (not invocation or not Path(invocation[0]).is_absolute()
                or not invocation[0].endswith("/" + cell["measured_executable"])
                or engine not in Path(profile["profile"]).parts
                or not re.fullmatch(r"[0-9]+", summaries[0][events[0].index("Ir")])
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
    outcomes, scopes, reports, batch_identities = {}, [], [], {}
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
            if pair is not None:
                build = report["builds"][cell["build_id"]]
                batch = tuple(build["identity"]["indexes"])
                identity = (build["elf_sha256"], build["generated_source_sha256"])
                if batch in batch_identities and batch_identities[batch] != identity:
                    raise ValueError("same declared pattern batch has conflicting ELF/generated bytes")
                batch_identities[batch] = identity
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
