#!/usr/bin/env python3
"""Merge disjoint native Count partitions without dropping pending/failing cells."""

import argparse
from collections import Counter
from pathlib import Path

from corpus_source_measure import HERE, ROOT, load, materialize, save, sha


TERMINAL = {
    "measured", "compile_failure", "semantic_failure", "tool_failure",
    "resource_timeout", "collection_failure",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path,
                        default=HERE / "corpus_source_manifest.json.gz")
    parser.add_argument("--shard-index", type=int, required=True)
    parser.add_argument("--shard-count", type=int, default=8)
    parser.add_argument("--input", type=Path, action="append", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--allow-partial", action="store_true")
    args = parser.parse_args()
    for path in (args.manifest, args.output, *args.input):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all files must remain inside repository")
    if not 0 <= args.shard_index < args.shard_count:
        parser.error("invalid source shard")
    manifest = load(args.manifest)
    expected = {
        cell["id"]: cell for cell in manifest["cells"]
        if cell["family"] == "corpus_losses"
        and int(sha(cell["pattern"].encode()), 16) % args.shard_count == args.shard_index
    }
    reports = [load(path) for path in args.input]
    first = reports[0]
    for report in reports:
        for key in ("manifest_sha256", "source_sha256", "tools", "baseline_ref"):
            if report[key] != first[key]:
                raise ValueError(f"partition measurement identity differs: {key}")
        if (report["shard_index"], report["shard_count"]) != (
                args.shard_index, args.shard_count):
            raise ValueError("partition source ownership differs")
    if first["manifest_sha256"] != sha(args.manifest.read_bytes()):
        raise ValueError("canonical source manifest changed")
    cells = {}
    for report in reports:
        for cell in report["cells"]:
            key = cell["id"]
            if key in cells or key not in expected:
                raise ValueError(f"duplicate or unexpected source cell: {key}")
            source = expected[key]
            for field in (
                "pattern", "operation", "regime", "iterations", "dialect",
                "input_sha256", "input_bytes", "input_recipe_ref", "measurement_owner"):
                if cell[field] != source[field]:
                    raise ValueError(f"source contract differs at {key}/{field}")
            if cell["status"] not in TERMINAL:
                if not args.allow_partial or cell["status"] != "unmeasured":
                    raise ValueError(f"nonterminal source cell: {key}/{cell['status']}")
            if cell["status"] == "measured":
                if cell["parity"] != "matched":
                    raise ValueError(f"measured source cell has no parity: {key}")
                for metric in ("baseline_regexity_ir", "current_regex_ir"):
                    if not isinstance(cell[metric], int) or cell[metric] <= 0:
                        raise ValueError(f"measured source cell has invalid {metric}: {key}")
                cell.setdefault("measurement_commit", report["matcher_commit"])
            cells[key] = cell
    if set(cells) != set(expected):
        raise ValueError(f"missing {len(set(expected) - set(cells))} source cells")
    recipes = {
        cell["input_recipe_ref"]: manifest["inputs"][cell["input_recipe_ref"]]
        for cell in cells.values()
    }
    for cell in cells.values():
        data = materialize(recipes[cell["input_recipe_ref"]])
        if len(data) != cell["input_bytes"] or sha(data) != cell["input_sha256"]:
            raise ValueError(f"source input integrity differs: {cell['id']}")
    merged = {
        key: first[key] for key in (
            "schema", "stage", "baseline_ref", "source_sha256", "tools",
            "manifest_sha256", "shard_index", "shard_count", "ownership", "measurement",
        )
    }
    merged.update(
        source_contract_sha256=manifest["source_sha256"],
        inputs=recipes, cells=[cells[key] for key in expected],
        partitions=[{
            "path": str(path.relative_to(ROOT) if path.is_absolute() else path),
            "sha256": sha(path.read_bytes()),
            "matcher_commit": report["matcher_commit"],
            "partition_index": report.get("partition_index", 0),
            "partition_count": report.get("partition_count", 1),
        } for path, report in zip(args.input, reports, strict=True)],
        summary={
            "source_cells": len(cells),
            "patterns": len({cell["pattern"] for cell in cells.values()}),
            "statuses": dict(Counter(cell["status"] for cell in cells.values())),
            "comparisons": dict(Counter(
                cell["baseline_reference_comparison"] for cell in cells.values()
                if cell["status"] == "measured"
            )),
            "terminal": all(cell["status"] in TERMINAL for cell in cells.values()),
        },
    )
    save(args.output, merged)
    print(merged["summary"])


if __name__ == "__main__":
    main()
