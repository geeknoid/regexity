#!/usr/bin/env python3
"""Dispatch every unfavorable measured source contract, preserving forced diagnostics."""
import argparse
from collections import Counter, defaultdict
import gzip
import json
from pathlib import Path
import re

from canonical_inventory import FAMILY_OWNERS, load_reports, normalize_family_report, pinned_source_hash
from corpus_mechanism_clusters import OWNERS as CORPUS_OWNERS, plan_backend, route as corpus_route
from family_replay import ROOT, load, materialize, save, sha

SPAN_OWNER = "01a14398-f294-74f0-b003-886ffd026251"
NFA_OWNER = "01a143aa-c009-72f9-bbaf-c0aba6310c46"
FORCED_NFA_OWNER = "01a143aa-18af-71d9-9d28-1bfbbc9c3073"
DFA_OWNER = "01a14327-0f35-763e-9991-a6b2f710578b"
CPS_OWNER = "01a14307-f065-7015-a0a7-61255ee25e0e"
CI_OWNER = "01a14327-98bb-7031-a856-4d11473274ae"
SCALAR_COUNT_OWNER = "01a14353-ca05-71b9-bf92-2ddb8afad452"
ANCHORED_COUNT_OWNER = "01a14353-4c42-721e-893b-7ff3729fabb2"
SPAN_COUNT_OWNER = "01a14354-5344-71fe-ae65-31f0863e09e5"
CORPUS_CPS_OWNER = "01a1435e-dd01-73c9-82db-b2a0b40af332"


def algorithm_owner(row, route, suggested):
    operation = row["operation"]
    identity = row["id"]
    forced_nfa = (row.get("force_backend") == "Nfa"
                  or (row.get("source_options") or {}).get("requested_backend") == "Nfa"
                  or "Nfa" in str(row.get("force_operation") or "")
                  or "forced" in str(row.get("backend") or "").lower()
                  or row.get("diagnostic_kind") == "forced_backend_diagnostic")
    if identity.removeprefix("source/") == "semantic/ci-count-disabled-unicode-orbit":
        return SCALAR_COUNT_OWNER
    if row.get("family") == "corpus_losses":
        outcome = row.get("compile_outcome") or {}
        backend = outcome.get("count_backend", route)
        if backend in ("CountKernel(Anchored)", "CountKernel(EndAnchored)"):
            return ANCHORED_COUNT_OWNER
        if backend == "Span":
            return SPAN_COUNT_OWNER
        mechanism, _ = corpus_route(backend, plan_backend(outcome.get("find_plan")))
        if mechanism == "cps":
            return CORPUS_CPS_OWNER
        if backend == "NotGenerated" and plan_backend(outcome.get("find_plan")) == "OnePass":
            return SPAN_COUNT_OWNER
        if backend == "CountKernel(OptionalPrefixLiterals)":
            return FAMILY_OWNERS["literal"]
        if mechanism == "structural_count_unassigned":
            return SCALAR_COUNT_OWNER
        return CORPUS_OWNERS.get(mechanism, CORPUS_OWNERS["supervisor"])
    if identity.startswith("curated_runtime/02-literal-alternate/"):
        return FAMILY_OWNERS["literal"]
    if (row.get("pattern") == "(?i)(JRV)"
            and operation in ("is_match", "find", "captures")):
        return CI_OWNER
    if row.get("family") in ("captures", "dfa_heldout"):
        return DFA_OWNER if operation == "count" else FAMILY_OWNERS["captures"]
    if any(suite in identity for suite in (
            "/pike_count_attribution/", "/pike_attribution/", "/pike_geometric/")):
        forced = (forced_nfa or row.get("force_operation")
                 or row.get("variant") in ("forced", "nfa")
                 or str(row.get("backend", "")).startswith("forced"))
        return FORCED_NFA_OWNER if forced else NFA_OWNER
    if operation == "count":
        if route == "Span":
            return SPAN_COUNT_OWNER
        if route in ("CountKernel(Record)", "CountKernel(Deterministic)",
                     "CountKernel(NumericToken)"):
            return SCALAR_COUNT_OWNER
        if route in ("CountKernel(Anchored)", "CountKernel(EndAnchored)"):
            return ANCHORED_COUNT_OWNER
    _, specialist = track(row, route)
    if specialist in (FAMILY_OWNERS["unicode"], FAMILY_OWNERS["anchors"]):
        return specialist
    if route == "Cps":
        return CPS_OWNER
    requested = (row.get("source_options") or {}).get("requested_backend")
    if requested in ("Cps", "Nfa", "Dfa"):
        return {"Cps": CPS_OWNER, "Nfa": FORCED_NFA_OWNER, "Dfa": DFA_OWNER}[requested]
    if operation.startswith("captures"):
        return FAMILY_OWNERS["captures"]
    if route == "Nfa" or "forced_Nfa" in route:
        return FORCED_NFA_OWNER if forced_nfa or "forced_Nfa" in route else NFA_OWNER
    if route == "Dfa":
        return DFA_OWNER
    if route == "Span" or route == "CountKernel(ClassRun)":
        return SPAN_OWNER
    if route == "OnePass":
        return FAMILY_OWNERS["delivered_onepass"]
    if "Unicode" in route:
        return FAMILY_OWNERS["unicode"]
    if any(term in route for term in ("Literal", "OptionalPrefix", "DisjointSuffix")):
        return FAMILY_OWNERS["literal"]
    if any(term in route for term in ("Anchored", "Reverse")):
        return FAMILY_OWNERS["anchors"]
    return suggested or SPAN_OWNER


def track(row, route):
    name = "/".join(str(row.get(key, "")) for key in ("id", "name", "native_family", "family"))
    pattern = row.get("pattern") or ""
    operation = row["operation"]
    if operation == "set" or row.get("matcher") == "LiteralSet":
        return "literal_sets", FAMILY_OWNERS["literal"]
    if operation.startswith("captures") or "captures" in name or "/caps/" in name:
        return "capture_replay_and_slots", FAMILY_OWNERS["captures"]
    if ("unicode" in name or r"\p{" in pattern
            or any(ord(char) > 127 for char in pattern)):
        return "unicode_scanning", FAMILY_OWNERS["unicode"]
    if "anchor/" in name or "anchor-" in name or "prefilter/line-literal-miss" in name:
        return "anchored_search", FAMILY_OWNERS["anchors"]
    if "bounded" in name or "capitals" in name or re.search(r"\{\d+,\d+\}", pattern):
        return "bounded_repetition", FAMILY_OWNERS["bounded"]
    if ((route or "").startswith(("CountKernel(LiteralSet)", "CountKernel(ExactLiteral)"))
            or ("prefilter/" in name and route is None)
            or not re.search(r"[\[\](){}.*+?^$\\]", pattern)):
        return "literal_prefilter_and_word_sets", FAMILY_OWNERS["literal"]
    if "dfa/" in name:
        return "general_dfa_and_candidate_scanning", None
    if "class/" in name or "run/" in name or "loop/" in name:
        return "general_character_class_and_loop_scanning", None
    if "|" in pattern:
        return "general_structural_alternation", None
    return "general_structural_matching", None


def count_route_proof(row, metadata, provenance):
    if not metadata or row.get("family") != "corpus_losses":
        return row
    proof = metadata["members"].get(str(row.get("expression_index")))
    outcome = row.get("compile_outcome") or {}
    if not proof or proof.get("find_plan_projection") != "operation_portfolio":
        return row
    missing = (not outcome.get("count_backend") or (
        outcome["count_backend"] == "NotGenerated" and not outcome.get("find_plan")))
    if not missing:
        return row
    if (proof["pattern_sha256"] != sha(row["pattern"].encode())
            or outcome.get("count_backend", proof["count_backend"]) != proof["count_backend"]):
        raise ValueError(f"Count fallback compiler contract differs: {row['id']}")
    return dict(row, compile_outcome=dict(
        outcome, **{key: proof[key] for key in ("count_backend", "count_plan", "find_plan")},
        find_plan_projection="operation_portfolio"),
        compiler_route_provenance=provenance)


def measurement_signature(row):
    evidence = {key: row.get(key) for key in (
        "pattern", "patterns", "input_sha256", "operation", "flags", "dialect",
        "baseline_regexity_ir", "current_regex_ir", "final_regexity_ir",
        "family_candidate_regexity_ir", "native_profiles", "raw_profiles", "profiles",
        "baseline_provenance",
    )}
    evidence["flags"] = row.get("flags") or ""
    evidence["dialect"] = row.get("dialect") or "Rust"
    evidence["iterations"] = row.get("native_iterations", row.get("iterations", row.get("reps")))
    return sha(json.dumps(evidence, sort_keys=True).encode())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--results", type=Path, action="append", default=[])
    parser.add_argument("--git-results", action="append", default=[])
    parser.add_argument("--routes", type=Path, action="append", default=[])
    parser.add_argument("--native-routes", type=Path)
    parser.add_argument("--count-metadata", type=Path,
                        help="source-pinned actual Find portfolio proof for public Count fallback")
    parser.add_argument("--seed", type=Path,
                        help="refresh durable loss dispatch without private source checkouts")
    parser.add_argument("--inventory", type=Path,
                        default=ROOT / "benches/performance_runs/canonical_registry.json.gz")
    parser.add_argument("--output", type=Path,
                        default=ROOT / "benches/performance_runs/loss_registry.json.gz")
    parser.add_argument("--owner-output-dir", type=Path,
                        help="export small self-contained manifests for each assigned owner")
    args = parser.parse_args()
    for path in [*args.results, args.output, args.inventory,
                 *args.routes, *([args.seed] if args.seed else []),
                 *([args.owner_output_dir] if args.owner_output_dir else []),
                 *([args.count_metadata] if args.count_metadata else []),
                 *([args.native_routes] if args.native_routes else [])]:
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all artifact paths must be inside repository")
    routes = {}
    count_metadata = None
    count_metadata_provenance = None
    if args.count_metadata:
        count_metadata = load(args.count_metadata)
        for path, expected in count_metadata["source_sha256"].items():
            if pinned_source_hash(path) != expected:
                raise ValueError(f"Count metadata baseline source differs: {path}")
        count_metadata_provenance = {
            "source": str(args.count_metadata.relative_to(ROOT)
                          if args.count_metadata.is_absolute() else args.count_metadata),
            "report_sha256": sha(args.count_metadata.read_bytes()),
            "source_fingerprint": count_metadata["source_fingerprint"],
            "executable_sha256": count_metadata["executable_sha256"],
            "measurement": "compiler metadata only; not instruction counters",
        }
    inventory = load(args.inventory)
    inventory_cells = {row["id"]: row for row in inventory["cells"]}
    recipes = dict(inventory.get("inputs", {}))
    for row in inventory["cells"]:
        if row.get("input_sha256") and isinstance(row.get("input_recipe"), dict):
            recipes.setdefault(row["input_sha256"], row["input_recipe"])
    for path in args.routes:
        for row in json.loads(path.read_text()):
            if row["id"] in routes and routes[row["id"]] != row:
                raise ValueError(f"conflicting planner facts: {row['id']}")
            routes[row["id"]] = row
    native_routes = {}
    if args.native_routes:
        report = json.loads(args.native_routes.read_text())
        native_routes = {(row["family"], row["variant"]): row for row in report["cells"]}
    losses = []
    loss_inputs = {}
    summaries = {}
    reports = []
    incoming = load_reports(args.results, args.git_results)
    incoming_ids = set()
    incoming_measurements = {}
    for _, raw in incoming:
        report = json.loads(gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw)
        rows = report["cells"]
        rows = rows.values() if isinstance(rows, dict) else rows
        incoming_ids.update(row.get("id", row.get("key")) for row in rows)
        rows = report["cells"]
        rows = rows.values() if isinstance(rows, dict) else rows
        incoming_measurements.update(
            (row.get("id", row.get("key")), measurement_signature(row)) for row in rows)
    superseded = []
    prior_by_id = {}
    seed_summaries = {}
    if args.seed:
        seed = load(args.seed)
        recipes.update(seed.get("inputs", {}))
        seed_summaries = seed["source_summaries"]
        summaries.update(seed_summaries)
        superseded.extend(seed.get("superseded_measurements", []))
        seeded = defaultdict(list)
        for row in seed["losses"]:
            prior_by_id[row["id"]] = row
            if row["id"] in incoming_ids:
                if measurement_signature(row) != incoming_measurements[row["id"]]:
                    superseded.append(row)
                continue
            seeded[row["source_report"]].append(row)
        reports.extend((origin, {"cells": rows})
                       for origin, rows in seeded.items())
    reports.extend(incoming)
    for origin, raw in reports:
        report = (raw if isinstance(raw, dict) else
                  json.loads(gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw))
        report_sha = None if isinstance(raw, dict) else sha(raw)
        if report.get("baseline_source_sha256") and report.get("stage") == "final":
            report = normalize_family_report(report)
            report["cells"] = [dict(
                row,
                family_candidate_regexity_ir=row["family_candidate_measurement"]["regexity_ir"],
                family_candidate_reference_ir=row["family_candidate_measurement"]["reference_ir"],
                family_candidate_provenance=row["family_candidate_measurement"]["provenance"],
            ) for row in report["cells"]]
        rows = report["cells"]
        if isinstance(rows, dict):
            rows = list(rows.values())
        if report.get("suite") == "batch_economics":
            rows = [dict(row, id=row["key"], operation=row["operation"].lower(),
                         family="batch_economics", variant=row["mode"],
                         native_contract={key: row[key] for key in (
                             "cohort", "size", "mode", "member", "native_recipe_sha256")})
                    for row in rows]
        if report.get("schema") == "regexity-dfa-capture-evidence-v1":
            rows = [dict(row, family_candidate_regexity_ir=row["final_regexity_ir"],
                         family_candidate_provenance=row["candidate_provenance"],
                         final_regexity_ir=None) for row in rows]
        availability = Counter()
        groups = {}
        for row in rows:
            row = count_route_proof(row, count_metadata, count_metadata_provenance)
            if row.get("status") == "transferred_to_specialist":
                availability["transferred_to_specialist"] += 1
                continue
            if (row.get("operation") == "compilation" or row.get("kind") == "compilation"
                    or row.get("record_kind") == "compiler"
                    or row.get("status") == "measured_compile"):
                availability["compilation_not_matching"] += 1
                continue
            baseline, reference = row.get("baseline_regexity_ir"), row.get("current_regex_ir")
            if baseline is None or reference is None:
                availability[("baseline_only" if baseline is not None else "reference_only"
                              if reference is not None else "unmeasured_or_failed")] += 1
                continue
            if not isinstance(baseline, int) or not isinstance(reference, int) or reference <= 0:
                raise ValueError(f"invalid measured instruction pair: {origin}: {row['id']}")
            identity = row["id"]
            if identity.startswith("baseline/pike_attribution/") and not row.get("engine_record_aliases"):
                identity = identity.rsplit("/", 1)[0]
            canonical_id = identity
            if row.get("native_profiles"):
                contract = {key: row.get(key) for key in (
                    "pattern", "patterns", "input_sha256", "operation", "native_iterations",
                    "source", "source_options", "flags", "dialect")}
                contract["profiles"] = {engine: profile["sha256"]
                                        for engine, profile in row["native_profiles"].items()}
                identity = "native-profile-pair/" + sha(
                    json.dumps(contract, sort_keys=True).encode())
            if identity in groups:
                previous = groups[identity]
                if (baseline, reference) != (previous["baseline_regexity_ir"],
                                            previous["current_regex_ir"]):
                    raise ValueError(f"native engine aliases disagree: {identity}")
                previous["engine_record_aliases"].append(row["id"])
                continue
            group = dict(row, canonical_operation_id=canonical_id,
                         engine_record_aliases=row.get("engine_record_aliases", [row["id"]]))
            groups[identity] = group
        outcomes = Counter()
        for identity, row in groups.items():
            baseline, reference = row["baseline_regexity_ir"], row["current_regex_ir"]
            comparison = "loss" if baseline > reference else "win" if baseline < reference else "tie"
            outcomes[comparison] += 1
            if comparison != "loss":
                continue
            route = routes.get(row["id"], {})
            previous = prior_by_id.get(row["id"], {})
            if (not route and previous.get("route_status") == "exported_planner_facts"
                    and all(row.get(key) == previous.get(key)
                            for key in ("pattern", "input_sha256", "operation"))):
                route = {key: previous[key] for key in (
                    "route", "operation_backend", "primary_backend", "dispatch", "operation_work")
                         if previous.get(key) is not None}
            native = native_routes.get((row.get("native_family"), row.get("variant")))
            if native is not None:
                route = dict(native)
                route["route"] = (native["primary_backend"]
                                  if native["operation_backend"] == "NotGenerated"
                                  else native["operation_backend"])
            if not route and row.get("count_backend"):
                route = {"route": row["count_backend"],
                         "operation_backend": row["count_backend"],
                         "primary_backend": row.get("primary_backend")}
                if route["route"] == "NotGenerated":
                    route["route"] = row["primary_backend"]
            if not route and (row.get("compile_outcome") or {}).get("count_backend"):
                route = {"route": row["compile_outcome"]["count_backend"],
                         "operation_backend": row["compile_outcome"]["count_backend"],
                         "operation_work": row["compile_outcome"].get("count_plan")}
            if not route and row.get("selected_backend"):
                route = {"route": row["selected_backend"]}
            if not route and row.get("route"):
                route = {key: row[key] for key in (
                    "route", "operation_backend", "primary_backend", "dispatch", "operation_work"
                ) if row.get(key) is not None}
            family, owner = track(row, route.get("route"))
            contract = row.get("native_contract") or {}
            backend = row.get("backend", "")
            forced = (row.get("variant") in ("forced", "nfa", "cps", "count-cps")
                      or backend.startswith("forced") or bool(row.get("force_backend"))
                      or bool(row.get("force_operation"))
                      or row.get("diagnostic_kind") == "forced_backend_diagnostic"
                      or (row.get("source_options") or {}).get("requested_backend")
                      in ("Cps", "Nfa", "Dfa"))
            effective_route = route.get("route", backend or "selected_route_not_exported")
            assigned_owner = algorithm_owner(row, effective_route, owner)
            coordinating = {owner} if owner and owner != assigned_owner else set()
            if ("features/" in row["id"] and (
                    "LiteralSet" in effective_route or "ExactLiteral" in effective_route
                    or "RegexSet" in effective_route)):
                coordinating.add(SPAN_OWNER)
            coordinating.discard(assigned_owner)
            canonical = next((inventory_cells[key] for key in (
                row["id"], "source/" + row["id"], "heldout/" + row["id"]
            ) if key in inventory_cells), {})
            recipe = row.get("input_recipe")
            if not isinstance(recipe, dict) or recipe.get("kind") == "source_function":
                recipe = report.get("inputs", {}).get(row.get("input_recipe_ref"))
            if isinstance(recipe, dict) and "input_recipe" in recipe:
                recipe = recipe["input_recipe"]
            if not isinstance(recipe, dict) or recipe.get("kind") == "source_function":
                recipe = (recipes.get(row.get("input_recipe_ref"))
                          or canonical.get("input_recipe") or recipes.get(row.get("input_sha256")))
            if recipe is None and canonical.get("input_recipe_ref"):
                recipe = recipes.get(canonical["input_recipe_ref"])
            recipe_status = "native_adapter_required"
            if isinstance(recipe, dict) and recipe.get("kind") != "source_function":
                data = materialize(recipe)
                if row.get("input_sha256") not in (None, sha(data)):
                    raise ValueError(f"loss input integrity mismatch: {row['id']}")
                recipe_status = "verified_self_contained_recipe"
            recipe_ref = None
            if isinstance(recipe, dict):
                recipe_ref = sha(json.dumps(recipe, sort_keys=True).encode())
                loss_inputs.setdefault(recipe_ref, recipe)
            losses.append({
                "id": row.get("canonical_operation_id", identity),
                "engine_record_aliases": row["engine_record_aliases"],
                "source_report": origin,
                "source_report_sha256": row.get("source_report_sha256", report_sha),
                "source": row.get("source"), "pattern": row.get("pattern"),
                "source_line": row.get("source_line"),
                "expression_index": row.get("expression_index"),
                "patterns": row.get("patterns"), "operation": row["operation"],
                "family": row.get("family", family),
                "flags": row.get("flags", ""), "dialect": row.get("dialect", "Rust"),
                "regime": row.get("regime"), "input_sha256": row.get("input_sha256"),
                "input_recipe_sha256": row.get("input_recipe_sha256"),
                "input_recipe_ref": recipe_ref, "recipe_status": recipe_status,
                "iterations": row.get("native_iterations",
                                      row.get("iterations", row.get("reps"))),
                "baseline_regexity_ir": baseline, "current_regex_ir": reference,
                "final_regexity_ir": row.get("final_regexity_ir"),
                "family_candidate_regexity_ir": row.get("family_candidate_regexity_ir"),
                "family_candidate_reference_ir": row.get("family_candidate_reference_ir", reference),
                "family_candidate_provenance": row.get("family_candidate_provenance"),
                "family_candidate_outcome": (
                    "loss" if row["family_candidate_regexity_ir"] >
                    row.get("family_candidate_reference_ir", reference) else
                    "win" if row["family_candidate_regexity_ir"] <
                    row.get("family_candidate_reference_ir", reference) else "tie"
                ) if row.get("family_candidate_regexity_ir") is not None else None,
                "baseline_to_reference_ratio": baseline / reference,
                "variant": row.get("variant"), "native_contract": contract,
                "source_options": row.get("source_options"),
                "native_invocation": row.get("native_invocation"),
                "source_contract": row.get("source_contract"),
                "compile_outcome": row.get("compile_outcome"),
                "compiler_route_provenance": row.get("compiler_route_provenance"),
                "native_profiles": row.get("native_profiles"),
                "raw_profiles": row.get("raw_profiles"),
                "executable_sha256": row.get("executable_sha256"),
                "evidence_report": row.get("evidence_report"),
                "profiles": row.get("profiles"),
                "baseline_provenance": row.get("baseline_provenance"),
                "engine_parity": row.get("engine_parity"),
                "source_expected_parity": row.get("source_expected_parity"),
                "force_backend": row.get("force_backend"),
                "force_operation": row.get("force_operation"),
                "actual_backend_variant": row.get("actual_backend_variant"),
                "diagnostic_kind": "forced_backend_diagnostic" if forced else "selected_public_api",
                "route": effective_route,
                "operation_backend": route.get("operation_backend"),
                "primary_backend": route.get("primary_backend"),
                "dispatch": route.get("dispatch"),
                "operation_work": route.get("operation_work"),
                "route_status": "exported_planner_facts" if route else "native_contract_only",
                "public_count_fallback_backend": (
                    plan_backend((row.get("compile_outcome") or {}).get("find_plan"))
                    if (row.get("compile_outcome") or {}).get("count_backend") == "NotGenerated"
                    else None),
                "algorithm_track": family, "suggested_algorithm_owner": owner,
                "algorithm_owner": assigned_owner,
                "coordinating_algorithm_owners": sorted(coordinating),
                "ownership_status": (
                    "escalated_mechanism_dispatch"
                    if assigned_owner == CORPUS_OWNERS["supervisor"] else
                    "assigned_parent_mechanism_track" if route or backend else "assigned_route_triage"),
                "parity": row.get("parity"),
            })
        summaries[origin] = seed_summaries.get(origin) or {
            "records": len(rows), "matching_operation_groups": len(groups),
            "engine_record_aliases": sum(len(row["engine_record_aliases"]) - 1
                                         for row in groups.values()),
            "outcomes": dict(outcomes), "availability": dict(availability),
        }
    by_track = defaultdict(Counter)
    if len({row["id"] for row in losses}) != len(losses):
        raise ValueError("duplicate loss contracts; supply only the latest report per source")
    for row in losses:
        if row["algorithm_owner"] == FAMILY_OWNERS["bounded"]:
            row["algorithm_owner"] = SPAN_OWNER
            row["ownership_status"] = "assigned_route_triage"
        by_track[row["algorithm_track"]][row["diagnostic_kind"]] += 1
    non_comparable = []
    baseline_routes = {}
    for loss in losses:
        for identity in [loss["id"], *loss["engine_record_aliases"]]:
            for prefix in ("", "source/", "heldout/", "baseline/"):
                baseline_routes[prefix + identity] = loss
    candidate_losses = []
    candidate_non_comparable = []
    source_expectation_failures = []
    for cell in inventory["cells"]:
        candidates = dict(cell.get("family_candidate_measurements", {}))
        candidates.update({
            origin: value["candidate"]
            for origin, value in cell.get("family_snapshot_measurements", {}).items()
            if value.get("candidate") is not None
        })
        for origin, candidate in candidates.items():
            ours, reference = candidate.get("regexity_ir"), candidate.get("reference_ir")
            is_loss = isinstance(ours, int) and isinstance(reference, int) and ours > reference
            status = candidate.get("status") or ""
            is_exception = (
                candidate.get("invalidated_measurement")
                or "unsupported" in status or "failure" in status or "timeout" in status
                or (isinstance(ours, int) and reference is None))
            if not (is_loss or is_exception):
                continue
            row = {key: cell.get(key) for key in (
                "id", "family", "pattern", "patterns", "operation", "iterations", "flags",
                "dialect", "input_sha256", "input_recipe_ref", "source",
                "native_contract", "variant", "force_backend", "force_operation", "source_options",
            )}
            row["diagnostic_kind"] = candidate.get("diagnostic_kind") or (
                "forced_backend_diagnostic" if cell.get("variant") in ("forced", "nfa", "cps")
                or cell.get("force_backend") or cell.get("force_operation")
                or (cell.get("source_options") or {}).get("requested_backend") in ("Nfa", "Cps", "Dfa")
                else "selected_public_api")
            _, suggested = track(row, None)
            owner = algorithm_owner(row, "candidate_route_not_exported", suggested)
            known = baseline_routes.get(cell["id"])
            if known is not None:
                owner = known["algorithm_owner"]
            if candidate.get("ownership_scope") == "native_pike_family":
                owner = (FORCED_NFA_OWNER if row["diagnostic_kind"] ==
                         "forced_backend_diagnostic" else NFA_OWNER)
            current_outcome = candidate.get("compile_outcome")
            current_route = None
            if row["family"] == "corpus_losses" and current_outcome:
                current_route = current_outcome.get("count_backend")
                row["compile_outcome"] = current_outcome
                owner = algorithm_owner(row, current_route or "candidate_route_not_exported",
                                        suggested)
            if row["family"] == "bounded":
                owner = FAMILY_OWNERS["delivered_onepass"]
            row.update(
                family_candidate_source=origin, family_candidate_regexity_ir=ours,
                family_candidate_reference_ir=reference, final_regexity_ir=None,
                native_iterations=candidate.get("native_iterations", cell.get(
                    "native_iterations", cell.get("iterations"))),
                measurement=candidate, algorithm_owner=owner,
                coordinating_algorithm_owners=sorted({
                    *([known["algorithm_owner"]] if current_route and known
                      and known["algorithm_owner"] != owner else []),
                    *([FAMILY_OWNERS["literal"]] if "literal_recovery_" in origin
                      and owner != FAMILY_OWNERS["literal"] else []),
                }),
                ownership_basis=("source-verified current candidate Count compiler outcome"
                                 if current_route else
                                 "existing exact-contract baseline mechanism triage; "
                                 "not a claim about the candidate planner"
                                 if known else "source-family triage; candidate route unavailable"),
                route_status=("source_verified_current_candidate_compiler"
                              if current_route else
                              "family_candidate_route_requires_frozen_source_export"),
                comparison_stage="isolated_family_candidate_not_combined_final",
            )
            if row["input_recipe_ref"]:
                loss_inputs.setdefault(row["input_recipe_ref"], recipes[row["input_recipe_ref"]])
            if is_exception:
                row["classification"] = (
                    "invalidated_executable_provenance_not_semantic_failure"
                    if candidate.get("invalidated_measurement")
                    else "isolated_candidate_non_comparable_outcome")
                candidate_non_comparable.append(row)
            else:
                candidate_losses.append(row)
        if cell.get("source_expected_parity") is False:
            observed = cell["observed"]
            source_expectation_failures.append({
                "id": cell["id"], "source": cell["source"], "operation": cell["operation"],
                "input_sha256": cell["input_sha256"], "expected": cell["expected"],
                "regexity_answer": observed["ours_answer"],
                "reference_answer": observed["reference_answer"],
                "engine_parity": cell["engine_parity"],
                "classification": "source_expected_answer_disagreement_not_engine_mismatch",
            })
        if (cell["status"] not in ("semantic_failure", "resource_timeout", "collection_failure",
                                  "compile_failure", "tool_failure")
                and "unsupported" not in cell["status"]):
            continue
        row = {key: cell.get(key) for key in (
            "id", "family", "pattern", "patterns", "operation", "iterations", "flags", "dialect",
            "expression_index",
            "input_sha256", "input_recipe_ref", "source", "status", "reason",
            "baseline_regexity_ir", "current_regex_ir", "final_regexity_ir", "parity",
            "compile_outcome", "measurement_evidence", "baseline_setup_evidence",
            "baseline_reason", "baseline_setup_log_sha256",
            "actual_route", "semantic_failure_evidence",
        )}
        row = count_route_proof(row, count_metadata, count_metadata_provenance)
        _, suggested = track(row, None)
        row["algorithm_owner"] = algorithm_owner(
            row, row.get("actual_route") or "selected_route_not_exported", suggested)
        if row["input_recipe_ref"]:
            loss_inputs.setdefault(row["input_recipe_ref"], recipes[row["input_recipe_ref"]])
        non_comparable.append(row)
    candidate_groups = {}
    for row in candidate_losses:
        measurement = row["measurement"]
        profiles = measurement.get("profiles") or {}
        paired_proof = all(
            isinstance(profiles.get(engine), dict)
            and (profiles[engine].get("profile_sha256") or profiles[engine].get("sha256"))
            for engine in ("ours", "reference"))
        identity = {key: row.get(key) for key in (
            "pattern", "patterns", "input_sha256", "operation", "iterations", "native_iterations",
            "flags", "dialect", "native_contract", "variant", "force_backend", "force_operation",
            "source_options", "family_candidate_source", "diagnostic_kind",
        )}
        identity["source_and_profile_proof"] = {
            key: measurement.get(key) for key in (
                "profiles", "provenance", "reported_route", "source_contract")}
        # Missing source or paired profile identities cannot prove two records are aliases.
        if not paired_proof or not measurement.get("provenance"):
            identity["unverified_alias_id"] = row["id"]
        key = sha(json.dumps(identity, sort_keys=True).encode())
        previous = candidate_groups.get(key)
        if previous is None:
            row["engine_record_aliases"] = [row["id"]]
            candidate_groups[key] = row
        else:
            if previous["algorithm_owner"] != row["algorithm_owner"]:
                raise ValueError(f"candidate aliases have conflicting owners: {row['id']}")
            previous["engine_record_aliases"].append(row["id"])
    candidate_losses = list(candidate_groups.values())
    save(args.output, {
        "schema": "regexity-unfavorable-source-contracts-v1",
        "inputs": loss_inputs,
        "comparison_stage": "fresh_baseline_to_current_regex_not_final_acceptance",
        "source_summaries": summaries, "loss_operation_groups": len(losses),
        "superseded_measurements": superseded,
        "non_comparable_outcomes": non_comparable,
        "family_candidate_losses": candidate_losses,
        "family_candidate_non_comparable_outcomes": candidate_non_comparable,
        "source_expectation_failures": source_expectation_failures,
        "recipe_status": dict(Counter(row["recipe_status"] for row in losses)),
        "by_algorithm_track": {key: dict(value) for key, value in sorted(by_track.items())},
        "by_algorithm_owner": dict(Counter(row["algorithm_owner"] for row in losses)),
        "losses": losses,
        "notes": [
            "Every supplied source record is classified; missing counters never become zero.",
            "Pike attribution engine-record aliases share one native operation group.",
            "Forced diagnostic contracts remain visible but are not selected public-API floor claims.",
            "Algorithm owners follow parent-authorized mechanism tracks; unknown routes retain explicit triage status.",
        ],
    })
    if args.owner_output_dir:
        by_owner = defaultdict(list)
        for row in losses:
            by_owner[row["algorithm_owner"]].append(row)
        for row in non_comparable:
            by_owner.setdefault(row["algorithm_owner"], [])
        for row in candidate_losses:
            by_owner.setdefault(row["algorithm_owner"], [])
        for row in candidate_non_comparable:
            by_owner.setdefault(row["algorithm_owner"], [])
        for path in args.owner_output_dir.glob("*.json.gz"):
            owner = path.name.removesuffix(".json.gz")
            if owner not in by_owner and re.fullmatch(r"[0-9a-f-]{36}", owner):
                previous = load(path)
                if (previous.get("schema") != "regexity-owner-loss-contracts-v1"
                        or previous.get("algorithm_owner") != owner):
                    raise ValueError(f"refusing to remove an unrelated owner artifact: {path}")
                path.unlink()
        for owner, rows in sorted(by_owner.items()):
            exceptions = [row for row in non_comparable if row["algorithm_owner"] == owner]
            candidates = [row for row in candidate_losses if row["algorithm_owner"] == owner]
            candidate_exceptions = [
                row for row in candidate_non_comparable if row["algorithm_owner"] == owner]
            references = {row["input_recipe_ref"] for row in [
                *rows, *exceptions, *candidates, *candidate_exceptions]
                          if row["input_recipe_ref"]}
            save(args.owner_output_dir / f"{owner}.json.gz", {
                "schema": "regexity-owner-loss-contracts-v1",
                "algorithm_owner": owner,
                "comparison_stage": "fresh_baseline_to_current_regex_not_final_acceptance",
                "inputs": {key: loss_inputs[key] if key in loss_inputs else recipes[key]
                           for key in sorted(references)},
                "summary": dict(Counter(row["diagnostic_kind"] for row in rows)),
                "cells": rows,
                "non_comparable_outcomes": exceptions,
                "family_candidate_losses": candidates,
                "family_candidate_non_comparable_outcomes": candidate_exceptions,
                "replay_requirement": (
                    "Use the original native adapter and operation contract; recipes alone "
                    "do not authorize replacing native member/set/bytes/checksum surfaces "
                    "with focused scalar matching."),
            })
    print(json.dumps({key: dict(value) for key, value in sorted(by_track.items())}))


if __name__ == "__main__":
    main()
