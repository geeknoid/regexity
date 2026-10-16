#!/usr/bin/env python3
"""All-expression Count contracts and instruction-only JSON comparisons.

Uses the existing warmed, paired Gungraun collector, not the timing sweep.
Historical counters are reportable only through explicitly selected columns.
"""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import shutil
import subprocess
import sys

from corpus_batch_measure import fingerprints, production_fingerprint
from corpus_source_measure import ROOT, corpus_recipe, load, materialize, save, sha


REGIMES = (
    "empty", "pattern-text", "ascii-prose", "unicode-prose", "a-run-256",
    "a-run-4096", "a-run-65536", "zero-run", "space-run", "newline-run",
    "alternating", "literal-sparse", "literal-dense",
)
COLUMNS = {
    "candidate": ("family_candidate_regexity_ir", "family_candidate_reference_ir"),
    "snapshot": ("final_regexity_ir", "current_regex_ir"),
    "historical": ("baseline_regexity_ir", "baseline_reference_ir"),
}
CONTRACT = (
    "expression_index", "pattern_sha256", "operation", "dialect", "regime",
    "input_sha256", "input_bytes", "iterations", "force_backend", "force_operation",
)


def inside(path):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError(f"path escapes checkout: {path}")
    return path


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def identity(path):
    return {"path": str(inside(path).relative_to(ROOT)), "sha256": sha(path.read_bytes())}


def inventory(output):
    corpus = load(ROOT / "expressions.json")
    inputs, cells = {}, []
    for index, expression in enumerate(corpus):
        pattern = expression["expression"]
        for regime in REGIMES:
            recipe = corpus_recipe(pattern, regime)
            recipe_hash = sha(json.dumps(recipe, sort_keys=True).encode())
            data = materialize(recipe)
            inputs.setdefault(recipe_hash, recipe)
            cells.append({
                "id": f"all-expressions/{index}/{regime}/count",
                # The existing collector selects this family; no loss-only filtering.
                "family": "corpus_losses", "coverage": "all_expressions",
                "grain": "operation_cell", "expression_index": index,
                "expression_engine": expression["engine"], "pattern": pattern,
                "pattern_sha256": sha(pattern.encode()), "operation": "count",
                "dialect": "Rust", "regime": regime, "iterations": 1,
                "input_sha256": sha(data), "input_bytes": len(data),
                "input_recipe_ref": recipe_hash, "input_recipe_sha256": recipe_hash,
                "baseline_regexity_ir": None, "current_regex_ir": None,
                "final_regexity_ir": None, "status": "unmeasured", "parity": "not_run",
            })
    report = {
        "schema": "regexity-all-expression-contracts-v1", "stage": "baseline",
        "corpus": identity(ROOT / "expressions.json"),
        "generator": identity(Path(__file__)),
        "expression_count": len(corpus), "regimes": REGIMES,
        "declared_cells": len(cells), "cells": cells, "inputs": inputs,
        "measurement": "warmed paired Gungraun named-region Ir; no subtraction",
        "scope": "Count only, Rust dialect, every expression including rejected cases",
        "notes": [
            "This is an unmeasured contract inventory, not instruction evidence.",
            "Compilation rejection, reference rejection, parity failure and watchdog "
            "outcomes remain in collector output; none count as competitive wins.",
        ],
    }
    save(inside(output), report)
    return {"expressions": len(corpus), "declared_cells": len(cells)}


def indexed(report):
    rows = {}
    for row in report["cells"]:
        if row["id"] in rows:
            raise ValueError(f"duplicate cell ID: {row['id']}")
        rows[row["id"]] = row
    return rows


def counters(row, columns):
    if columns != "historical" and (
            row.get("status") != "measured"
            or not row.get("parity", "").startswith("matched")):
        return None
    values = tuple(row.get(key) for key in COLUMNS[columns])
    return values if all(type(value) is int and value > 0 for value in values) else None


def outcome(ours, reference):
    return "wins" if ours < reference else "losses" if ours > reference else "ties"


def summarize(path, columns):
    report = load(inside(path))
    rows = indexed(report)
    totals = Counter(total_cases=len(rows), pairs=0, wins=0, ties=0, losses=0)
    families, worst = defaultdict(Counter), {}
    expressions = set()
    for row in rows.values():
        family = row.get("expression_engine", row.get("family", "unknown"))
        families[family]["total_cases"] += 1
        if row.get("expression_index") is not None:
            expressions.add(row["expression_index"])
        pair = counters(row, columns)
        if pair is None:
            continue
        ours, reference = pair
        result = outcome(ours, reference)
        totals.update(pairs=1, **{result: 1})
        families[family].update(pairs=1, **{result: 1})
        candidate = {
            "id": row["id"], "expression_index": row.get("expression_index"),
            "regexity_ir": ours, "regex_ir": reference, "ratio": ours / reference,
        }
        if family not in worst or candidate["ratio"] > worst[family]["ratio"]:
            worst[family] = candidate
    totals["without_pairs"] = len(rows) - totals["pairs"]
    return {
        "schema": "regexity-instruction-summary-v1", "metric": "Gungraun Ir",
        "artifact": identity(path), "columns": COLUMNS[columns],
        "source_ref": report.get("production_ref", report.get("matcher_commit")),
        "historical_only": columns == "historical",
        "expression_memberships": len(expressions), "totals": dict(totals),
        "statuses": dict(Counter(row["status"] for row in rows.values())),
        "families": {family: {"totals": dict(counts), "worst_ratio": worst.get(family)}
                     for family, counts in sorted(families.items())},
        "qualification": (
            "Summarizes recorded counters only; does not revalidate archived raw profiles, "
            "repair provenance, certify source equality or imply complete corpus coverage."
        ),
    }


def compare(before, after, columns):
    old_report, new_report = load(inside(before)), load(inside(after))
    old, new = indexed(old_report), indexed(new_report)
    if old.keys() != new.keys():
        raise ValueError("before/after cell sets differ; compare complete matching shards")
    for key in ("tools", "tool_sha256", "driver_sha256", "collection_options", "environment"):
        if old_report.get(key) != new_report.get(key):
            raise ValueError(f"before/after measurement configuration differs: {key}")
    changes = []
    counts = Counter(total_cases=len(old), pairs=0, wins=0, ties=0, losses=0,
                     without_paired_before_after=0)
    families = defaultdict(lambda: {"totals": Counter(), "worst_regression": None})
    for key, row in old.items():
        if any(row.get(field) != new[key].get(field) for field in CONTRACT):
            raise ValueError(f"before/after native contract differs: {key}")
        old_pair, new_pair = counters(row, columns), counters(new[key], columns)
        family = row.get("expression_engine", row.get("family", "unknown"))
        group = families[family]
        group["totals"]["total_cases"] += 1
        change = {"id": key, "before_status": row["status"], "after_status": new[key]["status"]}
        if old_pair is None or new_pair is None:
            counts["without_paired_before_after"] += 1
            group["totals"]["without_paired_before_after"] += 1
        else:
            before_ir, before_regex = old_pair
            after_ir, after_regex = new_pair
            result = outcome(after_ir, before_ir)
            counts.update(pairs=1, **{result: 1})
            group["totals"].update(pairs=1, **{result: 1})
            change.update(
                before_regexity_ir=before_ir, after_regexity_ir=after_ir,
                before_regex_ir=before_regex, after_regex_ir=after_regex,
                delta_ir=after_ir - before_ir, ratio=after_ir / before_ir,
                reference_delta_ir=after_regex - before_regex,
                result=result,
            )
            worst = group["worst_regression"]
            if result == "losses" and (worst is None or change["ratio"] > worst["ratio"]):
                group["worst_regression"] = change
        changes.append(change)
    return {
        "schema": "regexity-instruction-comparison-v1", "metric": "Gungraun Ir",
        "before": identity(before), "after": identity(after), "totals": dict(counts),
        "interpretation": "wins mean fewer Regexity instructions after; reference drift is explicit",
        "cells": changes, "families": dict(families),
    }


def collect(args):
    missing = [name for name in ("valgrind", "gungraun-runner") if shutil.which(name) is None]
    if missing:
        raise RuntimeError("missing required tools: " + ", ".join(missing))
    manifest = load(inside(args.manifest))
    corpus = load(ROOT / "expressions.json")
    if (manifest.get("schema") != "regexity-all-expression-contracts-v1"
            or manifest.get("corpus") != identity(ROOT / "expressions.json")
            or len(manifest["cells"]) != len(corpus) * len(REGIMES)):
        raise ValueError("manifest is not the complete current all-expression contract set")
    indexed(manifest)
    pin = command("git", "rev-parse", "HEAD")
    invocation = [
        sys.executable, str(Path(__file__).with_name("corpus_batch_measure.py")),
        "--manifest", str(inside(args.manifest)), "--output", str(inside(args.output)),
        "--work", str(inside(args.work)), "--target-dir", str(inside(args.target_dir)),
        "--stage", "candidate", "--production-ref", pin,
        "--expected-source-fingerprint", production_fingerprint(fingerprints()),
        "--shard-index", str(args.shard_index), "--shard-count", str(args.shard_count),
    ]
    for index in args.expression_index:
        if not 0 <= index < len(corpus):
            raise ValueError(f"expression index outside corpus: {index}")
        invocation.extend(("--expression-index", str(index)))
    subprocess.run(invocation, cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="action", required=True)
    make = subs.add_parser("inventory")
    make.add_argument("--output", type=Path, required=True)
    run = subs.add_parser("collect")
    run.add_argument("--manifest", type=Path, required=True)
    run.add_argument("--output", type=Path, required=True)
    run.add_argument("--work", type=Path, required=True)
    run.add_argument("--target-dir", type=Path, required=True)
    run.add_argument("--shard-index", type=int, default=0)
    run.add_argument("--shard-count", type=int, default=1)
    run.add_argument("--expression-index", type=int, action="append", default=[],
                     help="diagnostic subset only; omit for the full declared scope")
    summary = subs.add_parser("summarize")
    summary.add_argument("artifact", type=Path)
    diff = subs.add_parser("compare")
    diff.add_argument("before", type=Path)
    diff.add_argument("after", type=Path)
    for sub in (summary, diff):
        sub.add_argument("--columns", choices=COLUMNS, default="candidate")
        sub.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.action == "inventory":
        result = inventory(args.output)
    elif args.action == "collect":
        collect(args)
        return
    elif args.action == "summarize":
        result = summarize(args.artifact, args.columns)
        save(inside(args.output), result)
    else:
        result = compare(args.before, args.after, args.columns)
        save(inside(args.output), result)
    print(json.dumps(result.get("totals", result), sort_keys=True))


if __name__ == "__main__":
    main()
