#!/usr/bin/env python3
"""Exact corpus-loss Count rows and native CPS-bound geometric source cells.

No source operation cross product is generated. Collection groups every input
of one compiled pattern, supports disjoint pattern shards and durable resumption,
and records raw warmed Gungraun Ir without setup/process subtraction.
"""

import argparse
from collections import Counter, defaultdict
import csv
import gzip
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys

from family_replay import ROOT, compact_result, materialize, sha


HERE = Path(__file__).resolve().parent
PIN = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
OWNER = "01a142e0-c7a2-703f-bb93-857a0d3e78e3"
SHARD_OWNERS = (
    OWNER,
    "01a142ea-3998-736c-bb0c-b82194eba1f1",
    "01a142ea-89c8-725d-bcfe-cd820a567b12",
    "01a142ea-d83f-73e0-a828-9d9028aaae4a",
    "01a142eb-2bf0-74b8-b452-6a7f93bd8587",
    "01a142eb-7bc9-7697-a1e4-e59c06c1a110",
    "01a142eb-d281-7406-85ce-99fe6e20e1bd",
    "01a142ec-2249-76d5-9fa1-732a34fa33e8",
)
SOURCE_PATHS = (
    "expressions.json",
    "tools/expression-bench/loss_cases.tsv",
    "tools/expression-bench/src/main.rs",
    "tools/expression-bench/loss_cases.py",
    "crates/regexity/benches/corpus_losses.sh",
    "crates/regexity/benches/cps_bound_attribution.rs",
    "crates/regexity/benches/cps_bound_geometric.sh",
)
LEGACY_DIAGNOSTIC_PATHS = {
    "tools/expression-bench/loss_cases.py",
    "crates/regexity/benches/corpus_losses.sh",
    "crates/regexity/benches/cps_bound_geometric.sh",
}
GEOMETRIC = (
    ("quadratic-start-retries", r"(?:a|b).*c", "Nfa", None, "is_match", "ab"),
    ("ambiguous-loop", r"^(?:a|ab)+$", "Nfa", None, "is_match", "a"),
    ("nullable-choice-paths", r"(?:(a?)|(a?)){4,8}Z", "Dfa", None, "captures", "a"),
    ("deterministic-cps", r"[a-z]*needle\z", "Cps", None, "is_match", "a"),
    ("deterministic-pike-control", r"[a-z]*needle\z", "Nfa", "Nfa", "is_match", "a"),
)


def load(path):
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt", encoding="utf-8") as stream:
        return json.load(stream)


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + ".tmp")
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(temporary, "wt", encoding="utf-8") as stream:
        json.dump(value, stream, separators=(",", ":"), ensure_ascii=True)
        stream.write("\n")
    temporary.replace(path)


def text(value):
    return {"kind": "text", "text": value}


def repeat(value, count):
    return {"kind": "repeat", "value": text(value), "count": count}


def corpus_recipe(pattern, regime):
    # Rust Iterator::max_by_key keeps the LAST maximum when lengths tie.
    literals = re.split(r"[^A-Za-z0-9]", pattern)
    literal = max(enumerate(literals), key=lambda item: (len(item[1]), item[0]))[1]
    literal = literal[:64] if len(literal) >= 2 else "match"
    fixed = {
        "empty": text(""),
        "pattern-text": text(pattern.encode()[:65536].decode("utf-8", errors="ignore")),
        "ascii-prose": repeat(
            "The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n",
            256,
        ),
        "unicode-prose": repeat(
            "Шерлок Холмс 世界 αβγ café naïve 12345 — ordinary text.\n", 256
        ),
        "zero-run": repeat("0", 8192),
        "space-run": repeat(" ", 8192),
        "newline-run": repeat("\n", 8192),
        "alternating": repeat("ab01_- ", 4096),
        "literal-sparse": {
            "kind": "concat",
            "parts": [repeat("x", 4096), text(literal), repeat("y", 4096)],
        },
        "literal-dense": repeat(literal, max(1, 8192 // len(literal))),
    }
    for length in (256, 4096, 65536):
        fixed[f"a-run-{length}"] = repeat("a", length)
    return fixed[regime]


def inventory(output):
    sources = {}
    for path in SOURCE_PATHS:
        current = (ROOT / path).read_bytes()
        baseline = subprocess.check_output(["git", "show", f"{PIN}:{path}"], cwd=ROOT)
        # Only diagnostic gates may differ; archived adapter bodies stay exact.
        if path in LEGACY_DIAGNOSTIC_PATHS:
            current, guards = re.subn(
                rb"^[ \t]*# BEGIN REGEXITY_LEGACY_DIAGNOSTIC_GUARD\n"
                rb".*?^[ \t]*# END REGEXITY_LEGACY_DIAGNOSTIC_GUARD\n",
                b"", current, flags=re.MULTILINE | re.DOTALL,
            )
            if guards > 1:
                raise ValueError(f"multiple diagnostic gates in source adapter: {path}")
        if current != baseline:
            raise ValueError(f"source contract changed from 1f46101: {path}")
        sources[path] = {"sha256": sha(current), "bytes": len(current)}
    corpus = load(ROOT / "expressions.json")
    historical = load(ROOT / "crates/regexity/benches/instruction_baseline.json")
    inputs = {}
    cells = []

    def add(cell, recipe):
        data = materialize(recipe)
        recipe_hash = sha(json.dumps(recipe, sort_keys=True).encode())
        inputs.setdefault(recipe_hash, recipe)
        cell.update(
            coverage="canonical_existing", grain="operation_cell",
            measurement_owner=OWNER, dialect="Rust", iterations=1,
            pattern_sha256=sha(cell["pattern"].encode()),
            input_recipe_ref=recipe_hash, input_recipe_sha256=recipe_hash,
            input_bytes=len(data), input_sha256=sha(data),
            baseline_regexity_ir=None, current_regex_ir=None,
            final_regexity_ir=None, parity="not_run", status="unmeasured",
        )
        if cell["family"] == "corpus_losses":
            cell["canonical_shard"] = int(sha(cell["pattern"].encode()), 16) % 8
            cell["measurement_owner"] = SHARD_OWNERS[cell["canonical_shard"]]
        cells.append(cell)

    for name, pattern, backend, forced, operation, unit in GEOMETRIC:
        for length in (256, 4096, 65536):
            original = f"cps_bound_geometric/{name}/{length}/regexity"
            add({
                "id": "baseline/" + original, "family": "cps_bound_geometric",
                "source": "crates/regexity/benches/cps_bound_attribution.rs",
                "pattern": pattern, "regime": f"{name}/{length}",
                "operation": operation, "source_contract": "cps-bound",
                "expected_backend": backend, "force_backend": forced,
                "expected_answer": 0,
                "native_key": original,
                "historical_ir": historical["counts"][original],
                "historical_descriptor": historical["descriptors"][original],
                "historical_measurement": "legacy setup-subtracted; not fresh named-region Ir",
            }, {
                "kind": "concat", "parts": [
                    repeat(unit, (length - 1) // len(unit)),
                    text(unit[:(length - 1) % len(unit)] + "Y"),
                ],
            })
    with (ROOT / "tools/expression-bench/loss_cases.tsv").open() as stream:
        for offset, row in enumerate(csv.DictReader(stream, delimiter="\t")):
            index, regime = int(row["index"]), row["regime"]
            pattern = corpus[index]["expression"]
            add({
                "id": f"corpus_losses/{index}/{regime}/count",
                "family": "corpus_losses",
                "source": "tools/expression-bench/loss_cases.tsv",
                "source_line": offset + 2, "expression_index": index,
                "pattern": pattern, "regime": regime, "operation": "count",
                "source_contract": "corpus-count",
                "original_corpus_metadata": corpus[index].get("benchmark"),
            }, corpus_recipe(pattern, regime))
    ids = [cell["id"] for cell in cells]
    if len(ids) != len(set(ids)):
        raise ValueError("duplicate exact source cell")
    report = {
        "schema": "regexity-cell-results-v1", "baseline_ref": PIN,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "source_sha256": sources, "inputs": inputs, "cells": cells,
        "summary": {
            "source_cells": len(cells),
            "families": dict(Counter(cell["family"] for cell in cells)),
            "pattern_compile_groups": len({group_key(cell) for cell in cells}),
        },
    }
    save(output, report)
    print(json.dumps(report["summary"], sort_keys=True))


def group_key(cell):
    return cell["pattern"], cell.get("force_backend"), cell.get("force_operation")


def invoke(command, directory, timeout, env):
    with (directory / "driver.log").open("w") as log:
        with subprocess.Popen(command, cwd=ROOT, env=env, stdout=log,
                              stderr=subprocess.STDOUT, start_new_session=True) as process:
            try:
                return process.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait()
                raise


def collect(args):
    args.work = args.work.resolve()
    args.target_dir = args.target_dir.resolve()
    manifest = load(args.manifest)
    groups = defaultdict(list)
    for cell in manifest["cells"]:
        if args.family and cell["family"] not in args.family:
            continue
        key = group_key(cell)
        digest = sha(json.dumps(key).encode())
        if int(digest, 16) % args.shard_count == args.shard_index:
            groups[key].append(dict(cell))
    selected = [cell for group in groups.values() for cell in group]
    args.work.mkdir(parents=True, exist_ok=True)
    output = args.work / "results.json.gz"
    report = {
        key: manifest[key] for key in
        ("schema", "baseline_ref", "measurement", "source_sha256", "inputs")
    }
    report.update(stage="baseline", cells=selected,
                  manifest_sha256=sha(args.manifest.read_bytes()),
                  shard_index=args.shard_index, shard_count=args.shard_count)
    if output.exists():
        previous = load(output)
        for key in ("manifest_sha256", "shard_index", "shard_count"):
            if previous[key] != report[key]:
                raise ValueError(f"resume mismatch: {key}")
        prior = {cell["id"]: cell for cell in previous["cells"]}
        for cell in selected:
            cell.update(prior[cell["id"]])
    env = os.environ.copy()
    env.update(REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="")
    for key, group in groups.items():
        pending = [cell for cell in group if cell["status"] == "unmeasured"]
        if not pending:
            continue
        group_dir = args.work / sha(json.dumps(key).encode())
        group_dir.mkdir(exist_ok=True)
        artifact = None
        compile_failure = None
        for cell in pending:
            if compile_failure:
                cell.update(compile_failure)
                continue
            directory = group_dir / sha(cell["id"].encode())
            directory.mkdir()
            data = materialize(manifest["inputs"][cell["input_recipe_ref"]])
            if len(data) != cell["input_bytes"] or sha(data) != cell["input_sha256"]:
                raise ValueError(f"input integrity mismatch: {cell['id']}")
            haystack = directory / "haystack.txt"
            haystack.write_bytes(data)
            measurement = directory / "measurement"
            command = [
                sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
                "--pattern", cell["pattern"], "--haystack", str(haystack),
                "--regime", cell["regime"], "--output", str(measurement),
                "--iterations", "1", "--target-dir", str(args.target_dir),
                "--operations", cell["operation"],
            ]
            if cell["source_contract"] == "cps-bound":
                command.extend(["--source-contract", "cps-bound"])
            if cell.get("force_backend"):
                command.extend(["--force-backend", cell["force_backend"]])
            if artifact:
                command.extend(["--compiled-artifact", str(artifact)])
            try:
                returncode = invoke(command, directory, args.timeout_seconds, env)
                artifact_path = measurement / "artifact.json"
                if artifact_path.exists():
                    artifact = artifact_path
                if returncode:
                    log = (directory / "driver.log").read_text()
                    status = (
                        "compile_failure" if artifact is None and
                        "could not compile" in log else
                        "semantic_failure" if "assertion" in log else "tool_failure"
                    )
                    cell.update(status=status, reason=f"runner exit {returncode}",
                                diagnostic_tail=log[-3000:],
                                evidence=str(directory.relative_to(ROOT)))
                    if status == "compile_failure":
                        compile_failure = {
                            name: cell[name] for name in
                            ("status", "reason", "diagnostic_tail", "evidence")
                        }
                else:
                    pair, parity, provenance = compact_result(measurement, cell["operation"])
                    cell.update(
                        baseline_regexity_ir=pair["regexity"],
                        current_regex_ir=pair["reference"],
                        status="measured", parity="matched",
                        parity_evidence=parity, baseline_provenance=provenance,
                        evidence=str(directory.relative_to(ROOT)),
                        baseline_reference_comparison=(
                            "loss" if pair["regexity"] > pair["reference"] else
                            "win" if pair["regexity"] < pair["reference"] else "tie"
                        ),
                    )
            except subprocess.TimeoutExpired:
                cell.update(status="resource_timeout", reason="explicit watchdog; not timing evidence",
                            evidence=str(directory.relative_to(ROOT)))
                if artifact is None and not (measurement / "artifact.json").exists():
                    compile_failure = {
                        name: cell[name] for name in ("status", "reason", "evidence")
                    }
            except (OSError, ValueError) as error:
                cell.update(status="collection_failure", reason=str(error),
                            evidence=str(directory.relative_to(ROOT)))
            report["summary"] = dict(Counter(cell["status"] for cell in selected))
            save(output, report)
        report["summary"] = dict(Counter(cell["status"] for cell in selected))
        save(output, report)
        print(json.dumps(report["summary"], sort_keys=True), flush=True)
    print(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    inventory_parser = sub.add_parser("inventory")
    inventory_parser.add_argument("--output", type=Path, required=True)
    run = sub.add_parser("collect")
    run.add_argument("--manifest", type=Path, required=True)
    run.add_argument("--work", type=Path, required=True)
    run.add_argument("--target-dir", type=Path, required=True)
    run.add_argument("--family", action="append",
                     choices=("corpus_losses", "cps_bound_geometric"))
    run.add_argument("--shard-index", type=int, default=0)
    run.add_argument("--shard-count", type=int, default=1)
    run.add_argument("--timeout-seconds", type=int, default=300)
    args = parser.parse_args()
    for path in vars(args).values():
        if isinstance(path, Path) and not path.resolve().is_relative_to(ROOT):
            parser.error("all paths must remain inside repository")
    if args.command == "inventory":
        inventory(args.output)
    else:
        if not 0 <= args.shard_index < args.shard_count or args.timeout_seconds < 1:
            parser.error("invalid shard or timeout")
        collect(args)


if __name__ == "__main__":
    main()
