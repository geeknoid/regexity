#!/usr/bin/env python3
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import subprocess
import sys
import time
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CORPUS = ROOT / "expressions.json"
RESULTS = HERE / "results"
TARGET = HERE / "target" / "release" / "expression-runner"


def provenance(args, end):
    def git(*command):
        return subprocess.check_output(
            ["git", *command], cwd=ROOT, text=True
        ).strip()

    tracked_diff = subprocess.check_output(
        ["git", "diff", "--binary", "HEAD", "--", "."], cwd=ROOT
    )
    untracked = git("ls-files", "--others", "--exclude-standard").splitlines()
    source = {
        "revision": git("rev-parse", "HEAD"),
        "tracked_diff_sha256": hashlib.sha256(tracked_diff).hexdigest(),
        "untracked_sha256": {
            name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
            for name in untracked
        },
    }
    return {
        "source": source,
        "corpus_sha256": hashlib.sha256(CORPUS.read_bytes()).hexdigest(),
        "compile_census": (
            {
                "path": str(args.compile_census.resolve()),
                "sha256": hashlib.sha256(args.compile_census.read_bytes()).hexdigest(),
            } if getattr(args, "compile_census", None) is not None else None
        ),
        "regex_version": tomllib.loads(
            (HERE / "Cargo.toml").read_text(encoding="utf-8")
        )["dependencies"]["regex"],
        "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
        "machine": platform.platform(),
        "python": sys.version.split()[0],
        "flags": {
            "start": args.start, "end": end, "batch_size": args.batch_size,
            "compile_timeout": args.compile_timeout,
            "case_timeout_ms": args.case_timeout_ms,
            "rust_only": args.rust_only,
            "measurement_budget_ms": os.environ.get(
                "EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS", "50"
            ),
            "rustflags": os.environ.get("RUSTFLAGS", ""),
        },
    }


def arguments():
    parser = argparse.ArgumentParser()
    parser.add_argument("--start", type=int, default=0)
    parser.add_argument("--limit", type=int)
    parser.add_argument("--batch-size", type=int, default=64)
    parser.add_argument("--compile-timeout", type=int, default=180)
    parser.add_argument("--case-timeout-ms", type=int, default=2_000)
    parser.add_argument(
        "--compile-census", type=Path,
        help="source-bound compile census; retain explicit unsupported comparisons and correctness gaps",
    )
    parser.add_argument(
        "--results-dir", type=Path, default=RESULTS, help="isolated sweep output"
    )
    parser.add_argument(
        "--rust-only",
        action="store_true",
        help="compile only the Rust-dialect Regexity and regex comparison arms",
    )
    parser.add_argument(
        "--resume",
        action="store_true",
        help="continue the longest fully completed prefix in results/",
    )
    return parser.parse_args()


def append_json(path, record):
    with path.open("a", encoding="utf-8") as output:
        output.write(json.dumps(record, ensure_ascii=False) + "\n")


def run_command(command, env, timeout, stdout, stderr):
    process = subprocess.Popen(
        command,
        cwd=HERE,
        env=env,
        stdout=stdout,
        stderr=stderr,
        start_new_session=True,
        text=True,
    )
    try:
        return process.wait(timeout=timeout), False
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        return process.returncode, True


def build(start, length, timeout, log):
    env = os.environ.copy()
    env["EXPRESSION_BENCH_START"] = str(start)
    env["EXPRESSION_BENCH_LEN"] = str(length)
    with log.open("a", encoding="utf-8") as output:
        output.write(f"\n=== build {start}..{start + length} ===\n")
        output.flush()
        return run_command(
            ["cargo", "build", "--release", "--bin", "expression-runner"],
            env,
            timeout,
            output,
            output,
        )


def run_binary(arguments, output_path, error_path, timeout):
    with output_path.open("a", encoding="utf-8") as output, error_path.open(
        "a", encoding="utf-8"
    ) as error:
        return run_command([str(TARGET), *arguments], os.environ.copy(), timeout, output, error)


def load_ndjson(path):
    lines = [line for line in path.read_text().splitlines() if line]
    records = []
    for number, line in enumerate(lines, 1):
        try:
            records.append(json.loads(line))
        except json.JSONDecodeError as error:
            if number != len(lines):
                raise ValueError(f"{path}:{number}: {error}") from error
            break
    return records


def responsible_work_term(regime):
    if regime.endswith("dense"):
        return "match_publication_cost"
    if regime.endswith("early"):
        return "early_termination_credit"
    if regime.endswith("late"):
        return "verifier_work"
    if regime.endswith("sparse"):
        return "scan_work"
    return "setup_cost"


def runtime_case_is_complete(index, compile_record, runtime_by_index):
    records = runtime_by_index[index]
    if any(record["kind"] in ("timeout", "case_failure") for record in records):
        return True
    if any(record["kind"] == "case_end" for record in records):
        return True

    expected = []
    if compile_record["native_status"] == "accepted":
        expected.append("regexity-native")
    if compile_record.get("rust_regexity_status") == "accepted":
        expected.extend(("regexity-rust", "rust-regex"))
    if not expected:
        return True

    final = {
        record["implementation"]
        for record in records
        if record["kind"] == "runtime" and record["regime"] == "literal-dense"
    }
    return final == set(expected)


def resume_index(start, end):
    compile_path = RESULTS / "compile.ndjson"
    runtime_path = RESULTS / "runtime.ndjson"
    try:
        compile_records = load_ndjson(compile_path)
        runtime_records = load_ndjson(runtime_path)
    except (ValueError, OSError) as error:
        raise SystemExit(f"cannot resume malformed benchmark results: {error}") from error

    compile_by_index = {}
    for record in compile_records:
        index = record["index"]
        if index in compile_by_index:
            raise SystemExit(f"cannot resume duplicate compile record {index}")
        compile_by_index[index] = record

    runtime_by_index = collections.defaultdict(list)
    for record in runtime_records:
        if "index" in record:
            runtime_by_index[record["index"]].append(record)

    checkpoint = start
    while checkpoint < end:
        record = compile_by_index.get(checkpoint)
        if record is None or not runtime_case_is_complete(
            checkpoint, record, runtime_by_index
        ):
            break
        checkpoint += 1

    compile_lines = [
        json.dumps(record, ensure_ascii=False)
        for record in compile_records
        if record["index"] < checkpoint
    ]
    runtime_lines = [
        json.dumps(record, ensure_ascii=False)
        for record in runtime_records
        if record.get("index", record.get("start", end)) < checkpoint
    ]
    compile_path.write_text("\n".join(compile_lines) + ("\n" if compile_lines else ""))
    runtime_path.write_text("\n".join(runtime_lines) + ("\n" if runtime_lines else ""))
    return checkpoint


def summarize(corpus, start, end, comparisons=None):
    compile_records = [
        json.loads(line)
        for line in (RESULTS / "compile.ndjson").read_text().splitlines()
        if line
    ]
    runtime_records = [
        json.loads(line)
        for line in (RESULTS / "runtime.ndjson").read_text().splitlines()
        if line
    ]
    metadata = {record["index"]: record for record in compile_records}
    status = collections.Counter(record["native_status"] for record in compile_records)
    rust_status = collections.Counter(
        record.get("rust_regexity_status", "not_applicable") for record in compile_records
    )

    measurements = collections.defaultdict(dict)
    timeouts = []
    runtime_failures = []
    shard_driver_failures = []
    for record in runtime_records:
        if record["kind"] == "runtime":
            measurements[(record["index"], record["regime"])][
                record["implementation"]
            ] = record
        elif record["kind"] == "timeout":
            timeouts.append(
                {
                    "index": record["index"],
                    "engine": corpus[record["index"]]["engine"],
                    "expression": corpus[record["index"]]["expression"],
                    "url": corpus[record["index"]]["url"],
                    "timeout_ms": record["timeout_ms"],
                }
            )
        elif record["kind"] == "case_failure":
            runtime_failures.append(
                {
                    "index": record["index"],
                    "engine": corpus[record["index"]]["engine"],
                    "expression": corpus[record["index"]]["expression"],
                    "url": corpus[record["index"]]["url"],
                    "exit_code": record["exit_code"],
                }
            )
        elif record["kind"] == "shard_driver_failure":
            shard_driver_failures.append(record)

    regressions = []
    mismatches = []
    native_slow = []
    for (index, regime), implementations in measurements.items():
        regexity_rust = implementations.get("regexity-rust")
        rust_regex = implementations.get("rust-regex")
        if regexity_rust and rust_regex:
            if regexity_rust["count"] != rust_regex["count"]:
                mismatches.append(
                    {
                        "index": index,
                        "regime": regime,
                        "regexity_count": regexity_rust["count"],
                        "regex_count": rust_regex["count"],
                    }
                )
            ratio = regexity_rust["nanoseconds_per_iteration"] / max(
                1, rust_regex["nanoseconds_per_iteration"]
            )
            if ratio > 1.05:
                regressions.append(
                    {
                        "kind": "model_calibration_failure",
                        "responsible_term": responsible_work_term(regime),
                        "index": index,
                        "regime": regime,
                        "ratio": ratio,
                        "regexity_ns": regexity_rust["nanoseconds_per_iteration"],
                        "regex_ns": rust_regex["nanoseconds_per_iteration"],
                        "expression": metadata[index]["expression"],
                        "url": metadata[index]["url"],
                    }
                )
        native = implementations.get("regexity-native")
        if native and native["bytes"] >= 256:
            native_slow.append(
                {
                    "index": index,
                    "regime": regime,
                    "nanoseconds_per_byte": native["nanoseconds_per_iteration"]
                    / native["bytes"],
                    "nanoseconds": native["nanoseconds_per_iteration"],
                    "engine": metadata[index]["engine"],
                    "expression": metadata[index]["expression"],
                    "url": metadata[index]["url"],
                }
            )

    regressions.sort(key=lambda record: record["ratio"], reverse=True)
    native_slow.sort(key=lambda record: record["nanoseconds_per_byte"], reverse=True)
    summary = {
        "corpus_records": len(corpus),
        "selected_start": start,
        "selected_end": end,
        "selected_records": end - start,
        "processed_compile_records": len(compile_records),
        "native_compile_status": dict(status),
        "rust_regexity_status": dict(rust_status),
        "runtime_timeouts": len(timeouts),
        "runtime_failures": len(runtime_failures),
        "shard_driver_failures": len(shard_driver_failures),
        "rust_answer_mismatches": len(mismatches),
        "rust_performance_regressions_over_5_percent": len(regressions),
    }
    if comparisons is not None:
        summary["comparison_eligibility"] = dict(collections.Counter(
            row["status"] for row in comparisons[start:end]))
        summary["regexity_correctness_required"] = end - start
        summary["comparison_qualification"] = (
            "Compiler evidence only; unsupported comparisons are not measurements or wins. "
            "All resource, native, tool and missing-evidence gaps remain explicit."
        )
    (RESULTS / "summary.json").write_text(
        json.dumps(summary, ensure_ascii=False, indent=2) + "\n"
    )
    (RESULTS / "outliers.json").write_text(
        json.dumps(
            {
                "timeouts": timeouts,
                "runtime_failures": runtime_failures,
                "shard_driver_failures": shard_driver_failures,
                "rust_answer_mismatches": mismatches,
                "rust_performance_regressions": regressions[:500],
                "slowest_native_regimes": native_slow[:500],
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n"
    )
    print(json.dumps(summary, indent=2))


def main():
    global RESULTS
    args = arguments()
    RESULTS = args.results_dir.resolve()
    if args.rust_only:
        os.environ["EXPRESSION_BENCH_RUST_ONLY"] = "1"
    corpus = json.loads(CORPUS.read_text())
    end = min(len(corpus), args.start + (args.limit or len(corpus)))
    comparisons = None
    if getattr(args, "compile_census", None) is not None:
        sys.path.insert(0, str(ROOT / "benches/performance_runs"))
        import expression_comparability
        if not args.compile_census.is_file():
            raise SystemExit("--compile-census must identify an existing complete-index census")
        comparisons = expression_comparability.inventory(args.compile_census)
        if len(comparisons) != len(corpus) or any(
                row["pattern_sha256"] != hashlib.sha256(source["expression"].encode()).hexdigest()
                for row, source in zip(comparisons, corpus, strict=True)):
            raise SystemExit("compile census differs from benchmark corpus")
    RESULTS.mkdir(parents=True, exist_ok=True)
    manifest_path = RESULTS / "provenance.json"
    current = provenance(args, end)
    if args.resume:
        if not manifest_path.exists():
            raise SystemExit(
                "cannot resume results without provenance.json; start a fresh sweep"
            )
        recorded = json.loads(manifest_path.read_text(encoding="utf-8"))
        if recorded != current:
            raise SystemExit("cannot resume sweep after source, corpus, toolchain or flag changes")
    else:
        manifest_path.write_text(
            json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )
    if not args.resume:
        for name in [
            "compile.ndjson",
            "runtime.ndjson",
            "build.log",
            "runner.err",
            "summary.json",
            "outliers.json",
            "comparison_coverage.json",
        ]:
            path = RESULTS / name
            if path.exists():
                path.unlink()
    for name in ["compile.ndjson", "runtime.ndjson", "build.log", "runner.err"]:
        (RESULTS / name).touch()
    if comparisons is not None:
        (RESULTS / "comparison_coverage.json").write_text(
            json.dumps({
                "authorization": expression_comparability.AUTHORIZATION,
                "expressions": comparisons[args.start:end],
                "qualification": "No expression is removed from compilation or correctness coverage.",
            }, sort_keys=True) + "\n", encoding="utf-8",
        )

    next_index = resume_index(args.start, end) if args.resume else args.start
    if args.resume:
        print(f"resuming at expression {next_index} of {end}", flush=True)
    queue = collections.deque(
        (start, min(args.batch_size, end - start))
        for start in range(next_index, end, args.batch_size)
    )
    while queue:
        if provenance(args, end) != current:
            raise SystemExit("sweep source, corpus, toolchain or flags changed before build")
        start, length = queue.popleft()
        code, timed_out = build(
            start, length, args.compile_timeout, RESULTS / "build.log"
        )
        if provenance(args, end) != current:
            raise SystemExit("sweep source, corpus, toolchain or flags changed during build")
        if code != 0:
            if length > 1:
                left = length // 2
                queue.appendleft((start + left, length - left))
                queue.appendleft((start, left))
                continue
            source = corpus[start]
            append_json(
                RESULTS / "compile.ndjson",
                {
                    "kind": "compile",
                    "index": start,
                    "expression": source["expression"],
                    "engine": source["engine"],
                    "url": source["url"],
                    "native_status": "build_timeout" if timed_out else "build_failed",
                    "rust_regexity_status": "unknown",
                },
            )
            continue

        run_binary(
            ["--compile-report"],
            RESULTS / "compile.ndjson",
            RESULTS / "runner.err",
            30,
        )
        shard_timeout = max(30, (length * args.case_timeout_ms * 2) // 1000)
        code, timed_out = run_binary(
            ["--shard", "--timeout-ms", str(args.case_timeout_ms)],
            RESULTS / "runtime.ndjson",
            RESULTS / "runner.err",
            shard_timeout,
        )
        if code != 0 or timed_out:
            append_json(
                RESULTS / "runtime.ndjson",
                {
                    "kind": "shard_driver_failure",
                    "start": start,
                    "length": length,
                    "timed_out": timed_out,
                    "exit_code": code,
                },
            )

    if provenance(args, end) != current:
        raise SystemExit("sweep source, corpus, toolchain or flags changed before summary")
    summarize(corpus, args.start, end, comparisons)


if __name__ == "__main__":
    main()
