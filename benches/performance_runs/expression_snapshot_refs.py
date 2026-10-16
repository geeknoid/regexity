#!/usr/bin/env python3
"""Losslessly package existing expression snapshots; never import measurements.

The reference schema points to an indexed expression in a SHA-256-pinned snapshot.
Use load() for the original expanded expression view, including legacy payloads.
"""

import argparse
import gzip
import json
from pathlib import Path

from family_replay import ROOT, load as load_json, save, sha


REFERENCE_SCHEMA = "regexity-expression-current-snapshot-ref-v1"
SNAPSHOT_SCHEMA = "regexity-expression-current-snapshot-v1"
HERE = Path(__file__).resolve().parent


def make_reference(current, index, path, digest):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("snapshot reference must remain inside the repository")
    if current.get("schema") != SNAPSHOT_SCHEMA:
        raise ValueError("unsupported expanded expression snapshot schema")
    return {
        **{key: value for key, value in current.items()
           if key not in ("schema", "operations", "index")},
        "schema": REFERENCE_SCHEMA,
        "snapshot_evidence": path.relative_to(ROOT).as_posix(),
        "snapshot_sha256": digest,
        "expression_index": index,
    }


def resolve_reference(reference, expression, index, cache):
    path = (ROOT / reference["snapshot_evidence"]).resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("snapshot reference must remain inside the repository")
    key = (path, reference["snapshot_sha256"])
    if key not in cache:
        raw = path.read_bytes()
        if sha(raw) != key[1]:
            raise ValueError(f"snapshot reference hash differs: {path}")
        snapshot = json.loads(gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw)
        if snapshot.get("schema") != "regexity-current-snapshot-v1":
            raise ValueError("unsupported complete snapshot schema")
        cache[key] = snapshot
    snapshot = cache[key]
    if reference["expression_index"] != index:
        raise ValueError(f"snapshot reference expression index differs: {index}")
    row = snapshot["expressions"][index]
    if (row["index"] != index
            or row["pattern_sha256"] != sha(expression["expression"].encode())
            or row["source_ref"] != snapshot["production_ref"]):
        raise ValueError(f"snapshot reference expression identity differs: {index}")
    if make_reference(row, index, path, key[1]) != reference:
        raise ValueError(f"snapshot reference metadata differs: {index}")
    return {key: value for key, value in row.items() if key != "index"}


def load(path):
    """Read ordinary JSON/gzip or expressions with expanded snapshot compatibility."""
    data = load_json(path)
    if isinstance(data, list):
        cache = {}
        for index, expression in enumerate(data):
            if not isinstance(expression, dict):
                continue
            benchmark = expression.get("benchmark")
            if not isinstance(benchmark, dict):
                continue
            current = benchmark.get("current_snapshot")
            if isinstance(current, dict) and current.get("schema") == REFERENCE_SCHEMA:
                benchmark["current_snapshot"] = resolve_reference(
                    current, expression, index, cache)
    return data


def package(expressions_path, snapshot_path):
    """Replace only exactly redundant current payloads in an existing corpus."""
    expressions = load(expressions_path)
    snapshot = load_json(snapshot_path)
    if snapshot.get("schema") != "regexity-current-snapshot-v1":
        raise ValueError("unsupported complete snapshot schema")
    rows = snapshot["expressions"]
    if len(rows) != len(expressions):
        raise ValueError("snapshot expression membership count differs")
    digest = sha(snapshot_path.read_bytes())
    cache = {}
    for index, (expression, row) in enumerate(zip(expressions, rows)):
        current = expression["benchmark"]["current_snapshot"]
        reference = make_reference(row, index, snapshot_path, digest)
        if resolve_reference(reference, expression, index, cache) != current:
            raise ValueError(f"current expression snapshot is not redundant: {index}")
        expression["benchmark"]["current_snapshot"] = reference
    save(expressions_path, expressions)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--expressions", type=Path, default=ROOT / "expressions.json")
    parser.add_argument("--snapshot", type=Path, default=HERE / "current_snapshot.json.gz")
    args = parser.parse_args()
    if any(not path.resolve().is_relative_to(ROOT)
           for path in (args.expressions, args.snapshot)):
        parser.error("all paths must remain inside the repository")
    if args.expressions.resolve() == args.snapshot.resolve():
        parser.error("expressions must not overwrite the complete snapshot")
    package(args.expressions, args.snapshot)


if __name__ == "__main__":
    main()
