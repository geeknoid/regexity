#!/usr/bin/env python3
"""Export every original Count contract by actual admitted mechanism, not losses."""
import argparse
from collections import Counter
import json
from pathlib import Path

from corpus_mechanism_clusters import OWNERS, native_outcome, plan_backend, route
from corpus_source_measure import HERE, PIN, ROOT, load, materialize, save, sha
from canonical_inventory import pinned_source_hash


def compiler_members(path):
    report = load(path)
    for name, expected in report["source_sha256"].items():
        if pinned_source_hash(name) != expected:
            raise ValueError(f"compiler metadata differs from original source: {name}")
    return report


def export(args):
    manifest = load(args.manifest)
    if manifest["baseline_ref"] != PIN:
        raise ValueError("source inventory baseline differs")
    contracts = {cell["id"]: cell for cell in manifest["cells"]
                 if cell["family"] == "corpus_losses"}
    if len(contracts) != 33699:
        raise ValueError("original finite Count scope must contain exactly 33699 rows")
    fallback = compiler_members(args.metadata)
    structural = compiler_members(args.structural_metadata)
    rows, sources, plans, inputs = {}, {}, {}, {}
    for shard in range(8):
        path = HERE / f"corpus_cluster_evidence_shard{shard}.json.gz"
        evidence = load(path)
        if evidence["manifest_sha256"] != sha(args.manifest.read_bytes()):
            raise ValueError(f"source manifest differs: {path.name}")
        sources[path.name] = {
            "sha256": sha(path.read_bytes()), "source_reports": evidence["source_reports"]}
        for measured in evidence["cells"]:
            identity = measured["id"]
            source = contracts[identity]
            for field in ("pattern", "input_sha256", "input_bytes", "operation",
                          "iterations", "expression_index", "input_recipe_ref"):
                if measured[field] != source[field]:
                    raise ValueError(f"native source contract differs: {identity}/{field}")
            if identity in rows:
                raise ValueError(f"duplicate original source cell: {identity}")
            if int(source["pattern_sha256"], 16) % 8 != shard:
                raise ValueError(f"native source shard differs: {identity}")
            outcome = native_outcome(measured)
            decision = fallback["members"].get(str(source["expression_index"]), {})
            emitted = structural["members"].get(str(source["expression_index"]), {})
            for extra in (decision, emitted):
                if extra and extra["pattern_sha256"] != source["pattern_sha256"]:
                    raise ValueError(f"compiler pattern identity differs: {identity}")
                for field in ("count_backend", "count_plan"):
                    if outcome.get(field) and extra.get(field) and outcome[field] != extra[field]:
                        raise ValueError(f"native/compiler decision differs: {identity}/{field}")
            backend = outcome.get("count_backend", decision.get("count_backend"))
            find_plan = outcome.get("find_plan")
            if decision.get("find_plan_projection") == "operation_portfolio":
                if find_plan and find_plan != decision["find_plan"]:
                    raise ValueError(f"actual Find portfolio differs: {identity}")
                find_plan = decision["find_plan"]
            mechanism, reason = route(backend or "Unknown", plan_backend(find_plan))
            count_plan = outcome.get("count_plan", decision.get("count_plan"))
            if backend == "CountKernel(Literal)" and "KeywordPhrase" in (count_plan or ""):
                mechanism = "structural_count"
                reason = "Actual KeywordPhrase lowering; literal portfolio label is not helper ownership"
            if mechanism == "supervisor":
                raise ValueError(f"no actual admitted mechanism owner: {identity}: {backend}")
            plan = {
                "count_backend": backend, "count_plan": count_plan, "find_plan": find_plan,
                "actual_emitted_helpers": emitted.get("count_helpers"),
                "mechanism": mechanism, "owner": OWNERS[mechanism], "reason": reason,
                "compiler_metadata": args.metadata.name if decision else None,
                "emitted_helper_metadata": args.structural_metadata.name if emitted else None,
            }
            plan_id = sha(json.dumps(plan, sort_keys=True).encode())
            plans[plan_id] = plan
            row = dict(source, status=measured["status"], parity=measured["parity"],
                       baseline_regexity_ir=measured.get("baseline_regexity_ir"),
                       current_regex_ir=measured.get("current_regex_ir"),
                       final_regexity_ir=None, plan_ref=plan_id,
                       algorithm_owner=plan["owner"], mechanism=mechanism,
                       baseline_evidence={"artifact": path.name, "cell_id": identity,
                                          "source_report": measured.get("evidence_report")},
                       baseline_profiles=measured.get("raw_profiles"))
            rows[identity] = row
    if rows.keys() != contracts.keys():
        raise ValueError("original source row coverage is incomplete")
    for path in args.baseline_completion:
        completion = load(path)
        if completion["baseline_ref"] != PIN or completion.get("stage", "baseline") != "baseline":
            raise ValueError("timeout completion is not original baseline evidence")
        for name, expected in completion["source_sha256"].items():
            if name.startswith("crates/") and pinned_source_hash(name) != expected:
                raise ValueError(f"timeout completion production differs: {name}")
        sources[path.name] = {"sha256": sha(path.read_bytes()),
                              "source_sha256": completion["source_sha256"],
                              "tools": completion["tools"]}
        for measured in completion["cells"]:
            row = rows[measured["id"]]
            for field in ("pattern", "input_sha256", "input_bytes", "operation", "iterations"):
                if measured[field] != row[field]:
                    raise ValueError(f"timeout completion contract differs: {row['id']}/{field}")
            if measured["status"] != "measured" or measured["parity"] != "matched":
                raise ValueError("timeout completion lacks an actual native pair")
            if row["status"] == "measured":
                raise ValueError("timeout completion would replace an existing measured pair")
            row["prior_baseline_attempt"] = row["baseline_evidence"]
            row.update(status="measured", parity="matched",
                       baseline_regexity_ir=measured["baseline_regexity_ir"],
                       current_regex_ir=measured["current_regex_ir"],
                       baseline_profiles=measured["raw_profiles"],
                       baseline_evidence={"artifact": path.name, "cell_id": row["id"]})
    for row in rows.values():
        reference = row["input_recipe_ref"]
        if reference not in inputs:
            recipe = manifest["inputs"][reference]
            data = materialize(recipe)
            if sha(data) != row["input_sha256"] or len(data) != row["input_bytes"]:
                raise ValueError(f"exact native recipe differs: {row['id']}")
            inputs[reference] = recipe
        if row["status"] == "measured":
            for engine, metric in (("regexity", "baseline_regexity_ir"),
                                   ("reference", "current_regex_ir")):
                profile = row["baseline_profiles"][engine]
                if (type(row[metric]) is not int or row[metric] <= 0
                        or row[metric] != profile["Ir"] or len(profile["sha256"]) != 64):
                    raise ValueError(f"native named-region evidence differs: {row['id']}/{engine}")
    broad = {"anchor_count", "structural_count", "span", "onepass", "cps", "literal"}
    summary = {
        "source_rows": len(rows), "patterns": len({r["pattern_sha256"] for r in rows.values()}),
        "statuses": dict(Counter(r["status"] for r in rows.values())),
        "mechanisms": dict(Counter(r["mechanism"] for r in rows.values())),
        "owners": dict(Counter(r["algorithm_owner"] for r in rows.values())),
        "broad_scope_rows": sum(r["mechanism"] in broad for r in rows.values()),
        "remaining_mechanism_rows": sum(r["mechanism"] not in broad for r in rows.values()),
        "combined_final_counter_records": 0,
    }
    common = {
        "schema": "regexity-corpus-mechanism-inventory-v1", "baseline_ref": PIN,
        "source_sha256": manifest["source_sha256"],
        "manifest_sha256": sha(args.manifest.read_bytes()), "sources": sources,
        "compiler_metadata_sha256": sha(args.metadata.read_bytes()),
        "emitted_helper_metadata_sha256": sha(args.structural_metadata.read_bytes()),
        "measurement": "Retained actual original source pairs; ownership export does not measure.",
        "final_recipe": {
            "adapter": "benches/performance_runs/corpus_batch_measure.py",
            "stage": "final", "production_ref": None, "expected_source_fingerprint": None,
            "approved_combined_source_ref": None,
            "policy": "Requires operator-approved frozen combined source; no approval is inferred.",
        },
    }
    save(args.output, {**common, "summary": summary, "plans": plans,
                       "inputs": inputs, "cells": list(rows.values())})
    args.owner_directory.mkdir(parents=True, exist_ok=True)
    for mechanism in sorted({row["mechanism"] for row in rows.values()}):
        owned = [row for row in rows.values() if row["mechanism"] == mechanism]
        save(args.owner_directory / f"{mechanism}.json.gz", {
            **common, "owner": OWNERS[mechanism], "mechanism": mechanism,
            "plans": {row["plan_ref"]: plans[row["plan_ref"]] for row in owned},
            "inputs": {row["input_recipe_ref"]: inputs[row["input_recipe_ref"]] for row in owned},
            "cells": owned,
        })
    save(args.output.with_name("corpus_scope_summary.json"), summary)
    print(json.dumps(summary, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, default=HERE / "corpus_source_manifest.json.gz")
    parser.add_argument("--metadata", type=Path, default=HERE / "corpus_count_metadata.json.gz")
    parser.add_argument("--structural-metadata", type=Path,
                        default=HERE / "corpus_structural_count_metadata.json.gz")
    parser.add_argument("--baseline-completion", type=Path, action="append", default=[])
    parser.add_argument("--output", type=Path, default=HERE / "corpus_scope_inventory.json.gz")
    parser.add_argument("--owner-directory", type=Path, default=HERE / "corpus_scope_owners")
    args = parser.parse_args()
    for path in (args.manifest, args.metadata, args.structural_metadata, args.output,
                 args.owner_directory, *args.baseline_completion):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all inventory artifacts must remain inside the checkout")
    export(args)


if __name__ == "__main__":
    main()
