#!/usr/bin/env python3
import argparse
import json
import re
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CORPUS = ROOT / "expressions.json"
RESULTS = HERE / "results"


def indexes(specification):
    result = set()
    for item in specification.replace("\n", " ").split(","):
        item = item.strip()
        if not item:
            continue
        if "-" in item:
            start, end = map(int, item.split("-", 1))
            result.update(range(start, end + 1))
        else:
            result.add(int(item))
    return result


NATIVE_DEFINITE = indexes(
    """
    """
)
NATIVE_UNSUPPORTED = indexes(
    """
    """
)
NATIVE_INVALID = indexes(
    """
    107,146,226,229,467,542-543,553,624,921,1279-1281,1376,1446,
    1505,1566,1745,1811,2367,2377,2379,2390,2511,2548,2653,2668,
    2754,2804,2857,3058,3260-3262,3545,3711,3723,3736,4504,4516-4519,
    6517,6589,8028,8562-8563,8755,8796,9516,9912,9938,10289,12847,
    12957,13326,13634,13719,13867,13953
    """
)
NATIVE_APPROXIMATE = indexes(
    """
    1142-1144,1456,5693,7121
    """
)
NATIVE_MISSING_FLAGS = indexes(
    """
    4-5,7,88,8561
    """
)
NATIVE_COMPILER_PANICS = {3107, 7541}

RUNTIME_DEFINITE = set()
RUNTIME_LIKELY = indexes(
    """
    589,604,623,930,1426,1610,1665,1708,2761,3836,5593,7586,
    8093,8095,8169,8272,8299,8301,8370,8391,9386,12055,12431,13878
    """
)
RUNTIME_MEASURED_GAPS = indexes(
    """
    579,595,650,661,665,731,789,1326,1409,1578,1711-1712,2066,
    2156,2426-2427,2539,2570,2824,2838,2941,4343,4653,4661,5411,
    5590,5601,6003,6205-6206,7139,7286,7372,7677,7849,8076,8191,
    8194,8208-8209,8224,8577,8597,8748-8749,8929,9027,9041-9042,
    9193,9203-9205,9208,9387-9388,9417-9419,9765,9830,9904,10025,
    10967,11371,11614,11958,12095,12111,13258,13467
    """
) - RUNTIME_LIKELY
RUNTIME_BUDGET = indexes(
    """
    127,442,490,595,665,731,825,851,942,955,988,1619,1883,2168,2477,
    2570,2805,5601,5699,6205-6206,9904,10127
    """
) - RUNTIME_MEASURED_GAPS
RUNTIME_APPROXIMATE = indexes(
    """
    536,1386-1388,2305,4495,6191,6996,8151,8845
    """
)

STACK_OVERFLOW_DETAILS = {
    760: "A repeated capture recurses once for every character matched by the word branch.",
    865: "A capture in one alternative disqualifies the entire repeated body from iterative emission.",
    2443: "The repeated outer capture, including a nested named capture, recurses once per character.",
    8737: "The captured repeated group consumes the homogeneous input one character per recursive call.",
    8807: "The captured inner star recursively consumes the input before the required closing parenthesis fails.",
    8808: "The captured inner plus recursively consumes the complete homogeneous input.",
    8812: "The captured lazy loop recursively retries the required trailing dot at every position.",
    8816: "The captured word-or-hyphen loop recurses over the input before testing the required suffix.",
    8964: "The repeated capture is not converted to an iterative loop because its alternating edge is not proven.",
    8994: "The captured outer star consumes one character per recursive invocation.",
    9163: "An unbounded loop inside one alternative prevents explicit-frame emission, despite another branch matching the input.",
    9793: "The repeated capture emits a recursive capture/alternative/memoization cycle.",
}

ANGLE_MISMATCHES = {6919, 6922, 11856}
CAPTURE_SLOT_PANICS = {
    491,
    749,
    763,
    1079,
    2419,
    2625,
    2626,
    2718,
    2814,
    3535,
    3537,
    5447,
    5797,
    6047,
    6802,
    8385,
    13171,
}


def dialect(engine):
    if engine == ".NET Regex":
        return "DotNet"
    if engine in ("ECMAScript RegExp", "Rust regress"):
        return "JavaScript"
    if engine in ("Go regexp (RE2)", "RE2 (Prometheus relabeling)"):
        return "Go"
    if engine in ("Java Pattern", "Kotlin Regex (Java Pattern)"):
        return "Java"
    if engine in ("Python re", "Python regex"):
        return "Python"
    if engine == "Rust regex":
        return "Rust"
    return "Pcre"


def load_ndjson(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line]


def finding(failure, classification, verdict, confidence, summary):
    return {
        "failure": failure,
        "classification": classification,
        "verdict": verdict,
        "confidence": confidence,
        "summary": summary,
    }


def native_compile_finding(index, record):
    error = record.get("native_error", "")
    if record["native_status"] == "build_timeout":
        return finding(
            "native_compile_timeout",
            "generated_code_scalability",
            "likely_bug",
            "high",
            "This valid PCRE-family expression exceeded the isolated 180-second build budget. "
            "Its bounded wildcards or large alternations trigger NFA expansion, DFA "
            "determinization, and very large generated tables before fallback.",
        )
    if record["native_status"] == "build_failed":
        if index == 662:
            return finding(
                "native_build_failure",
                "generated_capture_slot_out_of_bounds",
                "bug",
                "high",
                "The generated matcher allocates two capture slots but indexes slot two. "
                "Rust's unconditional-panic lint rejects the generated code.",
            )
        return finding(
            "native_build_failure",
            "benchmark_build_error",
            "inconclusive",
            "high",
            "The isolated generated matcher failed to build for a reason other than the "
            "compile deadline. The build log must be inspected before attributing this to Regexity.",
        )
    if index in NATIVE_COMPILER_PANICS:
        return finding(
            "native_compile_rejection",
            "regexity_macro_compiler_panic",
            "bug",
            "high",
            "Regexity panics while compiling an expression that both the source engine and "
            f"the previous corpus sweep accepted. Reported error: {error}",
        )
    if index in NATIVE_DEFINITE:
        if "[^]" in record["expression"]:
            cause = "Regexity misparses JavaScript's valid empty negated class `[^]`."
        elif index == 5634:
            cause = "Regexity mistakes valid .NET character-class subtraction for an out-of-order range."
        elif index == 11868:
            cause = "Regexity's Go profile incorrectly rejects RE2's valid `\\Q...\\E` quoting."
        else:
            cause = "Regexity rejects a valid braced hexadecimal escape supported by this exact source dialect."
        return finding(
            "native_compile_rejection",
            "exact_dialect_parser_defect",
            "bug",
            "high",
            f"{cause} Reported error: {error}",
        )
    if index in NATIVE_UNSUPPORTED:
        return finding(
            "native_compile_rejection",
            "unsupported_valid_dialect_feature",
            "bug",
            "high",
            "The expression is valid for its source engine, but Regexity's corresponding "
            f"dialect does not implement the required syntax. Reported error: {error}",
        )
    if index in NATIVE_INVALID:
        return finding(
            "native_compile_rejection",
            "invalid_expression_or_extraction_fragment",
            "not_bug",
            "high",
            "The recorded text is invalid for its stated source dialect, usually because "
            f"static extraction captured only a regex fragment. Reported error: {error}",
        )
    if index in NATIVE_APPROXIMATE:
        return finding(
            "native_compile_rejection",
            "approximate_dialect_mapping",
            "inconclusive",
            "high",
            "The source engine has no exact Regexity dialect and was approximated as PCRE. "
            f"The rejected construct has different source-engine semantics. Reported error: {error}",
        )
    if index in NATIVE_MISSING_FLAGS:
        return finding(
            "native_compile_rejection",
            "external_flags_not_captured",
            "not_bug",
            "high",
            "The expression depends on an external verbose, Unicode, or Unicode-sets flag "
            f"that expressions.json did not capture. Reported error: {error}",
        )
    raise AssertionError(f"unclassified native compile rejection {index}")


def rust_compile_finding(record):
    error = record["rust_regexity_error"]
    if "panicked while compiling" in error:
        return finding(
            "rust_comparison_compile_rejection",
            "regexity_macro_compiler_panic",
            "bug",
            "high",
            "Regexity panics while compiling an expression accepted by regex 1.12.4. "
            f"Reported error: {error}",
        )
    if "possessive quantifier" in error:
        cause = (
            "Regexity interprets the second quantifier as a possessive suffix, while "
            "regex 1.12.4 accepts it as nested repetition."
        )
    elif "hex escape" in error:
        cause = "Regexity's Rust dialect lacks a braced hexadecimal escape accepted by regex 1.12.4."
    else:
        cause = "Regexity's Rust dialect lacks a Unicode property alias accepted by regex 1.12.4."
    return finding(
        "rust_comparison_compile_rejection",
        "rust_dialect_compatibility",
        "bug",
        "high",
        f"{cause} Reported error: {error}",
    )


def reconstruct_runtime(runtime, compile_records):
    states = {}
    measurements = defaultdict(list)
    failures = {}
    for record in runtime:
        index = record.get("index")
        if record["kind"] == "case_start":
            states[index] = {"regime": None, "completed": []}
        elif record["kind"] == "regime_start":
            states[index]["regime"] = record["regime"]
            states[index]["completed"] = []
        elif record["kind"] == "runtime":
            states[index]["completed"].append(record["implementation"])
            measurements[index].append(record)
        elif record["kind"] in ("timeout", "case_failure"):
            compile_record = compile_records[index]
            expected = []
            if compile_record["native_status"] == "accepted":
                expected.append("regexity-native")
            if compile_record.get("rust_regexity_status") == "accepted":
                expected.extend(("regexity-rust", "rust-regex"))
            completed = states[index]["completed"]
            stopped = next(
                (implementation for implementation in expected if implementation not in completed),
                "between-regimes",
            )
            estimated_ns = sum(
                item["nanoseconds_per_iteration"] * (item["iterations"] + 1)
                for item in measurements[index]
            )
            failures[index] = {
                "kind": record["kind"],
                "last_regime": states[index]["regime"],
                "stopped_implementation": stopped,
                "estimated_completed_ms": round(estimated_ns / 1_000_000, 3),
            }
    return failures, measurements


def runtime_timeout_finding(index, state):
    location = (
        f"The aggregate deadline expired in `{state['stopped_implementation']}` during "
        f"`{state['last_regime']}` after approximately "
        f"{state['estimated_completed_ms']:.3f} ms of recorded and warm-up-equivalent work."
    )
    if index in RUNTIME_DEFINITE:
        return finding(
            "runtime_timeout",
            "generated_strategy_selection",
            "bug",
            "high",
            location
            + " Reverse-inner scanning was selected ahead of the expression's start anchor, "
            "creating avoidable candidate work.",
        )
    if index in RUNTIME_LIKELY or index in RUNTIME_MEASURED_GAPS:
        return finding(
            "runtime_timeout",
            "pathological_regexity_runtime",
            "likely_bug",
            "high",
            location
            + " The focused ten-second rerun remained pathological, or completed comparison "
            "regimes showed a large Regexity/reference gap.",
        )
    if index in RUNTIME_BUDGET:
        return finding(
            "runtime_timeout",
            "aggregate_benchmark_budget",
            "not_bug",
            "high",
            location
            + " Earlier repeated measurements consumed the shared two-second case budget; "
            "this does not establish a single-call Regexity failure.",
        )
    if index in RUNTIME_APPROXIMATE:
        return finding(
            "runtime_timeout",
            "approximate_dialect_mapping",
            "inconclusive",
            "high",
            location
            + " The source engine was approximated as PCRE and no same-language reference "
            "accepted the expression, so attribution to Regexity is unreliable.",
        )
    return finding(
        "runtime_timeout",
        "documented_backtracking_or_counting_complexity",
        "not_bug",
        "medium",
        location
        + " The expression has broad retry paths, dense empty matches, nested repetition, "
        "or richer-dialect backtracking consistent with Regexity's documented complexity model.",
    )


def correctness_finding(index, mismatches):
    regimes = ", ".join(item["regime"] for item in mismatches)
    if index == 712:
        return finding(
            "rust_answer_mismatch",
            "greedy_captured_prefix_count",
            "bug",
            "high",
            "A greedy captured prefix before a bracketed field misses the pattern-text "
            f"match accepted by regex 1.12.4. Mismatched regimes: {regimes}.",
        )
    if index == 2569:
        return finding(
            "rust_answer_mismatch",
            "lazy_class_run_count",
            "bug",
            "high",
            "The specialized count path collapses a lazy ASCII class run wrapped in an "
            "exactly-once repetition into one match instead of one match per character. "
            f"Mismatched regimes: {regimes}.",
        )
    if index == 5334:
        return finding(
            "rust_answer_mismatch",
            "delimited_class_count",
            "bug",
            "high",
            "The specialized delimiter/class count path returns fewer non-overlapping "
            f"matches than regex 1.12.4. Mismatched regimes: {regimes}.",
        )
    if index == 5848:
        return finding(
            "rust_answer_mismatch",
            "reference_engine_interval_negation",
            "not_bug",
            "high",
            "Regexity correctly excludes the inclusive U+D7FF and U+E000 range endpoints. "
            "regex-syntax 0.8.11 swaps a reversed interval while negating adjacent "
            "surrogate-boundary ranges, so the reference result is wrong.",
        )
    if index in ANGLE_MISMATCHES:
        return finding(
            "rust_answer_mismatch",
            "rust_directed_word_boundary",
            "bug",
            "high",
            "Rust regex treats `\\<` and `\\>` as directed Unicode word boundaries, but "
            f"Regexity treats them as literal angle brackets. Mismatched regimes: {regimes}.",
        )
    raise AssertionError(f"unclassified answer mismatch {index}")


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--start", type=int)
    parser.add_argument("--limit", type=int)
    return parser.parse_args()


def main():
    args = parse_args()
    corpus = json.loads(CORPUS.read_text())
    compile_records = {
        record["index"]: record
        for record in load_ndjson(RESULTS / "compile.ndjson")
    }
    runtime_records = load_ndjson(RESULTS / "runtime.ndjson")
    outliers = json.loads((RESULTS / "outliers.json").read_text())
    selected = sorted(compile_records)
    if args.start is not None:
        selected = [index for index in selected if index >= args.start]
    if args.limit is not None:
        selected = selected[: args.limit]
    assert selected
    assert selected == list(range(selected[0], selected[-1] + 1))
    for index in selected:
        source = corpus[index]
        record = compile_records[index]
        assert source["expression"] == record["expression"]
        assert source["engine"] == record["engine"]
        assert source["url"] == record["url"]

    native_rejections = {
        index
        for index, record in compile_records.items()
        if index in selected
        if record["native_status"] == "rejected"
    }
    native_partition = (
        NATIVE_DEFINITE
        | NATIVE_UNSUPPORTED
        | NATIVE_INVALID
        | NATIVE_APPROXIMATE
        | NATIVE_MISSING_FLAGS
        | NATIVE_COMPILER_PANICS
    )
    assert native_rejections <= native_partition

    failures, measurements = reconstruct_runtime(runtime_records, compile_records)
    failures = {index: state for index, state in failures.items() if index in selected}
    timeout_indexes = {
        index for index, state in failures.items() if state["kind"] == "timeout"
    }
    timeout_classes = (
        RUNTIME_DEFINITE,
        RUNTIME_LIKELY,
        RUNTIME_MEASURED_GAPS,
        RUNTIME_BUDGET,
        RUNTIME_APPROXIMATE,
    )
    assert all(
        left.isdisjoint(right)
        for offset, left in enumerate(timeout_classes)
        for right in timeout_classes[offset + 1 :]
    )
    assert set().union(*timeout_classes) < set(range(len(corpus)))

    mismatch_by_index = defaultdict(list)
    for mismatch in outliers["rust_answer_mismatches"]:
        if mismatch["index"] in selected:
            mismatch_by_index[mismatch["index"]].append(mismatch)

    for index in selected:
        source = corpus[index]
        record = compile_records[index]
        analyses = []
        if record["native_status"] != "accepted":
            analyses.append(native_compile_finding(index, record))
        if record.get("rust_regexity_status") == "rejected":
            analyses.append(rust_compile_finding(record))

        runtime_state = failures.get(index)
        if runtime_state and runtime_state["kind"] == "timeout":
            analyses.append(runtime_timeout_finding(index, runtime_state))
        elif runtime_state and runtime_state["kind"] == "case_failure":
            if index in CAPTURE_SLOT_PANICS:
                analyses.append(
                    finding(
                        "runtime_process_failure",
                        "generated_capture_slot_out_of_bounds",
                        "bug",
                        "high",
                        "The generated count matcher indexes beyond its capture-state array "
                        "and panics instead of returning a count.",
                    )
                )
            else:
                analyses.append(
                    finding(
                        "runtime_process_failure",
                        "recursive_generated_loop_stack_overflow",
                        "bug",
                        "high",
                        STACK_OVERFLOW_DETAILS[index]
                        + " The first count over the 65,536-byte `a` run exhausts the process stack.",
                    )
                )

        mismatches = mismatch_by_index.get(index)
        if mismatches:
            analyses.append(correctness_finding(index, mismatches))

        compile_result = {
            "status": record["native_status"],
            "dialect": record.get("dialect", dialect(source["engine"])),
        }
        if record["native_status"] == "accepted":
            compile_result["strategy"] = record["strategy"]
            compile_result["generated_bytes"] = record["generated_bytes"]
        elif record["native_status"] == "rejected":
            compile_result["error"] = record["native_error"]
        elif record["native_status"] == "build_timeout":
            compile_result["timeout_seconds"] = 180
        else:
            compile_result["error"] = "See tools/expression-bench/results/build.log"

        rust_result = {"status": record["rust_regexity_status"]}
        if record.get("rust_regexity_error"):
            rust_result["error"] = record["rust_regexity_error"]

        if runtime_state:
            runtime_result = {
                "status": (
                    "timeout"
                    if runtime_state["kind"] == "timeout"
                    else "process_failure"
                ),
                "last_regime": runtime_state["last_regime"],
                "stopped_implementation": runtime_state["stopped_implementation"],
            }
            if runtime_state["kind"] == "timeout":
                runtime_result["timeout_ms"] = 2_000
            else:
                runtime_result["failure"] = (
                    "capture_slot_out_of_bounds"
                    if index in CAPTURE_SLOT_PANICS
                    else "stack_overflow"
                )
        elif measurements.get(index):
            runtime_result = {"status": "completed"}
        else:
            runtime_result = {"status": "not_run"}

        if mismatches:
            correctness = {
                "status": "mismatch",
                "mismatches": [
                    {
                        "regime": item["regime"],
                        "regexity_count": item["regexity_count"],
                        "regex_count": item["regex_count"],
                    }
                    for item in mismatches
                ],
            }
        elif record["rust_regexity_status"] != "accepted":
            correctness = {"status": "not_compared"}
        elif runtime_result["status"] != "completed":
            correctness = {"status": "incomplete"}
        else:
            correctness = {"status": "matched"}

        source["benchmark"] = {
            "native_compile": compile_result,
            "rust_comparison_compile": rust_result,
            "runtime": runtime_result,
            "correctness": correctness,
        }
        if analyses:
            source["benchmark"]["analysis"] = analyses

    analyzed_indexes = {
        index
        for index in selected
        if "analysis" in corpus[index]["benchmark"]
    }
    expected_analyzed = (
        {
            index
            for index, record in compile_records.items()
            if index in selected
            if record["native_status"] != "accepted"
        }
        | {
            index
            for index, record in compile_records.items()
            if index in selected and record.get("rust_regexity_status") == "rejected"
        }
        | set(failures)
        | set(mismatch_by_index)
    )
    assert analyzed_indexes == expected_analyzed

    CORPUS.write_text(json.dumps(corpus, ensure_ascii=False, indent=2) + "\n")
    print(
        json.dumps(
            {
                "records": len(selected),
                "first_index": selected[0],
                "last_index": selected[-1],
                "analyzed_failure_expressions": len(analyzed_indexes),
                "analysis_findings": sum(
                    len(source["benchmark"].get("analysis", [])) for source in corpus
                ),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
