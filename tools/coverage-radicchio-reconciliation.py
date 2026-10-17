#!/usr/bin/env python3
"""Reconcile retained canonical coverage evidence without collecting measurements."""

import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile


ROOT = Path(__file__).resolve().parents[1]
HERE = ROOT / "benches/performance_runs"
OUTPUT = HERE / "coverage-radicchio-reconciliation.json"
REVIEWED_REF = "fe1f5686240f21fbab4966cf313bd4b150c48244"
EXPECTED_FINGERPRINT = "df379a6b41f79d3e8cc9ccbf95a0556e7fcb577741eb69b04f5ddc520cefa963"
CORPUS_SHA256 = "414057bb61082145638a755c3f54d2b49352b1d64ac583eb63251078043ac031"
MANIFEST = HERE / "sswork_all_expression_contracts.json.gz"
sys.path.insert(0, str(HERE))

from corpus_batch_measure import fingerprints, production_fingerprint
from corpus_coverage_summary import verify_cell, verify_report


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def binding(path):
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())}


def load(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if path.suffix == ".gz" else data)


def id_digest(ids):
    return sha(json.dumps(sorted(ids), separators=(",", ":")).encode())


def owner(cell):
    value = int(cell["pattern_sha256"], 16)
    return value % 24, (value // 24) % 8


def pair(cell, stage):
    ours, reference = {
        "baseline": ("baseline_regexity_ir", "current_regex_ir"),
        "candidate": ("family_candidate_regexity_ir", "family_candidate_reference_ir"),
        "final": ("final_regexity_ir", "final_reference_ir"),
    }[stage]
    return cell.get(ours), cell.get(reference)


def totals(pairs):
    return {
        "pairs": len(pairs),
        "strict_wins": sum(ours < reference for ours, reference in pairs),
        "losses_including_equality": sum(ours >= reference for ours, reference in pairs),
        "equalities": sum(ours == reference for ours, reference in pairs),
    }


def historical_report(name, admission):
    path = HERE / name
    report = load(path)
    observations = []
    for cell in report["cells"]:
        if cell["status"] != "measured":
            continue
        ours, reference = pair(cell, report["stage"])
        require(type(ours) is int and type(reference) is int, name + ": missing paired Ir")
        observations.append((ours, reference))
    return {
        "artifact": binding(path),
        "production_ref": report.get("production_ref", report.get("baseline_ref")),
        "production_fingerprint": report.get("production_fingerprint"),
        "stage": report["stage"],
        "declared_cells": len(report["cells"]),
        "statuses": dict(Counter(cell["status"] for cell in report["cells"])),
        "reported_paired_ir": totals(observations),
        "admission": admission,
        "current_source_admitted_pairs": 0,
        "cold_region_pairs": 0,
    }


def reconcile():
    manifest = load(MANIFEST)
    corpus_path = ROOT / "expressions.json"
    corpus = load(corpus_path)
    require(sha(corpus_path.read_bytes()) == CORPUS_SHA256, "canonical corpus changed")
    require(len(corpus) == 16728, "unexpected corpus length")
    cells = manifest["cells"]
    regimes = manifest["regimes"]
    require(len(regimes) == 13 and len(set(regimes)) == 13, "unexpected regimes")
    canonical = {cell["id"]: cell for cell in cells}
    require(len(cells) == len(canonical) == 217464, "canonical IDs missing or duplicated")
    groups = defaultdict(list)
    expression_regimes = defaultdict(set)
    for cell in cells:
        index = cell["expression_index"]
        pattern = corpus[index]["expression"]
        require(cell["pattern"] == pattern, "canonical pattern differs")
        require(cell["pattern_sha256"] == sha(pattern.encode()), "pattern digest differs")
        require(cell["id"] == f"all-expressions/{index}/{cell['regime']}/count", "ID differs")
        require(cell["operation"] == "count" and cell["dialect"] == "Rust", "contract differs")
        require(cell["iterations"] == 1, "iteration contract differs")
        expression_regimes[index].add(cell["regime"])
        groups[owner(cell)].append(cell)
    require(set(expression_regimes) == set(range(16728)), "expression index missing")
    require(all(value == set(regimes) for value in expression_regimes.values()),
            "expression regime missing")
    require(set(groups) == {(s, p) for s in range(24) for p in range(8)},
            "inventory partition missing")

    dispatch_path = HERE / "sswork_bounded_count_dispatch.json.gz"
    dispatch = load(dispatch_path)
    dispatch_groups = {(row["shard_index"], row["partition_index"]): row
                       for row in dispatch["partitions"]}
    require(len(dispatch["partitions"]) == len(dispatch_groups) == 192,
            "dispatch partition duplicate or missing")
    require(dispatch["cell_ids_sha256"] == id_digest(canonical), "global ID digest differs")
    census_path = HERE / "sswork_expression_compile_census.json.gz"
    census = load(census_path)
    compile_rows = {row["index"]: row for row in census["expressions"]}
    require(len(census["expressions"]) == len(compile_rows) == 16728, "census index differs")
    require(set(compile_rows) == set(range(16728)), "census index missing")
    for row in compile_rows.values():
        require(row["pattern_sha256"] == sha(corpus[row["index"]]["expression"].encode()),
                "census pattern differs")
    reference_counts = Counter(row["reference"]["status"] for row in compile_rows.values())
    require(reference_counts == {"accepted": 15307, "syntax_rejected": 1417,
                                 "resource_failure": 4}, "reference census differs")

    sources = fingerprints()
    fingerprint = production_fingerprint(sources)
    require(fingerprint == EXPECTED_FINGERPRINT, "reviewed production source changed")
    subprocess.run(["git", "diff", "--quiet", REVIEWED_REF, "--", *sorted(sources)],
                   cwd=ROOT, check=True)
    report_path = HERE / "sswork_4ab_expression01.json.gz"
    report = load(report_path)
    require(report["production_fingerprint"] != fingerprint, "historical source became current")
    historical_groups = defaultdict(list)
    raw_bindings = []
    for cell in report["cells"]:
        require(cell["status"] == "measured", "unexpected historical cell status")
        require(cell["id"] in canonical, "historical noncanonical cell")
        verify_cell(cell, report, canonical)
        historical_groups[owner(cell)].append(cell)
        raw_bindings.append({
            "id": cell["id"],
            "expression_index": cell["expression_index"],
            "regime": cell["regime"],
            "shard_index": owner(cell)[0],
            "partition_index": owner(cell)[1],
            "regexity_ir": cell["family_candidate_regexity_ir"],
            "reference_ir": cell["family_candidate_reference_ir"],
            "strict_win": cell["family_candidate_regexity_ir"]
            < cell["family_candidate_reference_ir"],
            "raw_archive": cell["durable_raw_archive"],
            "runtime_invocation": cell["runtime_invocation"],
            "cell_certificate_verified": True,
            "current_source_admitted": False,
        })
    require(len(raw_bindings) == len({row["id"] for row in raw_bindings}) == 26,
            "historical scope differs")
    resources_path = HERE / "sswork_pinned_tools.json"
    resources = load(resources_path)
    try:
        verify_report(report, MANIFEST, resources)
    except ValueError as error:
        full_report = {"status": "not_admitted_with_retained_current_tool_pins",
                       "error": str(error)}
    else:
        full_report = {"status": "passed", "current_source_admitted": False}
    controller_present = subprocess.run(
        ["git", "cat-file", "-e", report["controller_commit"] + "^{commit}"],
        cwd=ROOT, stderr=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
    ).returncode == 0

    elf_path = HERE / "sswork_4ab_expression01_measured_elf.tar.gz"
    with tarfile.open(elf_path, "r:gz") as archive:
        members = archive.getmembers()
        require(len(members) == 1 and members[0].isfile(), "unexpected retained ELF members")
        member = members[0]
        with archive.extractfile(member) as stream:
            elf = stream.read()
        require(elf.startswith(b"\x7fELF") and member.mode == 0o555, "invalid historical ELF")
        require({row["raw_archive"]["elf_sha256"] for row in raw_bindings} == {sha(elf)},
                "historical ELF does not match cells")
        retained_elf = {
            "artifact": binding(elf_path), "member": member.name, "bytes": len(elf),
            "mode": oct(member.mode), "elf_sha256": sha(elf),
            "scope": "historical_4ab_only_not_fresh_integrated",
        }

    partitions = []
    for coordinate in sorted(groups):
        group = groups[coordinate]
        persisted = dispatch_groups[coordinate]
        digest = id_digest(cell["id"] for cell in group)
        require(persisted["declared_cells"] == len(group), "dispatch count differs")
        require(persisted["cell_ids_sha256"] == digest, "partition ID digest differs")
        require(persisted["measured_pairs"] == 0, "dispatch measurement overlay changed")
        historical = historical_groups[coordinate]
        historical_pairs = [pair(cell, report["stage"]) for cell in historical]
        reference = Counter(compile_rows[cell["expression_index"]]["reference"]["status"]
                            for cell in group)
        partitions.append({
            "shard_index": coordinate[0], "partition_index": coordinate[1],
            "declared_cells": len(group), "cell_ids_sha256": digest,
            "expression_indices": sorted({cell["expression_index"] for cell in group}),
            "reference_compile_cells": dict(reference),
            "persisted_dispatch_comparison_cells": persisted["comparison_statuses"],
            "persisted_dispatch_measured_pairs": 0,
            "current_source": {
                "status": "unmeasured_for_reviewed_source", "pairs": 0,
                "strict_wins": 0, "losses_including_equality": 0,
                "missing_cells": len(group), "complete": False,
            },
            "historical_4ab": {
                **totals(historical_pairs),
                "raw_cell_certificates_verified": len(historical),
                "full_report_admitted_with_retained_current_tools": 0,
                "missing_cells": len(group) - len(historical), "complete": False,
                "status": "partial_historical_only" if historical else "unmeasured",
                "cell_ids": [cell["id"] for cell in historical],
            },
        })

    campaigns = [
        ("corpus-recovered-000.json.gz", "provisional_not_strict_certified"),
        ("corpus-resume008.json.gz", "provisional_not_strict_certified"),
        ("corpus-resume016.json.gz", "provisional_not_strict_certified"),
        ("corpus-resume024.json.gz", "provisional_not_strict_certified"),
        ("corpus-strict-000.json.gz", "unmeasured"),
        ("corpus-strict008.json.gz", "unmeasured"),
        ("corpus-strict016.json.gz", "unmeasured"),
        ("corpus-strict024.json.gz", "legacy_verified_label_missing_runtime_invocation"),
        ("current922-corpus/job0000/report.json", "historical_other_source_not_recertified"),
        ("sswork_expression_first8_current.json.gz", "superseded_prerequisite_build_timeouts"),
        ("sswork_expression_first8_warm.json.gz", "legacy_missing_runtime_invocation"),
        ("sswork_expression_next8_warm.json.gz", "legacy_missing_runtime_invocation"),
        ("sswork_4ab_expression01.json.gz", "historical_raw26_verified_full_report_not_admitted"),
        ("sswork_4ab_expression1_prewarm.json.gz", "duplicate_4ab_cells_not_additional_coverage"),
        ("sswork_original_corpus_interrupted.json.gz", "unmeasured_incomplete_raw_profiles"),
    ]
    historical_reports = [historical_report(name, status) for name, status in campaigns]
    session_path = HERE / "sswork_session_coverage.json.gz"
    session = load(session_path)
    old_census = next(row for row in session["sources"]
                      if row["path"] == str(census_path.relative_to(ROOT)))
    reference_resources = [
        {"expression_index": row["index"], "shard_index": owner({
            "pattern_sha256": row["pattern_sha256"]})[0],
         "partition_index": owner({"pattern_sha256": row["pattern_sha256"]})[1],
         "cells": 13, "diagnostic": row["reference"]["diagnostic"]}
        for row in compile_rows.values() if row["reference"]["status"] == "resource_failure"
    ]
    return {
        "schema": "coverage-radicchio-reconciliation-v1",
        "generator": binding(Path(__file__).resolve()),
        "scope": "read_only_evidence_reconciliation_not_production_optimization_review",
        "reviewed_source": {
            "production_ref": REVIEWED_REF, "production_fingerprint": fingerprint,
            "fingerprint_scheme": "existing_collector_compact_sorted_crates_source_map",
            "fingerprint_caveat": "Includes colocated test files; not a test performance review. "
            "Root build configuration and harness additionally bound in source_sha256.",
            "source_sha256": sources,
            "historical_4ab_changed_source_map_paths": sorted(
                path for path in set(sources) | set(report["source_sha256"])
                if sources.get(path) != report["source_sha256"].get(path)),
            "fresh_retained_elf": None,
        },
        "canonical_scope": {
            "corpus": binding(corpus_path), "manifest": binding(MANIFEST),
            "expressions": 16728, "regimes": regimes, "declared_cells": 217464,
            "cell_ids_sha256": id_digest(canonical), "operation": "count",
            "dialect": "Rust", "external_corpus_flags": "not_applied",
            "membership": "All manifest cells, including unsupported and resource failures. "
            "Each partition expression_index is expanded across every listed regime; "
            "cell ID is all-expressions/{expression_index}/{regime}/count.",
        },
        "partition_definition": {
            "hash": "integer SHA256(exact pattern UTF-8)",
            "shard_index": "H % 24", "partition_index": "(H // 24) % 8",
            "partition_count": 192, "missing_inventory_partitions": [],
            "historical_dispatch": binding(dispatch_path),
            "historical_dispatch_source_ref": dispatch["source_ref"],
            "historical_dispatch_production_fingerprint": dispatch["production_fingerprint"],
            "not_equivalent_to": ["24 historical current_a7 shards",
                                  "8 mechanism clusters", "2091 eight-expression jobs"],
        },
        "reference_compile_census": {
            "artifact": binding(census_path), "expressions": dict(reference_counts),
            "cells": {key: count * 13 for key, count in reference_counts.items()},
            "resource_failures": reference_resources,
            "denominator_after_classification": 217464,
            "native_frontend_is_not_generated_rust_or_parity_or_ir": True,
        },
        "current_source_coverage": {
            "pairs": 0, "strict_wins": 0, "losses_including_equality": 0,
            "missing_cells": 217464, "complete_partitions": 0,
            "missing_measurement_partitions": [
                [row["shard_index"], row["partition_index"]] for row in partitions],
            "qualification": "No source-matching paired canonical measurements in inspected "
            "retained evidence; not a claim about measurements collected elsewhere.",
        },
        "historical_4ab": {
            "artifact": binding(report_path), "production_ref": report["production_ref"],
            "production_fingerprint": report["production_fingerprint"],
            "controller_commit": report["controller_commit"],
            "controller_commit_present_in_local_shallow_checkout": controller_present,
            "tool_sha256": report["tool_sha256"],
            "retained_current_tool_pins": binding(resources_path),
            "full_report_verification": full_report,
            "cell_certificates_verified": 26,
            **totals([pair(cell, report["stage"]) for cell in report["cells"]]),
            "missing_cells": 217438, "complete_partitions": 0,
            "cold_region_pairs": 0, "current_source_admitted_pairs": 0,
            "retained_elf": retained_elf, "cells": raw_bindings,
            "prewarm_is_duplicate_warm_region_not_cold_evidence": True,
        },
        "historical_report_counts_do_not_sum_across_sources_or_retries": historical_reports,
        "discrepancies": [
            {"issue": "historical_summary_named_current",
             "artifact": binding(HERE / "sswork_coverage_current.json"),
             "summary": load(HERE / "sswork_coverage_current.json"),
             "qualification": "13 expression76 cells at s2p6,11 strict wins2 losses; "
             "historical focused fingerprint scheme, not current integrated coverage."},
            {"issue": "session_ledger_census_binding_stale",
             "artifact": binding(session_path),
             "source_ref": session["production_ref"],
             "production_fingerprint": session["production_fingerprint"],
             "recorded_census": old_census, "retained_census": binding(census_path),
             "binding_matches": old_census["sha256"] == binding(census_path)["sha256"]},
            {"issue": "historical_verification_labels_not_present_schema_admission",
             "legacy_missing_invocation_pairs": {"strict024": 15, "first8": 26, "next8": 11},
             "provisional_e170_pairs": 312, "provisional_e170_strict_certified": 0,
             "interrupted_raw_profile_pairs": 7, "interrupted_admitted_pairs": 0},
        ],
        "admission_policy": {
            "strict_win": "paired named-region Gungraun Ir: regexity_ir < reference_ir",
            "equality": "loss", "cold_region_pairs_in_reviewed_campaigns": 0,
            "parity_runtime_inventory_frontend_acceptance_proxies_are_not_performance": True,
            "unsupported_and_resource_failures_remain_in_217464_denominator": True,
            "historical_full_report_pass_not_inferred_from_cell_certificate_pass": True,
            "hal_owned_expression1_all13_and_stress30_not_collected_or_duplicated": True,
            "no_retrospective_provenance_or_fresh_elf_invented": True,
        },
        "partitions": partitions,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="recompute and compare without writing")
    args = parser.parse_args()
    encoded = json.dumps(reconcile(), indent=2, sort_keys=True) + "\n"
    if args.check:
        require(OUTPUT.read_text() == encoded, "retained reconciliation differs")
        print("Reconciliation matches: 217464 cells, 192 partitions, 26 historical raw pairs.")
    else:
        OUTPUT.write_text(encoded)
        print(str(OUTPUT.relative_to(ROOT)))


if __name__ == "__main__":
    main()
