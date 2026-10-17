#!/usr/bin/env python3
"""Source-bound comparison eligibility; missing compiler evidence remains a gap."""

import argparse
from collections import Counter
from enum import StrEnum
import json
from pathlib import Path
import subprocess
import time

from corpus_source_measure import ROOT, load, save, sha

SYNTAX = ROOT / "benches/performance_runs/sswork_rust_syntax_rejection_census.json.gz"
ACTUAL = ROOT / "benches/performance_runs/sswork_expression_compile_census.json.gz"
SOURCE_SHA = "414057bb61082145638a755c3f54d2b49352b1d64ac583eb63251078043ac031"
AUTHORIZATION = {
    "authority": "human via supervisor",
    "approved_at": "2026-10-17T17:02:00Z",
    "scope": "Report the 1,417 Rust regex syntax rejections as unsupported comparisons; "
             "retain Regexity correctness coverage and benchmark every directly comparable expression.",
    "not_authorized": "Excluding resource failures, Regexity rejections, missing evidence, "
                      "correctness failures, or treating unsupported/unmeasured cells as wins.",
}


class Status(StrEnum):
    UNSUPPORTED = "unsupported_syntax_comparison"
    PENDING = "compile_evidence_pending"
    RESOURCE = "reference_resource_failure"
    NATIVE_REJECTED = "regexity_compile_failure"
    TOOL_FAILURE = "compile_tool_failure"
    SOURCE_ACCEPTED = "source_generation_accepted"


def identity(path):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError(f"path escapes checkout: {path}")
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())}


def syntax_inventory():
    corpus = ROOT / "expressions.json"
    if sha(corpus.read_bytes()) != SOURCE_SHA:
        raise ValueError("syntax rejection census belongs to a different expression source")
    expressions = load(corpus)
    census = load(SYNTAX)
    if (census["total"] != len(expressions)
            or census["statuses"] != {"parsed": 15311, "parse_failure": 1417}
            or census["provenance"]["parser_version"] != "0.8.11"):
        raise ValueError("unexpected syntax rejection census configuration/counts")
    failures = {}
    for failure in census["failures"]:
        index = failure["index"]
        if (type(index) is not int or not 0 <= index < len(expressions)
                or index in failures or failure["status"] != "parse_failure"
                or failure["expression"] != expressions[index]["expression"]
                or not failure["error"]):
            raise ValueError(f"invalid syntax rejection source binding: {index}")
        failures[index] = failure
    if (len(failures) != 1417 or sum(census["failure_reasons"].values()) != 1417
            or Counter(row["error"].splitlines()[-1] for row in failures.values())
            != census["failure_reasons"]):
        raise ValueError("syntax rejection diagnostics/counts differ")
    return expressions, failures


def classify(reference, native, syntax_failure):
    if reference and reference["status"] == "resource_failure":
        return Status.RESOURCE, "Rust regex actual compilation exceeded its default size limit"
    if reference and reference["status"] in {"process_failure", "timeout"}:
        return Status.TOOL_FAILURE, "Rust regex actual compilation did not complete"
    if reference and reference["status"] == "syntax_rejected":
        return Status.UNSUPPORTED, reference["diagnostic"]["message"]
    if syntax_failure:
        if reference and reference["status"] == "accepted":
            raise ValueError("actual regex compilation contradicts the approved syntax census")
        return Status.UNSUPPORTED, syntax_failure["error"]
    if native and native["status"] == "source_generation_rejected":
        return Status.NATIVE_REJECTED, native["diagnostic"]["display"]
    if native and native["status"] in {"process_failure", "timeout"}:
        return Status.TOOL_FAILURE, "Regexity source generation did not complete"
    if reference and native and reference["status"] == native["status"] == "accepted":
        return Status.SOURCE_ACCEPTED, "Both compiler frontends accepted; generated Rust and parity pending"
    return Status.PENDING, "Actual engine compilation evidence incomplete; syntax acceptance is not comparability"


def inventory(actual_path=ACTUAL):
    expressions, failures = syntax_inventory()
    actual = load(actual_path) if actual_path.exists() else None
    if actual:
        if actual["corpus"] != identity(ROOT / "expressions.json"):
            raise ValueError("actual compile census corpus identity differs")
        for source in actual["sources"]:
            if identity(ROOT / source["path"]) != source:
                raise ValueError("actual compile census source changed")
        if len(actual["expressions"]) != len(expressions):
            raise ValueError("actual compile census must retain every index")
    rows = []
    for index, expression in enumerate(expressions):
        pattern = expression["expression"]
        digest = sha(pattern.encode())
        compiled = actual["expressions"][index] if actual else {}
        if actual and (compiled["index"] != index or compiled["pattern_sha256"] != digest):
            raise ValueError(f"actual compile census index/hash differs: {index}")
        reference, native = compiled.get("reference"), compiled.get("regexity")
        for engine, record in (("reference", reference), ("regexity", native)):
            allowed = {"accepted", "process_failure", "timeout"} | (
                {"syntax_rejected", "resource_failure"} if engine == "reference"
                else {"source_generation_rejected"})
            if record and record.get("status") not in allowed:
                raise ValueError(f"invalid {engine} compile status at {index}")
        status, reason = classify(reference, native, failures.get(index))
        rows.append({
            "index": index, "pattern_sha256": digest, "status": status, "reason": reason,
            "reference_compile": reference or {"status": "not_run"},
            "regexity_compile": native or {"status": "not_run"},
            "regexity_correctness_required": True,
            "regexity_correctness_status": (
                "generated_rust_and_oracle_pending" if native and native["status"] == "accepted"
                else "compile_failure" if native else "compile_evidence_pending"),
            "generated_rust_validation": "not_run", "parity": "not_run",
            "measured": False, "win": False,
        })
    return rows


def annotate_cells(cells, comparisons=None):
    """Retain every contract; only approved unsupported pairs leave the work queue."""
    comparisons = inventory() if comparisons is None else comparisons
    for cell in cells:
        index = cell["expression_index"]
        if type(index) is not int or not 0 <= index < len(comparisons):
            raise ValueError(f"invalid expression index: {index}")
        comparison = comparisons[index]
        if sha(cell["pattern"].encode()) != comparison["pattern_sha256"]:
            raise ValueError(f"comparison pattern differs at index {index}")
        cell["comparison_eligibility"] = comparison["status"]
        cell["comparison_reason"] = comparison["reason"]
        cell["regexity_correctness_required"] = True
        cell["regexity_correctness_status"] = comparison["regexity_correctness_status"]
        if comparison["status"] == Status.UNSUPPORTED:
            if cell["status"] == "measured":
                raise ValueError("unsupported syntax cannot have a measured comparison")
            cell.update(status=Status.UNSUPPORTED, parity="not_run", measured=False, win=False)
    return cells


def collect(args):
    runner = args.runner.resolve()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        raise ValueError("output escapes checkout")
    expressions, _ = syntax_inventory()
    runner_identity = identity(runner)
    sources = [identity(Path(__file__)),
               identity(ROOT / "tools/expression-bench/src/inventory_compile.rs"),
               identity(ROOT / "tools/expression-bench/Cargo.lock")]
    for crate in ("regexity", "regexity_macros_impl"):
        sources.extend(identity(path) for path in sorted((ROOT / "crates" / crate / "src").rglob("*.rs")))
        sources.append(identity(ROOT / "crates" / crate / "Cargo.toml"))
    corpus = identity(ROOT / "expressions.json")
    if output.exists():
        report = load(output)
        if (report["sources"] != sources or report["corpus"] != corpus
                or report["runner"] != runner_identity):
            raise ValueError("cannot resume census from different sources or executable")
    else:
        report = {
            "schema": "regexity-expression-compile-census-v1",
            "corpus": corpus, "sources": sources, "authorization": AUTHORIZATION,
            "runner": runner_identity,
            "compile_contract": {
                "reference": "regex 1.13.1 RegexBuilder::new(pattern).build(), all defaults; "
                             "equivalent to official regex::Regex::new",
                "regexity": "RegexBuilder::new(...).dialect(Dialect::Rust).build_reporting(); "
                            "unicode-properties; default options",
                "generated_rust_validation": "not_run; source generation acceptance is not a successful cargo build",
                "parity": "not_run", "measurements": 0,
            },
            "expressions": [
                {"index": index, "pattern_sha256": sha(row["expression"].encode())}
                for index, row in enumerate(expressions)
            ],
        }
    def checkpoint():
        report["counts"] = {
            engine: dict(Counter(row.get(engine, {}).get("status", "not_run")
                                 for row in report["expressions"]))
            for engine in ("reference", "regexity")
        }
        save(output, report)

    def run(engine, start, length):
        try:
            result = subprocess.run(
                [str(runner), str(ROOT / "expressions.json"), engine, str(start), str(length)],
                cwd=ROOT, capture_output=True, text=True, timeout=args.timeout_seconds,
                check=False,
            )
        except subprocess.TimeoutExpired as error:
            text = error.stdout or b""
            text = text.decode() if isinstance(text, bytes) else text
            failure = {"status": "timeout", "timeout_seconds": args.timeout_seconds}
        else:
            text = result.stdout
            failure = {"status": "process_failure", "exit_code": result.returncode,
                       "diagnostic": result.stderr[-8000:]}
            if result.returncode == 0:
                failure = None
        seen = set()
        for line in text.splitlines():
            record = json.loads(line)
            index = record["index"]
            if (index in seen or not start <= index < start + length
                    or record["engine"] != engine
                    or record["pattern"] != expressions[index]["expression"]
                    or record["status"] not in {
                        "accepted", "syntax_rejected", "resource_failure", "source_generation_rejected"}):
                raise ValueError("runner emitted invalid/duplicate compile record")
            seen.add(index)
            record.pop("pattern")
            report["expressions"][index][engine] = record
        missing = set(range(start, start + length)) - seen
        if missing and failure is None:
            raise ValueError("successful runner omitted compile records")
        for index in missing:
            report["expressions"][index][engine] = failure
        if engine == "reference" or start % 32 == 31:
            checkpoint()

    if any("reference" not in row for row in report["expressions"]):
        run("reference", 0, len(expressions))
    deadline = time.monotonic() + args.native_budget_seconds
    for index, row in enumerate(report["expressions"]):
        if time.monotonic() >= deadline:
            break
        if "regexity" not in row:
            run("regexity", index, 1)
    checkpoint()
    print(json.dumps(report["counts"], sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runner", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=ACTUAL)
    parser.add_argument("--timeout-seconds", type=float, default=120)
    parser.add_argument("--native-budget-seconds", type=float, default=120)
    args = parser.parse_args()
    if args.timeout_seconds <= 0 or args.native_budget_seconds < 0:
        parser.error("timeout must be positive and native budget nonnegative")
    collect(args)


if __name__ == "__main__":
    main()
