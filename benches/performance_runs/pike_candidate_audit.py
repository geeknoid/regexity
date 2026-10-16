#!/usr/bin/env python3
"""Join exact native Pike rounds without promoting family counters to final results."""

import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUNS = ROOT / "benches/performance_runs"
OWNER = "01a14302-dfd3-7279-9258-f4311c1ed592"


def load(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if path.suffix == ".gz" else data)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def indexed(report):
    cells = {cell["id"]: cell for cell in report["cells"]}
    if len(cells) != len(report["cells"]):
        raise ValueError("duplicate native source cell IDs")
    return cells


def result(candidate, oracle, status):
    if status != "measured" or candidate is None or oracle is None:
        return "unresolved"
    return "strict_win" if candidate < oracle else "tie" if candidate == oracle else "loss"


def complete_headers(cell):
    if cell is None or cell.get("status") != "measured":
        return False
    evidence = cell.get("evidence", {})
    records = ([evidence, cell.get("reference_evidence", {})]
               if "Ir" in evidence else list(evidence.values()))
    return bool(records) and all(
        record.get("header_sha256") and record.get("profile_sha256", record.get("sha256"))
        for record in records
    )


def replay_command(report, family, script):
    provenance = report["provenance"]
    source = provenance.get("frozen_production_ref", provenance.get("head"))
    command = ["python", f"benches/performance_runs/pike_{script}.py"]
    fingerprint = provenance.get("source_fingerprint_sha256")
    if fingerprint:
        command += ["--stage", "candidate", "--expected-source-sha256", fingerprint]
    else:
        command += ["--candidate"]
    return command + ["--source-ref", source, "--work", f"target/reproduce-pike-{family}",
                      "--publish", f"target/reproduce-pike-{family}.json.gz"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count-candidate", type=Path)
    parser.add_argument("--existing-candidate", type=Path,
                        default=RUNS / "nfa_pike_existing_candidate.json")
    parser.add_argument("--features-candidate", type=Path,
                        default=RUNS / "nfa_features_candidate.json")
    parser.add_argument("--extensions", action="append", type=Path, default=[])
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        parser.error("output must be inside the repository")
    paths = {
        "count_baseline": RUNS / "pike_count_baseline.json",
        "existing_baseline": RUNS / "pike_existing_baseline.json",
        "existing_candidate": args.existing_candidate.resolve(),
        "features_candidate": args.features_candidate.resolve(),
        "owned_losses": RUNS / "loss_owners" / f"{OWNER}.json.gz",
    }
    if args.count_candidate:
        paths["count_candidate"] = args.count_candidate.resolve()
    for index, path in enumerate(args.extensions):
        paths[f"extension_{index}"] = path.resolve()
    for path in paths.values():
        if not path.is_relative_to(ROOT):
            parser.error("all inputs must be inside the repository")
    reports = {name: load(path) for name, path in paths.items()}
    if "count_candidate" in reports:
        count_provenance = reports["count_candidate"]["provenance"]
        existing_provenance = reports["existing_candidate"]["provenance"]
        for field in ("frozen_production_ref", "source_fingerprint_sha256"):
            if count_provenance.get(field) != existing_provenance.get(field):
                raise ValueError(f"native Count and canonical source rounds differ: {field}")
    rows = []
    for family, expected in (("count", 1872), ("existing", 68)):
        baseline = indexed(reports[f"{family}_baseline"])
        candidate_report = reports.get(f"{family}_candidate")
        if candidate_report and candidate_report.get("comparison_stage") != "candidate":
            raise ValueError("family audit cannot consume baseline or final combined stage counters")
        candidates = indexed(candidate_report) if candidate_report else {}
        if len(baseline) != expected or (candidates and baseline.keys() != candidates.keys()):
            raise ValueError(f"{family}: native source inventory mismatch")
        for identity, original in baseline.items():
            candidate = candidates.get(identity)
            if candidate is not None:
                for field in ("input_sha256", "pattern", "operation", "iterations"):
                    if candidate.get(field) != original.get(field):
                        raise ValueError(f"{identity}: changed native contract field {field}")
                if candidate.get("baseline_regexity_ir") != original.get("baseline_regexity_ir"):
                    raise ValueError(f"{identity}: changed baseline counter")
            status = candidate["status"] if candidate else "awaiting_native_collection"
            # Chester's recovered canonical checkpoint used final_regexity_ir for
            # a family-only round. Preserve it as evidence, never as a final result.
            counter = (candidate.get("family_candidate_ir", candidate.get("final_regexity_ir"))
                       if candidate else None)
            if candidate is not None:
                candidate = dict(candidate, family_candidate_ir=counter, final_regexity_ir=None)
            oracle = candidate.get("current_regex_ir") if candidate else None
            oracle_record = (original.get("variant") == "regex"
                             or original["native_key"].endswith("/regex"))
            comparison = ("oracle_only" if oracle_record and status == "measured"
                          else result(counter, oracle, status))
            baseline_counter = original.get("baseline_regexity_ir")
            baseline_comparison = ("oracle_only" if oracle_record else result(
                baseline_counter, original.get("current_regex_ir"), original["status"]))
            change = "unresolved"
            if not oracle_record and status == "measured" and counter is not None:
                change = ("improved" if counter < baseline_counter
                          else "unchanged" if counter == baseline_counter else "regressed")
            rows.append({
                "id": identity, "baseline": original, "family_candidate": candidate,
                "baseline_regexity_ir": original.get("baseline_regexity_ir"),
                "baseline_current_regex_ir": original.get("current_regex_ir"),
                "family_candidate_ir": counter, "current_regex_ir": oracle,
                "final_regexity_ir": None, "status": status,
                "parity": candidate.get("parity", "not_run") if candidate else "not_run",
                "tool_status": (candidate.get("evidence") if candidate else None),
                "comparison": comparison, "baseline_comparison": baseline_comparison,
                "candidate_vs_baseline": change,
                "candidate_round": f"{family}_candidate" if candidate else None,
            })
    if len(rows) != 1940:
        raise ValueError("expected exactly 1940 native runtime source cells")
    static = reports["count_baseline"]["static_costs"]
    if len(static) != 37:
        raise ValueError("expected all 37 original static N/A records")
    by_id = {row["id"]: row for row in rows}
    features = {row["canonical_id"]: row for row in reports["features_candidate"]["cells"]}
    feature_report = reports["features_candidate"]
    feature_provenance = feature_report["provenance"]
    current_features = "source_fingerprint_sha256" in feature_provenance
    if current_features:
        native_provenance = reports["count_candidate"]["provenance"]
        if (feature_report["comparison_stage"] != "candidate"
                or feature_provenance["frozen_production_ref"] !=
                native_provenance["frozen_production_ref"]
                or feature_provenance["source_fingerprint_sha256"] !=
                native_provenance["source_fingerprint_sha256"]):
            raise ValueError("native feature stage or full production pin differs from the native round")
    extensions = {}
    for name, extension in reports.items():
        if not name.startswith("extension_"):
            continue
        native_provenance = reports["count_candidate"]["provenance"]
        identity = extension["identity"]
        if (identity["stage"] != "candidate"
                or identity["source_ref"] != native_provenance["frozen_production_ref"]
                or identity["source_fingerprint_sha256"] !=
                native_provenance["source_fingerprint_sha256"]):
            raise ValueError("extension stage or full production pin differs from the native round")
        for cell in extension["cells"]:
            previous = extensions.get(cell["id"])
            if previous and previous[1]["status"] == "measured":
                if cell["status"] == "measured":
                    raise ValueError(f"duplicate measured extension {cell['id']}")
                continue
            extensions[cell["id"]] = name, cell
    losses = []
    for loss in reports["owned_losses"]["cells"]:
        identity = loss["id"]
        replay = by_id.get(identity)
        if replay is None and identity.startswith("baseline/pike_attribution/"):
            replay = by_id.get(f"{identity}/regexity")
        feature = features.get(identity)
        extension = extensions.get(identity)
        current_source = False
        if replay:
            current_source = True
            for field in ("pattern", "input_sha256", "iterations"):
                if replay["baseline"].get(field) != loss.get(field):
                    raise ValueError(f"{identity}: owned loss differs from native {field}")
            status = replay["status"]
            counter, oracle = replay["family_candidate_ir"], replay["current_regex_ir"]
            evidence = {"native_source_id": replay["id"], "round": replay["candidate_round"]}
        elif extension:
            name, cell = extension
            for field in ("pattern", "operation", "input_sha256", "baseline_regexity_ir"):
                if cell.get(field) != loss.get(field):
                    raise ValueError(f"{identity}: extension differs from owned {field}")
            current_source = True
            status = cell["status"]
            counter, oracle = cell.get("family_candidate_ir"), cell.get("current_regex_ir")
            evidence = {"round": name, "cell": cell}
        elif feature:
            if feature["input_sha256"] != loss["input_sha256"] or feature["pattern"] != loss["pattern"]:
                raise ValueError(f"{identity}: feature input/pattern differs from owned loss")
            if feature["reps"] != loss["iterations"]:
                raise ValueError(f"{identity}: feature iteration contract differs")
            status = feature["status"]
            counter = (feature["family_candidate_ir"] if current_features
                       else feature["final_regexity"]["Ir"])
            oracle = feature["current_regex"]["Ir"]
            current_source = current_features
            evidence = {"round": "features_candidate", "native_source_id": identity,
                        "cell": feature}
        else:
            status, counter, oracle = "awaiting_separate_native_replay", None, None
            evidence = {"source": loss["source"], "reason": "outside the 1940 native Pike inventory"}
        losses.append({
            "id": identity, "original": loss, "status": status,
            "diagnostic_kind": loss["diagnostic_kind"], "evidence": evidence,
            "baseline_regexity_ir": loss["baseline_regexity_ir"],
            "baseline_current_regex_ir": loss["current_regex_ir"],
            "family_candidate_ir": counter, "current_regex_ir": oracle,
            "final_regexity_ir": None, "comparison": result(counter, oracle, status),
            "current_native_source_round": current_source,
        })
    kinds = Counter(row["diagnostic_kind"] for row in losses)
    if len(losses) != 913 or kinds != {"selected_public_api": 209, "forced_backend_diagnostic": 704}:
        raise ValueError("owned loss coverage must be all 209 selected plus 704 forced groups")
    report = {
        "schema": "regexity-native-pike-family-audit-v1",
        "measurement": "actual warmed named-region Ir only; no subtraction or wall-clock inference",
        "scope": "family rounds only; every final combined counter remains null",
        "reproduce": {
            "prerequisite": "Production in the existing named checkout must match each frozen source pin.",
            "install": ["bash", "benches/performance_runs/install_tools.sh"],
            "environment": {
                "PATH": "$PWD/target/tools/installed/bin:$PATH",
                "RUSTC_WRAPPER": "", "CARGO_BUILD_JOBS": "1", "REGEXITY_MUTANTS": "1",
                "PYTHONDONTWRITEBYTECODE": "1",
            },
            "family_commands": [
                replay_command(reports[f"{family}_candidate"], family, script)
                for family, script in (("count", "native"), ("existing", "existing"))
                if f"{family}_candidate" in reports
            ],
        },
        "sources": {
            name: {"path": str(path.relative_to(ROOT)), "sha256": digest(path),
                   "provenance": reports[name].get("provenance", reports[name].get("identity"))}
            for name, path in paths.items()
        },
        "inputs": {name: report.get("inputs", {}) for name, report in reports.items()},
        "cells": rows, "static_costs": static,
        "candidate_static_costs": reports.get("count_candidate", {}).get("static_costs", []),
        "owned_losses": losses,
        "summary": {
            "runtime_cells": len(rows), "static_not_applicable": len(static),
            "runtime_statuses": dict(Counter(row["status"] for row in rows)),
            "runtime_comparisons": dict(Counter(row["comparison"] for row in rows)),
            "baseline_runtime_comparisons": dict(Counter(row["baseline_comparison"] for row in rows)),
            "candidate_vs_baseline": dict(Counter(row["candidate_vs_baseline"] for row in rows)),
            "candidate_cells_with_profile_and_header_hashes": sum(
                complete_headers(row["family_candidate"]) for row in rows),
            "baseline_cells_with_profile_and_header_hashes": sum(
                complete_headers(row["baseline"]) for row in rows),
            "owned_loss_groups": len(losses), "owned_loss_kinds": dict(kinds),
            "owned_loss_statuses": dict(Counter(row["status"] for row in losses)),
            "owned_loss_comparisons": dict(Counter(row["comparison"] for row in losses)),
            "current_source_owned_loss_comparisons": dict(Counter(
                row["comparison"] for row in losses if row["current_native_source_round"])),
            "historical_feature_source_owned_loss_comparisons": dict(Counter(
                row["comparison"] for row in losses if not row["current_native_source_round"]
                and row["id"] in features)),
            "owned_loss_comparisons_by_kind": {
                kind: dict(Counter(row["comparison"] for row in losses
                                   if row["diagnostic_kind"] == kind))
                for kind in kinds
            },
        },
    }
    data = (json.dumps(report, sort_keys=True, separators=(",", ":")) + "\n").encode()
    output.write_bytes(gzip.compress(data, mtime=0) if output.suffix == ".gz" else data)
    print(json.dumps(report["summary"], sort_keys=True))


if __name__ == "__main__":
    main()
