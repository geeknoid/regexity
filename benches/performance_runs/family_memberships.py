#!/usr/bin/env python3
"""Export concrete family memberships without promoting staged counters to final."""
import argparse
import json
from pathlib import Path

from family_replay import ROOT, load, materialize, save, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--literal-checkpoint", type=Path, action="append", default=[])
    parser.add_argument("--anchor-frontier", type=Path)
    parser.add_argument("--family-baseline", type=Path, action="append", default=[])
    parser.add_argument("--family-candidate", type=Path, action="append", default=[])
    parser.add_argument("--native-pike-candidate", type=Path, action="append", default=[])
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    sources = [
        *((path, "literal") for path in args.literal_checkpoint),
        *([(args.anchor_frontier, "anchors")] if args.anchor_frontier else []),
        *((path, "baseline") for path in args.family_baseline),
        *((path, "candidate") for path in args.family_candidate),
        *((path, "pike_candidate") for path in args.native_pike_candidate),
    ]
    for path in [args.output, *(path for path, _ in sources)]:
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all snapshot paths must remain inside the checkout")
    cells, inputs, coverage = {}, {}, {}
    for path, kind in sources:
        report = load(path)
        origin = str(path.resolve().relative_to(ROOT))
        coverage[origin] = {"sha256": sha(path.read_bytes()), "kind": kind}
        coverage[origin]["source_sets"] = report.get("sources", report.get("source_sets", {}))
        coverage[origin]["candidate_source_map"] = report.get("final_source_sha256")
        provenance_cache = {}

        def provenance(value, original_ref=None):
            if value is None:
                return None
            if original_ref is not None and original_ref in provenance_cache:
                return provenance_cache[original_ref]
            key = sha(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())
            coverage[origin].setdefault("provenances", {})[key] = value
            reference = {"source_manifest": origin, "provenance_ref": key}
            if original_ref is not None:
                provenance_cache[original_ref] = reference
                coverage[origin].setdefault("provenance_aliases", {})[original_ref] = key
            return reference

        def candidate_snapshot(row):
            measured = row.get("candidate") or row
            evidence = measured.get("evidence") or {}
            ours_profile = evidence.get("regexity") if "regexity" in evidence else evidence
            reference_profile = evidence.get("regex")
            return {
                "regexity_ir": measured.get("family_candidate_regexity_ir",
                    measured.get("family_candidate_ir", measured.get("final_regexity_ir"))),
                "reference_ir": measured.get("family_candidate_reference_ir",
                    measured.get("family_candidate_current_regex_ir",
                        measured.get("final_reference_ir", measured.get("current_regex_ir")))),
                "status": measured.get("status"), "parity": measured.get("parity"),
                "invalidated_measurement": measured.get("invalidated_measurement"),
                "native_cell_id": row.get("id", row.get("canonical_id")),
                "ownership_scope": "native_pike_family" if kind == "pike_candidate" else None,
                "native_iterations": measured.get("native_iterations",
                    measured.get("iterations", measured.get("reps"))),
                "source_contract": {
                    "source": row.get("source"),
                    "native_wrapper": row.get("native_contract", row.get("native_descriptor")),
                    "native_source_member": (
                        row.get("native_key") if report.get("schema") ==
                        "regexity-native-pike-count-v1" else None),
                },
                "diagnostic_kind": row.get("diagnostic_kind") or (
                    "forced_backend_diagnostic" if row.get("variant") in (
                        "forced", "nfa", "cps", "requested-cps", "count-cps")
                    or row.get("force_backend") or row.get("force_operation")
                    or str(row.get("backend", "")).startswith("forced_")
                    or row.get("requested_backend") in ("Nfa", "Cps", "Dfa")
                    or row.get("requested_count_backend") in ("Nfa", "Cps", "Dfa")
                    else "selected_public_api"),
                "reported_route": {key: row[key] for key in (
                    "primary_backend", "count_backend", "backend", "requested_backend",
                    "requested_count_backend", "actual_backend_variant",
                ) if row.get(key) is not None},
                "profiles": {
                    "ours": measured.get("family_candidate_region",
                        measured.get("profile_evidence", ours_profile or None)),
                    "reference": measured.get("current_regex",
                        measured.get("reference_profile_evidence",
                            measured.get("reference_evidence", reference_profile))),
                },
                "certification": "reported isolated snapshot; not fresh source-pin admission",
                "provenance": provenance(
                    measured.get("provenance") or report.get("provenances", {}).get(
                        row.get("candidate_provenance_ref")) or report.get("provenance")
                    or report.get("native_source_identity") or report.get("identity"),
                    row.get("candidate_provenance_ref")),
            }

        for key, value in report.get("inputs", {}).items():
            recipe = value.get("input_recipe", value.get("recipe", value))
            if key in inputs and inputs[key] != recipe:
                if sha(materialize(inputs[key])) != sha(materialize(recipe)):
                    raise ValueError(f"snapshot input reference differs: {origin}: {key}")
            inputs[key] = recipe
        if kind == "literal":
            sections = report["sections"]
            coverage[origin]["source_membership_counts"] = {
                section: len(rows) for section, rows in sections.items()
            }
        else:
            sections = {"cells": report["cells"]}
        for section, rows in sections.items():
            if kind == "literal" and section not in ("literal", "word_set", "unicode"):
                coverage[origin].setdefault("native_memberships", {})[section] = [{
                    "id": row.get("id", row.get("canonical_id")),
                    "native_key": row.get("native_key"),
                    "pattern": row.get("pattern"),
                    "input_sha256": row.get("input_sha256"),
                    "operation": row.get("operation"),
                    "iterations": row.get("iterations", row.get("reps")),
                    "candidate_provenance_ref": row.get("candidate_provenance_ref"),
                    "candidate": candidate_snapshot(row),
                } for row in rows]
                continue
            for original in rows:
                row = dict(original)
                if "id" not in row:
                    row["id"] = row["canonical_id"]
                    row.setdefault("family", "features")
                    row.setdefault("iterations", row.get("reps"))
                    row.setdefault("source", "crates/regexity/benches/feature_cases.rs")
                if row.get("pattern_ref"):
                    row["pattern"] = report["patterns"][row["pattern_ref"]]
                if kind == "literal":
                    baseline = provenance(report["provenances"].get(
                        row.get("baseline_provenance_ref")), row.get("baseline_provenance_ref"))
                else:
                    baseline = provenance(row.get("provenance") if kind == "baseline"
                                          else row.get("baseline_provenance"))
                recipe = row.get("input_recipe")
                if isinstance(recipe, dict) and recipe.get("table") == "inputs":
                    recipe = inputs[recipe["sha256"]]
                if recipe is None and row.get("input_recipe_ref"):
                    recipe = inputs.get(row["input_recipe_ref"])
                if isinstance(recipe, dict) and "input_recipe" in recipe:
                    recipe = recipe["input_recipe"]
                if recipe is None:
                    recipe = report.get("native_inputs", {}).get(row.get("input_sha256"))
                if isinstance(recipe, dict) and "recipe" in recipe:
                    recipe = recipe["recipe"]
                if recipe is not None and recipe.get("kind") not in (
                        "source_function", "native_p12_materialize"):
                    data = materialize(recipe)
                    if sha(data) != row["input_sha256"]:
                        raise ValueError(f"snapshot input differs: {origin}: {row['id']}")
                    row["input_recipe"] = recipe
                baseline_ir = row.get("baseline_regexity_ir")
                snapshot = candidate_snapshot(row) if kind != "baseline" else None
                candidate_ir = snapshot["regexity_ir"] if snapshot is not None else None
                row["family_snapshot_measurements"] = {origin: {
                    "baseline": {
                        "regexity_ir": baseline_ir,
                        "reference_ir": row.get("baseline_regex_ir", row.get("current_regex_ir")),
                        "provenance": baseline,
                        "status": row.get("baseline_status", (
                            "reported_baseline_counter" if isinstance(baseline_ir, int)
                            else row.get("status"))),
                        "certification": "retained source snapshot; not new canonical certification",
                    },
                    "candidate": {
                        **snapshot,
                        "source_fingerprint": (
                            sha(json.dumps(report["final_source_sha256"], sort_keys=True).encode())
                            if report.get("final_source_sha256") is not None else None),
                    } if snapshot is not None and (
                        candidate_ir is not None or row.get("invalidated_measurement")
                        or kind in ("candidate", "pike_candidate")) else None,
                }}
                row.pop("provenance", None)
                row.pop("baseline_provenance", None)
                row["family_snapshot_memberships"] = [{"source": origin, "section": section}]
                for key in ("baseline_regexity_ir", "current_regex_ir", "final_regexity_ir"):
                    row[key] = None
                row["status"] = ("measured_provenance_incomplete"
                                 if isinstance(baseline_ir, int) else "unmeasured")
                row["family_snapshot_baseline_certification"] = "not_certified_as_fresh_baseline"
                row["parity"] = "not_run"
                if kind == "literal" and section in ("literal", "word_set", "unicode"):
                    row["coverage"] = "semantic_contract_extension"
                elif row.get("family") == "anchors_heldout":
                    row["coverage"] = "semantic_contract_extension"
                else:
                    row.setdefault("coverage", "canonical_existing")
                previous = cells.get(row["id"])
                if previous is None:
                    cells[row["id"]] = row
                else:
                    for key in ("pattern", "patterns", "input_sha256", "operation", "iterations"):
                        if previous.get(key) != row.get(key):
                            raise ValueError(f"snapshot membership contract differs: {row['id']}: {key}")
                    previous["family_snapshot_measurements"].update(
                        row["family_snapshot_measurements"])
                    previous["family_snapshot_memberships"].extend(row["family_snapshot_memberships"])
    save(args.output, {
        "schema": "regexity-cell-inventory-v1",
        "measurement": "concrete source memberships and staged evidence only; no new counters",
        "coverage": coverage, "inputs": inputs, "cells": list(cells.values()),
        "policy": "Family candidates and uncertified baseline snapshots never populate final counters.",
    })


if __name__ == "__main__":
    main()
