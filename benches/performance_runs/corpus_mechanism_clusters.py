#!/usr/bin/env python3
"""Derive Count mechanism ownership from native plans; never measure or accept."""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import subprocess

from corpus_source_measure import HERE, ROOT, load, materialize, save, sha


OWNERS = {
    "span": "01a14354-5344-71fe-ae65-31f0863e09e5",
    "classrun": "01a14398-f294-74f0-b003-886ffd026251",
    "delimiter": "01a142f6-84e9-75e2-8297-b7ad28485d39",
    "nfa": "01a143aa-c009-72f9-bbaf-c0aba6310c46",
    "onepass": "01a14354-5344-71fe-ae65-31f0863e09e5",
    "dfa": "01a143b1-8fa8-7118-be37-8198e654fd76",
    "literal": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "unicode": "01a14374-6bff-7442-aa82-841178ff7f77",
    "anchor": "01a143b2-1cbc-7669-a883-42c54239e429",
    "anchor_count": "01a14353-4c42-721e-893b-7ff3729fabb2",
    "cps": "01a1435e-dd01-73c9-82db-b2a0b40af332",
    "structural_count": "01a14353-ca05-71b9-bf92-2ddb8afad452",
    "supervisor": "01a142c0-df7f-7618-b1f7-8e680e087920",
}
IDENTITY = (
    "pattern", "pattern_sha256", "operation", "regime", "iterations", "dialect",
    "input_sha256", "input_bytes", "input_recipe_ref", "measurement_owner",
    "source", "source_line", "expression_index",
)


def digest(value):
    return sha(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())


def production_sources(report):
    return {
        path: value for path, value in report["source_sha256"].items()
        if path.startswith(("crates/regexity/src/", "crates/regexity_macros",
                            "crates/regexity/Cargo.toml"))
    }


def plan_backend(plan):
    match = re.search(r"backend: (CountKernel\(\w+\)|\w+), lowering:", plan or "")
    return match[1] if match else None


def native_outcome(cell):
    outcome = dict(cell.get("compile_outcome", {}))
    if outcome.get("count_plan"):
        backend = plan_backend(outcome["count_plan"])
        if not backend:
            raise ValueError(f"unrecognized native Count plan: {cell['id']}")
        if outcome.get("count_backend", backend) != backend:
            raise ValueError(f"native Count portfolio/plan differ: {cell['id']}")
        outcome["count_backend"] = backend
    operations = outcome.get("operations", "")
    marker = "Find: OperationPortfolio {"
    if marker in operations:
        start = operations.index("OperationPlan {", operations.index(marker))
        depth = 0
        for end in range(operations.index("{", start), len(operations)):
            depth += (operations[end] == "{") - (operations[end] == "}")
            if depth == 0:
                outcome["find_plan"] = operations[start:end + 1]
                break
        else:
            raise ValueError(f"unterminated native Find plan: {cell['id']}")
    return outcome


def metadata(manifest, executable, output):
    control = load(HERE / "corpus_shard0.json.gz")
    sources = production_sources(control)
    for path, expected in sources.items():
        if sha((ROOT / path).read_bytes()) != expected:
            raise ValueError(f"metadata production differs from baseline: {path}")
    members = {
        cell["expression_index"]: cell for cell in manifest["cells"]
        if cell["family"] == "corpus_losses"
    }
    needed = set()
    for path in HERE.glob("corpus_cluster_evidence_shard*.json.gz"):
        for cell in load(path)["cells"]:
            outcome = cell.get("compile_outcome", {})
            if (outcome.get("count_backend") == "NotGenerated" and
                    not outcome.get("find_plan")) or cell["status"] == "resource_timeout":
                needed.add(cell["expression_index"])
    if not needed:
        raise ValueError("export compact native evidence before clarifying fallback routes")
    report = {
        "schema": "regexity-count-compiler-decisions-v1",
        "measurement": "compiler metadata only; no instruction counters",
        "source_sha256": sources,
        "source_fingerprint": digest(sources),
        "executable_sha256": sha(executable.read_bytes()),
        "features": ["unicode-properties"],
        "scope": "Clarify missing public-fallback and timeout routes; other cells use native collector proof",
        "members": {},
    }
    if output.exists():
        previous = load(output)
        if previous["source_fingerprint"] != report["source_fingerprint"]:
            raise ValueError("compiler metadata checkpoint production differs")
        report["previous_exporter_sha256"] = previous["executable_sha256"]
        report["members"] = previous["members"]
        for result in report["members"].values():
            if result.get("find_plan_projection") != "operation_portfolio":
                if "find_plan" in result:
                    result["declared_find_plan"] = result.pop("find_plan")
    requested = {
        index: cell for index, cell in members.items() if index in needed and
        report["members"].get(str(index), {}).get("find_plan_projection") != "operation_portfolio"
    }
    request = ROOT / "target/corpus_cluster_metadata_input.tsv"
    request.parent.mkdir(parents=True, exist_ok=True)
    with request.open("w", encoding="ascii") as stream:
        for index, cell in sorted(requested.items()):
            stream.write(f"{index}\t{cell['pattern'].encode().hex()}\n")
    with request.open("rb") as stream:
        process = subprocess.Popen(
            [str(executable)], stdin=stream, stdout=subprocess.PIPE, text=True,
        )
        try:
            for completed, line in enumerate(process.stdout, 1):
                fields = line.rstrip("\n").split("\t")
                index = int(fields[0])
                if index not in requested:
                    raise ValueError(f"unexpected metadata member: {index}")
                result = {
                    "status": fields[1],
                    "pattern_sha256": members[index]["pattern_sha256"],
                }
                if fields[1] == "compiled":
                    if len(fields) != 7:
                        raise ValueError(f"invalid metadata fields: {index}")
                    result.update(zip(
                        ("count_backend", "count_plan", "primary_backend",
                         "search_strategy", "find_plan"), fields[2:], strict=True,
                    ))
                    result["find_plan_projection"] = "operation_portfolio"
                else:
                    result["error"] = "\t".join(fields[2:])
                if "declared_find_plan" in report["members"].get(str(index), {}):
                    result["declared_find_plan"] = report["members"][str(index)]["declared_find_plan"]
                report["members"][str(index)] = result
                if completed % 100 == 0:
                    save(output, report)
                    print(f"compiler fallback metadata {completed}/{len(requested)}",
                          flush=True)
            process.wait()
        finally:
            if process.poll() is None:
                process.terminate()
            returncode = process.wait()
            process.stdout.close()
            save(output, report)
            request.unlink()
        if returncode:
            raise RuntimeError(f"metadata exporter exited {returncode}")
    if any(report["members"].get(str(index), {}).get("find_plan_projection") !=
           "operation_portfolio" for index in needed):
        raise ValueError("incomplete compiler metadata")


def route(backend, primary):
    if backend in ("Unknown", "CompileFailure"):
        return "supervisor", "No admitted native Count plan; preserve unresolved cell"
    if backend == "NotGenerated":
        owner = {"Nfa": "nfa", "Dfa": "dfa", "Cps": "cps", "OnePass": "onepass",
                 "Literal": "literal", "ShiftAnd": "literal"}.get(primary, "supervisor")
        return owner, "Public Count fallback; admitted Find plan backend=" + str(primary)
    if backend in ("Cps", "Nfa", "Dfa"):
        return backend.lower(), "Native operation-specific Count backend"
    if backend == "Span":
        return "span", "Native Count Span proof; primary=" + str(primary)
    kernel = re.fullmatch(r"CountKernel\(([^)]+)\)", backend)
    if not kernel:
        return "supervisor", "Unmapped admitted Count backend: " + backend
    name = kernel[1]
    if name in {"Anchored", "EndAnchored"}:
        return "anchor_count", "Admitted generated anchor Count descriptor " + name
    if name in {"Reverse", "ReverseAutomaton"}:
        return "anchor", "Admitted anchor/reverse Count kernel " + name
    if name in {"Literal", "ExactLiteral", "LiteralSet", "ShiftAnd",
                "DisjointSuffixLiterals", "CommonPrefixClassSuffix", "CapturedLiteralSet",
                "OptionalPrefixLiterals"}:
        return "literal", "Admitted literal Count kernel " + name
    if name == "PositionalClassSpan":
        return "delimiter", "Admitted structural Count descriptor " + name
    if name in {"Record", "Deterministic", "NumericToken"}:
        return "structural_count", (
            "Admitted Count descriptor " + name +
            "; scalar descriptor scope, distinct from PositionalClassSpan"
        )
    if name == "FoldedLiteralProbe":
        return "unicode", "Admitted folded literal Count kernel"
    if name in {"ClassRun", "CharClassRun"}:
        return "classrun", "Admitted class-run Count kernel " + name
    return "supervisor", "Unowned admitted Count kernel " + name


def shape(pattern):
    """Descriptive syntax only; these flags never select mechanism ownership."""
    return {
        "utf8_bytes": len(pattern.encode()),
        "non_ascii": not pattern.isascii(),
        "alternation_markers": pattern.count("|"),
        "class_markers": pattern.count("["),
        "repeat_markers": sum(pattern.count(mark) for mark in "*+?{"),
        "unicode_property_markers": pattern.count("\\p") + pattern.count("\\P"),
    }


def summarize(rows):
    pairs = [row for row in rows if row["status"] == "measured"]
    total = sum(row["baseline_regexity_ir"] for row in pairs)
    reference = sum(row["current_regex_ir"] for row in pairs)
    return {
        "source_cells": len(rows),
        "patterns": len({row["pattern_sha256"] for row in rows}),
        "statuses": dict(Counter(row["status"] for row in rows)),
        "comparisons": dict(Counter(row["comparison"] for row in pairs)),
        "actual_paired_cells": len(pairs),
        "missing_actual_pairs": len(rows) - len(pairs),
        "baseline_regexity_ir_sum": total,
        "current_regex_ir_sum": reference,
        "weighted_baseline_reference_ratio": total / reference if reference else None,
        "worst_ratio": max((row["ratio"] for row in pairs), default=None),
        "final_regexity_ir": None,
    }


def cluster(args, manifest):
    expected = {
        cell["id"]: cell for cell in manifest["cells"]
        if cell["family"] == "corpus_losses"
    }
    selected = {}
    attempts = defaultdict(dict)
    provenance = {}
    source_reports = {}
    for path in sorted(HERE.glob("corpus_shard*.json.gz")):
        report = load(path)
        if report["manifest_sha256"] != sha(args.manifest.read_bytes()):
            raise ValueError(f"source manifest mismatch: {path}")
        if report["baseline_ref"] != manifest["baseline_ref"]:
            raise ValueError(f"baseline production pin mismatch: {path}")
        provenance[path.name] = {
            "sha256": sha(path.read_bytes()),
            "source_fingerprint": digest(report["source_sha256"]),
            "production_fingerprint": digest(production_sources(report)),
            "tool_fingerprint": digest(report["tools"]),
            "tools": report["tools"], "shard_index": report["shard_index"],
        }
        source_reports[path.name] = {
            key: report.get(key) for key in (
                "baseline_ref", "source_sha256", "source_contract_sha256",
                "tools", "matcher_commit", "measurement", "manifest_sha256",
                "ownership", "partitions",
            )
        }
        source_reports[path.name]["sha256"] = provenance[path.name]["sha256"]
        for cell in report["cells"]:
            key = cell["id"]
            if key not in expected:
                raise ValueError(f"unexpected corpus source cell: {key}")
            for field in IDENTITY:
                if cell[field] != expected[key][field]:
                    raise ValueError(f"source contract mismatch: {key}/{field}")
            if int(cell["pattern_sha256"], 16) % 8 != report["shard_index"]:
                raise ValueError(f"wrong shard ownership: {key}")
            if cell.get("final_regexity_ir") is not None:
                raise ValueError("baseline input contains final candidate counters")
            if cell["status"] == "measured":
                for metric in ("baseline_regexity_ir", "current_regex_ir"):
                    if type(cell[metric]) is not int or cell[metric] <= 0:
                        raise ValueError(f"invalid actual Ir: {key}/{metric}")
                if cell["parity"] != "matched":
                    raise ValueError(f"invalid measured parity: {key}")
                for engine, metric in (("regexity", "baseline_regexity_ir"),
                                       ("reference", "current_regex_ir")):
                    profile = cell["raw_profiles"][engine]
                    if profile["Ir"] != cell[metric] or len(profile["sha256"]) != 64:
                        raise ValueError(f"invalid profile evidence: {key}/{engine}")
            signature = digest({
                name: cell.get(name) for name in (
                    "status", "compile_outcome", "baseline_regexity_ir",
                    "current_regex_ir", "raw_profiles", "error",
                )
            })
            attempts[key].setdefault(signature, {
                "report": path.name, "status": cell["status"],
                "baseline_regexity_ir": cell.get("baseline_regexity_ir"),
                "current_regex_ir": cell.get("current_regex_ir"),
                "compile_outcome_sha256": digest(cell.get("compile_outcome")),
                "error": cell.get("error"),
            })
            previous = selected.get(key)
            if previous and previous[0]["status"] == "measured" and cell["status"] == "measured":
                for metric in ("baseline_regexity_ir", "current_regex_ir"):
                    if previous[0][metric] != cell[metric]:
                        raise ValueError(f"conflicting native pairs: {key}")
            rank = {"unmeasured": 0, "measured": 2}.get(cell["status"], 1)
            previous_rank = ({"unmeasured": 0, "measured": 2}.get(
                previous[0]["status"], 1) if previous else -1)
            if rank > previous_rank:
                selected[key] = (cell, path.name)
    if args.canonical_export:
        for shard in range(8):
            cells = []
            for key, source in expected.items():
                if int(source["pattern_sha256"], 16) % 8 != shard:
                    continue
                cell, report_name = selected.get(key, (source, None))
                compact = dict(cell)
                outcome = native_outcome(cell)
                if "operations" in outcome:
                    outcome["operations_sha256"] = sha(outcome.pop("operations").encode())
                compact["compile_outcome"] = outcome
                compact["evidence_report"] = report_name
                compact.setdefault("measurement_commit", source_reports.get(
                    report_name, {}).get("matcher_commit"))
                compact["attempts"] = list(attempts[key].values())
                cells.append(compact)
            evidence = {
                "schema": "regexity-cell-results-v1", "stage": "baseline",
                "baseline_ref": manifest["baseline_ref"],
                "manifest_sha256": sha(args.manifest.read_bytes()),
                "source_contract_sha256": manifest["source_sha256"],
                "measurement": "Unchanged actual native pairs; normalized metadata only",
                "shard_index": shard, "shard_count": 8,
                "source_reports": {
                    name: value for name, value in source_reports.items()
                    if provenance[name]["shard_index"] == shard
                },
                "inputs": {
                    cell["input_recipe_ref"]: manifest["inputs"][cell["input_recipe_ref"]]
                    for cell in cells
                },
                "cells": cells,
                "statuses": dict(Counter(cell["status"] for cell in cells)),
            }
            save(HERE / f"corpus_cluster_evidence_shard{shard}.json.gz", evidence)
    member_outcomes = {}
    for cell, name in selected.values():
        outcome = native_outcome(cell)
        if outcome.get("count_backend"):
            index = cell["expression_index"]
            if index in member_outcomes:
                previous = member_outcomes[index][0]
                if outcome["count_plan"] != previous["count_plan"]:
                    raise ValueError(f"native member Count plans differ across regimes: {index}")
            else:
                member_outcomes[index] = (outcome, cell["id"], name)
    compiled = load(args.metadata) if args.metadata.exists() else {"members": {}}
    plans = {}
    rows = []
    exceptions = []
    for key, source in expected.items():
        cell, report_name = selected.get(key, (source, None))
        outcome = native_outcome(cell)
        compile_evidence = key if outcome.get("count_backend") else None
        if not outcome.get("count_backend") and source["expression_index"] in member_outcomes:
            outcome, compile_evidence, _ = member_outcomes[source["expression_index"]]
        extra = compiled["members"].get(str(source["expression_index"]), {})
        if extra.get("find_plan_projection") != "operation_portfolio":
            extra = {k: v for k, v in extra.items() if k != "find_plan"}
        if extra:
            if extra["pattern_sha256"] != source["pattern_sha256"]:
                raise ValueError(f"compiler member identity differs: {key}")
            if outcome.get("count_backend") and any(
                    outcome[field] != extra[field] for field in ("count_backend", "count_plan")):
                raise ValueError(f"native/compiler Count decision differs: {key}")
            if (outcome.get("find_plan") and extra.get("find_plan") and
                    outcome["find_plan"] != extra["find_plan"]):
                raise ValueError(f"native/compiler Find decision differs: {key}")
            if (report_name and compiled["source_fingerprint"] !=
                    provenance[report_name]["production_fingerprint"]):
                raise ValueError(f"compiler/native production differs: {key}")
        backend = outcome.get("count_backend", extra.get("count_backend", "Unknown"))
        find_plan = outcome.get("find_plan", extra.get("find_plan"))
        fallback = plan_backend(find_plan)
        owner, reason = route(backend, fallback if backend == "NotGenerated" else
                              extra.get("primary_backend"))
        plan = {
            "count_backend": backend,
            "count_plan": outcome.get("count_plan", extra.get("count_plan")),
            "primary_backend": extra.get("primary_backend"),
            "search_strategy": extra.get("search_strategy"),
            "find_plan": find_plan,
            "owner": OWNERS[owner], "owner_mechanism": owner, "reason": reason,
            "proof": ("native_collector" if compile_evidence == key else
                      "native_collector_same_source_member") if outcome.get("count_backend") else (
                "baseline_compiler_metadata" if extra else "missing"),
        }
        plan_id = digest(plan)
        plans[plan_id] = plan
        measured = cell["status"] == "measured"
        baseline = cell.get("baseline_regexity_ir") if measured else None
        reference = cell.get("current_regex_ir") if measured else None
        comparison = ("win" if baseline < reference else "tie" if baseline == reference
                      else "loss") if measured else None
        if measured and comparison != cell["baseline_reference_comparison"]:
            raise ValueError(f"comparison differs: {key}")
        row = {field: source[field] for field in IDENTITY}
        row.update(
            id=key, plan_id=plan_id, report=report_name, status=cell["status"],
            baseline_regexity_ir=baseline, current_regex_ir=reference,
            final_regexity_ir=None, comparison=comparison,
            ratio=baseline / reference if measured else None,
            executable_sha256=cell.get("executable_sha256"),
            raw_profiles=cell.get("raw_profiles"),
            compile_evidence_cell=compile_evidence,
            attempts=list(attempts[key].values()),
        )
        rows.append(row)
        if not measured or comparison != "win":
            exceptions.append({
                "id": key, "plan_id": plan_id, "owner": OWNERS[owner],
                "reason": reason, "status": cell["status"],
                "comparison": comparison, "missing_actual_ir": not measured,
            })
    groups = defaultdict(list)
    for row in rows:
        plan = plans[row["plan_id"]]
        groups[(plan["owner_mechanism"], plan["count_backend"])].append(row)
    summaries = []
    for (owner, backend), members in sorted(groups.items()):
        patterns = {row["pattern_sha256"]: shape(row["pattern"]) for row in members}
        summaries.append({
            "owner": OWNERS[owner], "owner_mechanism": owner, "count_backend": backend,
            **summarize(members),
            "regimes": {regime: summarize([r for r in members if r["regime"] == regime])
                        for regime in sorted({r["regime"] for r in members})},
            "plan_ids": sorted({r["plan_id"] for r in members}),
            "pattern_shape_totals": {
                field: sum(value[field] for value in patterns.values())
                for field in next(iter(patterns.values()))
            },
            "worst_cells": [r["id"] for r in sorted(
                (r for r in members if r["ratio"] is not None),
                key=lambda r: r["ratio"], reverse=True)[:10]],
        })
    recipes = manifest["inputs"]
    for cell in expected.values():
        data = materialize(recipes[cell["input_recipe_ref"]])
        if len(data) != cell["input_bytes"] or sha(data) != cell["input_sha256"]:
            raise ValueError(f"source recipe differs: {cell['id']}")
    expression = load(HERE / "expression_registry.json")
    report = {
        "schema": "regexity-count-mechanism-clusters-v1",
        "scope": "Derived corpus Count partition, not canonical registry or acceptance",
        "baseline_ref": manifest["baseline_ref"],
        "manifest_sha256": sha(args.manifest.read_bytes()),
        "source_contract_sha256": manifest["source_sha256"],
        "reports": provenance, "owners": OWNERS,
        "compiler_metadata_sha256": sha(args.metadata.read_bytes()) if args.metadata.exists() else None,
        "summary": summarize(rows), "clusters": summaries, "plans": plans,
        "pattern_shapes": {
            cell["pattern_sha256"]: shape(cell["pattern"]) for cell in expected.values()
        },
        "expression_inventory": {
            "path": "benches/performance_runs/expression_registry.json",
            "sha256": sha((HERE / "expression_registry.json").read_bytes()),
            "members": len(expression["expressions"]),
            "unique_expression_patterns": len({
                member["pattern_sha256"] for member in expression["expressions"]
            }),
            "note": "All expression members remain separately owned by canonical inventory",
        },
        "cells": rows, "loss_and_missing_audit": exceptions,
        "acceptance": {
            "whole_corpus_final_candidate_ir": None,
            "strict_all_case_win": False,
            "reason": "No combined production replay; missing actual pairs are not wins",
        },
    }
    save(args.output, report)
    save(args.summary, {k: v for k, v in report.items()
                        if k not in {"cells", "plans", "pattern_shapes", "loss_and_missing_audit"}})
    if args.owner_export:
        active_owners = {plan["owner_mechanism"] for plan in plans.values()}
        for path in HERE.glob("corpus_mechanism_owner_*.json.gz"):
            if path.name.removeprefix("corpus_mechanism_owner_").removesuffix(
                    ".json.gz") not in active_owners:
                path.unlink()
        for owner in sorted(active_owners):
            owned = [row for row in rows if plans[row["plan_id"]]["owner_mechanism"] == owner]
            cells = []
            for row in owned:
                original, report_name = selected.get(row["id"], (expected[row["id"]], None))
                cell = dict(original)
                outcome = native_outcome(original)
                if "operations" in outcome:
                    outcome["operations_sha256"] = sha(outcome.pop("operations").encode())
                cell.update(
                    compile_outcome=outcome, evidence_report=report_name,
                    mechanism=plans[row["plan_id"]],
                    compile_evidence_cell=row["compile_evidence_cell"],
                    attempts=row["attempts"],
                )
                cells.append(cell)
            save(HERE / f"corpus_mechanism_owner_{owner}.json.gz", {
                "schema": "regexity-count-mechanism-owner-v1",
                "owner": OWNERS[owner], "owner_mechanism": owner,
                "baseline_ref": manifest["baseline_ref"],
                "manifest_sha256": report["manifest_sha256"],
                "source_contract_sha256": manifest["source_sha256"],
                "source_reports": source_reports,
                "summary": summarize(owned), "cells": cells,
                "inputs": {
                    row["input_recipe_ref"]: manifest["inputs"][row["input_recipe_ref"]]
                    for row in owned
                },
                "whole_corpus_final_candidate_ir": None,
            })
    print(json.dumps(report["summary"], indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, default=HERE / "corpus_source_manifest.json.gz")
    parser.add_argument("--metadata", type=Path, default=HERE / "corpus_count_metadata.json.gz")
    parser.add_argument("--exporter", type=Path)
    parser.add_argument("--canonical-export", action="store_true",
                        help="write eight compact source-evidence reports for canonical owner")
    parser.add_argument("--owner-export", action="store_true",
                        help="write complete actual-route owner handoff reports with fixtures")
    parser.add_argument("--output", type=Path, default=HERE / "corpus_mechanism_clusters.json.gz")
    parser.add_argument("--summary", type=Path, default=HERE / "corpus_mechanism_summary.json")
    args = parser.parse_args()
    for path in (args.manifest, args.metadata, args.output, args.summary, args.exporter):
        if path is not None and not path.resolve().is_relative_to(ROOT):
            parser.error("all files must remain inside repository")
    manifest = load(args.manifest)
    if args.exporter:
        metadata(manifest, args.exporter.resolve(), args.metadata)
    cluster(args, manifest)


if __name__ == "__main__":
    main()
