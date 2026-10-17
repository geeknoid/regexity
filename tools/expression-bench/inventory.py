#!/usr/bin/env python3
"""Classify a complete Rust-vs-regex sweep without treating timeouts as wins."""

import argparse
import collections
import csv
import hashlib
import json
from pathlib import Path
import re
import sys
from urllib.parse import urlparse

import parsed_ast_families
import parsed_families

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
REGIMES = (
    "empty", "pattern-text", "ascii-prose", "unicode-prose", "a-run-256",
    "a-run-4096", "a-run-65536", "zero-run", "space-run", "newline-run",
    "alternating", "literal-sparse", "literal-dense",
)
TOKEN = re.compile(r"\\(?:[pP]\{[^}]*\}|[0-9]+|.)|\[(?:\\.|[^\]\\])*\]|\{\d+(?:,\d*)?\}|[A-Za-z0-9_]+|.", re.DOTALL)
FIELDS = (
    "index", "source", "shape", "shape_schema", "shape_component",
    "shape_parse_status", "shape_parse_error", "partition", "status", "strategy",
    "count_backend", "count_complexity", "count_availability",
    "count_available_backends", "anchored",
    "captures", "unicode", "literal", "pattern_bytes", "regimes",
    "wins", "losses", "worst_ratio", "worst_regime", "worst_count",
    "pattern_sha256", "comparison_eligibility", "comparison_reason",
    "regexity_correctness_required",
)


def records(path):
    with path.open(encoding="utf-8") as stream:
        for line_number, line in enumerate(stream, 1):
            if line.strip():
                try:
                    yield json.loads(line)
                except json.JSONDecodeError as error:
                    raise ValueError(f"{path}:{line_number}: {error}") from error


def source_family(url):
    parts = urlparse(url).path.strip("/").split("/")
    return "/".join(parts[:2]) if len(parts) >= 2 else url


def shape_key(pattern):
    parts = []
    for match in TOKEN.finditer(pattern):
        token = match.group()
        if token.startswith("\\"):
            part = "property" if token.startswith(("\\p{", "\\P{")) else (
                "backref" if token[1:].isdigit() else "escape:" + token[1:2]
            )
        elif token.startswith("["):
            part = "class"
        elif token.startswith("{") and re.fullmatch(r"\{\d+(?:,\d*)?\}", token):
            part = "repeat"
        elif token[0].isalnum() or token[0] == "_":
            part = "literal"
        else:
            part = token
        if part != "literal" or not parts or parts[-1] != "literal":
            parts.append(part)
    return hashlib.sha256(" ".join(parts).encode()).hexdigest()[:16]


def chosen_count(portfolio):
    marker = "Count: OperationPortfolio {"
    start = portfolio.find(marker)
    if start < 0:
        return "", "", "", ""
    chunk = portfolio[start:]
    plan = chunk.split("backends: BackendPortfolio", 1)[0]
    backend = re.search(r"\bbackend: ([A-Za-z]+(?:\([^)]*\))?)", plan)
    attempts = chunk.split("attempts: [", 1)
    if len(attempts) < 2:
        return backend.group(1) if backend else "", "", "", ""
    chosen = backend.group(1) if backend else ""
    attempted = attempts[1].split("], count:", 1)[0]
    available = sorted({
        match.group(1) for match in re.finditer(
            r"BackendAttempt \{ backend: ([A-Za-z]+(?:\([^)]*\))?), outcome: Ok\(",
            attempted,
        )
    })
    attempt = re.search(
        rf"BackendAttempt \{{ backend: {re.escape(chosen)}, "
        r"outcome: (Ok|Err)\(([^)]*)\).*?complexity: ([A-Za-z]+)",
        attempted,
        re.DOTALL,
    )
    if attempt:
        return chosen, attempt.group(3), attempt.group(1), ",".join(available)
    return chosen, "", "", ",".join(available)


def holdout_sources(rows):
    sources = sorted({source_family(row["url"]) for row in rows})
    return {
        source for source in sources
        if int(hashlib.sha256(source.encode()).hexdigest()[:8], 16) % 5 == 0
    }


def classify(compile_rows, runtime_rows, corpus, families=None, comparisons=None):
    if len(compile_rows) != len(corpus):
        raise ValueError("incomplete compile sweep")
    if comparisons is not None and len(comparisons) != len(corpus):
        raise ValueError("incomplete comparison census")
    by_index = {}
    for row in compile_rows:
        index = row["index"]
        if index in by_index or not 0 <= index < len(corpus):
            raise ValueError(f"duplicate or invalid compile index {index}")
        if row["expression"] != corpus[index]["expression"]:
            raise ValueError(f"corpus changed at index {index}")
        if families is not None and row["url"] != corpus[index]["url"]:
            raise ValueError(f"corpus source changed at index {index}")
        by_index[index] = row
    if len(by_index) != len(corpus):
        raise ValueError("compile sweep has missing indexes")

    pairs = collections.defaultdict(dict)
    finished = set()
    timeouts = set()
    failures = set()
    for record in runtime_rows:
        kind = record["kind"]
        if kind == "shard_driver_failure":
            raise ValueError(f"shard failed at {record['start']}")
        index = record.get("index")
        if index is None or not 0 <= index < len(corpus):
            raise ValueError(f"invalid runtime index {index}")
        if kind == "runtime":
            key = (index, record["regime"])
            arm = record["implementation"]
            if arm in pairs[key]:
                raise ValueError(f"duplicate measurement {key}/{arm}")
            pairs[key][arm] = record
        elif kind == "case_end":
            if index in finished:
                raise ValueError(f"duplicate case_end {index}")
            finished.add(index)
        elif kind == "timeout":
            timeouts.add(index)
        elif kind == "case_failure":
            failures.add(index)
    held_sources = holdout_sources(compile_rows)
    held_shapes = {
        shape_key(row["expression"]) for row in compile_rows
        if source_family(row["url"]) in held_sources
    } if families is None else set()
    output = []
    summary = collections.Counter()
    ratios = collections.defaultdict(list)
    for index in range(len(corpus)):
        row = by_index[index]
        source = source_family(row["url"])
        if families is None:
            shape = shape_key(row["expression"])
            classification = {
                "shape": shape, "shape_schema": "lexical-v1",
                "shape_component": "", "shape_parse_status": "not_parsed",
                "shape_parse_error": "",
                "partition": (
                    "holdout" if source in held_sources else
                    "quarantine" if shape in held_shapes else "train"
                ),
            }
        else:
            classification = families[index]
            if row.get("reference_accepts") and classification["shape_parse_status"] != "parsed":
                raise ValueError(f"reference-accepted case {index} has no parsed family")
        partition = classification["partition"]
        comparison = comparisons[index] if comparisons is not None else None
        digest = hashlib.sha256(row["expression"].encode()).hexdigest()
        if comparison is not None and (
                comparison["index"] != index or comparison["pattern_sha256"] != digest):
            raise ValueError(f"comparison census source differs at index {index}")
        status = "measured"
        if row.get("native_status") in {"build_timeout", "build_failed"}:
            status = row["native_status"]
        elif comparison is not None and comparison["status"] == "unsupported_syntax_comparison":
            if row.get("reference_accepts"):
                raise ValueError(f"reference acceptance contradicts census at index {index}")
            status = comparison["status"]
        elif comparison is not None and comparison["status"] == "reference_resource_failure":
            if row.get("reference_accepts"):
                raise ValueError(f"reference resource result contradicts census at index {index}")
            status = comparison["status"]
        elif comparison is not None and row.get("rust_regexity_status") == "rejected":
            status = "regexity_compile_failure"
        elif row.get("rust_regexity_status") != "accepted" or not row.get("reference_accepts"):
            status = "rejected"
        elif index in timeouts:
            status = "timeout"
        elif index in failures:
            status = "runtime_failure"
        elif index not in finished:
            raise ValueError(f"accepted case {index} has no terminal record")
        wins = losses = 0
        worst_ratio = 0.0
        worst_regime = ""
        worst_count = 0
        measured = 0
        if status == "measured":
            for regime in REGIMES:
                arms = pairs.get((index, regime), {})
                if set(arms) != {"regexity-rust", "rust-regex"}:
                    raise ValueError(f"missing comparison at {index}/{regime}: {set(arms)}")
                ours, reference = arms["regexity-rust"], arms["rust-regex"]
                if ours["count"] != reference["count"]:
                    status = "mismatch"
                    break
                ours_ns = ours["nanoseconds_per_iteration"]
                reference_ns = reference["nanoseconds_per_iteration"]
                if ours_ns < 0 or reference_ns <= 0:
                    raise ValueError(f"invalid timing at {index}/{regime}")
                ratio = ours_ns / reference_ns
                wins += ratio < 1
                losses += ratio > 1
                measured += 1
                ratios[partition].append(ratio)
                if ratio > worst_ratio:
                    worst_ratio, worst_regime, worst_count = ratio, regime, ours["count"]
        backend, complexity, available, available_backends = chosen_count(
            row.get("rust_operation_portfolios") or ""
        )
        pattern = row["expression"]
        output.append({
            "index": index, "source": source, **classification, "status": status,
            "strategy": row.get("rust_strategy") or "",
            "count_backend": backend, "count_complexity": complexity,
            "count_availability": available,
            "count_available_backends": available_backends,
            "anchored": pattern.startswith(("^", r"\A")) or pattern.endswith(("$", r"\z", r"\Z")),
            "captures": len(re.findall(r"(?<!\\)\((?!\?)", pattern)),
            "unicode": any(ord(ch) > 127 for ch in pattern) or r"\p" in pattern,
            "literal": bool(re.search(r"[A-Za-z]{2}", pattern)),
            "pattern_bytes": len(pattern.encode()), "regimes": measured,
            "wins": wins, "losses": losses,
            "worst_ratio": round(worst_ratio, 3), "worst_regime": worst_regime,
            "worst_count": worst_count,
            "pattern_sha256": digest,
            "comparison_eligibility": comparison["status"] if comparison else "not_censused",
            "comparison_reason": comparison["reason"] if comparison else "",
            "regexity_correctness_required": True,
        })
        summary[f"status_{status}"] += 1
        summary[f"partition_{partition}"] += 1
        if status == "measured":
            summary["comparable_pairs"] += measured
            summary["pair_wins"] += wins
            summary["pair_losses"] += losses
            summary["expressions_all_wins"] += wins == len(REGIMES)
            summary[f"{partition}_pair_wins"] += wins
            summary[f"{partition}_pair_losses"] += losses
            summary[f"{partition}_expressions_all_wins"] += wins == len(REGIMES)
            summary[f"{partition}_measured_expressions"] += 1
    result = dict(summary)
    for partition, values in ratios.items():
        ordered = sorted(values)
        for percentile in (50, 95, 99):
            result[f"{partition}_p{percentile}_ratio"] = round(
                ordered[(len(ordered) - 1) * percentile // 100], 3
            )
        result[f"{partition}_worst_ratio"] = round(ordered[-1], 3)
    return output, result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path, help="directory with complete sweep NDJSON")
    parser.add_argument("--output", type=Path, default=HERE / "results/inventory.tsv")
    parser.add_argument(
        "--compile-census", type=Path,
        help="source-bound actual compile census; approved syntax rejections remain explicit",
    )
    parser.add_argument(
        "--families", type=Path,
        help="complete inventory-families NDJSON; otherwise retain legacy lexical shapes",
    )
    parser.add_argument(
        "--ast-families", type=Path,
        help="inventory-ast-families NDJSON; conservatively union with required --families",
    )
    args = parser.parse_args()
    if args.ast_families is not None and args.families is None:
        parser.error("--ast-families requires --families; AST screening cannot weaken HIR quarantine")
    corpus = json.loads((ROOT / "expressions.json").read_text(encoding="utf-8"))
    compile_rows = list(records(args.results / "compile.ndjson"))
    comparisons = None
    if args.compile_census is not None:
        sys.path.insert(0, str(ROOT / "benches/performance_runs"))
        import expression_comparability
        if not args.compile_census.is_file():
            parser.error("--compile-census must identify an existing complete-index census")
        comparisons = expression_comparability.inventory(args.compile_census)
    families = family_metadata = None
    if args.ast_families is not None:
        families, family_metadata = parsed_ast_families.load(
            args.ast_families, args.families, corpus,
            source_family, holdout_sources(compile_rows),
        )
    elif args.families is not None:
        families, family_metadata = parsed_families.load(
            args.families, corpus, source_family, holdout_sources(compile_rows)
        )
    rows, summary = classify(
        compile_rows, records(args.results / "runtime.ndjson"), corpus, families, comparisons,
    )
    if family_metadata is not None:
        summary["structural_families"] = family_metadata
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", newline="", encoding="utf-8") as stream:
        writer = csv.DictWriter(stream, fieldnames=FIELDS, delimiter="\t")
        writer.writeheader()
        writer.writerows(rows)
    summary["source"] = str(args.results.resolve())
    provenance_path = args.results / "provenance.json"
    summary["provenance"] = (
        json.loads(provenance_path.read_text(encoding="utf-8"))
        if provenance_path.exists() else
        "unrecorded (legacy sweep; do not attribute to the current revision)"
    )
    (args.output.with_suffix(".json")).write_text(
        json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(json.dumps(summary, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
