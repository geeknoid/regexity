#!/usr/bin/env python3
"""Record and benchmark each parity-matched losing corpus expression/regime."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from inventory import REGIMES

HERE = Path(__file__).resolve().parent
FIXTURES = HERE / "loss_cases.tsv"
RUNNER = HERE / "target/release/expression-runner"


def losses(runtime_path, expected_accepted=None):
    measurements = {}
    completed = set()
    timed_out = set()
    witnesses = {}
    with runtime_path.open(encoding="utf-8") as stream:
        for line in stream:
            record = json.loads(line)
            if record.get("kind") == "case_end":
                completed.add(record["index"])
            elif record.get("kind") == "timeout":
                timed_out.add(record["index"])
            elif record.get("kind") in ("case_failure", "shard_driver_failure"):
                raise ValueError(f"incomplete runtime sweep: {record}")
            if record.get("kind") != "runtime" or record.get("implementation") not in (
                "regexity-rust",
                "rust-regex",
            ):
                continue
            key = (record["index"], record["regime"])
            pair = measurements.setdefault(key, {})
            if record["implementation"] in pair:
                raise ValueError(f"duplicate measurement at {key}/{record['implementation']}")
            pair[record["implementation"]] = record
    if completed & timed_out:
        raise ValueError(f"conflicting terminal records: {completed & timed_out}")
    if expected_accepted is not None and len(completed | timed_out) != expected_accepted:
        raise ValueError(
            f"incomplete runtime sweep: {len(completed | timed_out)} terminal cases "
            f"for {expected_accepted} accepted patterns"
        )
    regimes_by_index = {}
    for index, regime in measurements:
        regimes_by_index.setdefault(index, set()).add(regime)
    for index in completed:
        found = regimes_by_index.get(index, set())
        if found != set(REGIMES):
            raise ValueError(f"incomplete regimes at expression {index}: {found}")
    for key, pair in measurements.items():
        if key[0] in timed_out:
            continue
        if key[0] not in completed:
            raise ValueError(f"incomplete case at {key}")
        if set(pair) != {"regexity-rust", "rust-regex"}:
            raise ValueError(f"missing comparison at {key}")
        ours, reference = pair["regexity-rust"], pair["rust-regex"]
        if ours["count"] != reference["count"]:
            raise ValueError(f"answer mismatch at expression {key[0]}/{key[1]}")
        delta = ours["nanoseconds_per_iteration"] - reference["nanoseconds_per_iteration"]
        if delta > 0:
            witnesses[key] = delta
    return witnesses


def refresh(runtime_path, fixture_path):
    summary_path = runtime_path.with_name("summary.json")
    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    if summary["processed_compile_records"] != summary["selected_records"]:
        raise ValueError(f"incomplete compile sweep in {summary_path}")
    witnesses = losses(
        runtime_path, summary["rust_regexity_status"].get("accepted", 0)
    )
    if not witnesses:
        raise ValueError(f"no comparable losses in {runtime_path}")
    fixture_path.write_text(
        "index\tregime\n"
        + "".join(
            f"{index}\t{regime}\n" for index, regime in sorted(witnesses)
        ),
        encoding="utf-8",
    )
    print(
        f"recorded {len(witnesses)} losing expression/regime pairs "
        f"across {len({index for index, _ in witnesses})} expressions"
    )


def fixtures(fixture_path):
    lines = fixture_path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0] != "index\tregime":
        raise ValueError(f"invalid header in {fixture_path}")
    cases = []
    for line in lines[1:]:
        index, regime = line.split("\t")
        cases.append((int(index), regime))
    if len(set(cases)) != len(cases):
        raise ValueError(f"duplicate expression/regime in {fixture_path}")
    return cases


def build(indexes):
    env = os.environ.copy()
    env["EXPRESSION_BENCH_INDEXES"] = ",".join(map(str, indexes))
    command = [
        "cargo",
        "build",
        "--release",
        "--manifest-path",
        str(HERE / "Cargo.toml"),
        "--bin",
        "expression-runner",
    ]
    subprocess.run(command, env=env, check=True)


def invoke(binary, engine, local, regime, mode, answer=False):
    args = [
        str(binary),
        "--measure",
        engine,
        "--operation",
        "count",
        "--case",
        str(local),
        "--regime",
        regime,
    ]
    if answer:
        args.append("--answer")
    else:
        args.extend(("--mode", mode))
    return args


def instructions(args, timeout, destination):
    subprocess.run(
        [
            "valgrind",
            "--quiet",
            "--tool=callgrind",
            "--error-exitcode=99",
            f"--callgrind-out-file={destination}",
            *args,
        ],
        stdout=subprocess.DEVNULL,
        check=True,
        timeout=timeout,
    )
    for line in destination.read_text(encoding="utf-8").splitlines():
        if line.startswith("summary: "):
            return int(line.split()[1])
    raise ValueError(f"Callgrind produced no instruction summary: {destination}")


def benchmark(cases, batch_size, timeout, output):
    if batch_size < 1 or timeout <= 0:
        raise ValueError("batch size and timeout must be positive")
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("w", encoding="utf-8") as table:
        table.write("index\tregime\tregexity_instructions\tregex_instructions\tdeficit\n")
        for start in range(0, len(cases), batch_size):
            batch = cases[start : start + batch_size]
            indexes = list(dict.fromkeys(index for index, _ in batch))
            build(indexes)
            locals_by_index = {index: local for local, index in enumerate(indexes)}
            with tempfile.TemporaryDirectory() as directory:
                profile = Path(directory) / "callgrind.out"
                for index, regime in batch:
                    local = locals_by_index[index]
                    ours = subprocess.check_output(
                        invoke(RUNNER, "regexity", local, regime, "run", answer=True),
                        text=True,
                        timeout=timeout,
                    )
                    reference = subprocess.check_output(
                        invoke(RUNNER, "regex", local, regime, "run", answer=True),
                        text=True,
                        timeout=timeout,
                    )
                    if ours != reference:
                        raise ValueError(f"answer mismatch at expression {index}/{regime}")
                    totals = {}
                    for engine in ("regexity", "regex"):
                        run = instructions(
                            invoke(RUNNER, engine, local, regime, "run"), timeout, profile
                        )
                        empty = instructions(
                            invoke(RUNNER, engine, local, regime, "empty"), timeout, profile
                        )
                        totals[engine] = run - empty
                        if totals[engine] < 0:
                            raise ValueError(f"negative net count at {index}/{regime}/{engine}")
                    table.write(
                        f"{index}\t{regime}\t{totals['regexity']}\t{totals['regex']}"
                        f"\t{totals['regexity'] - totals['regex']}\n"
                    )
                    table.flush()
    print(f"wrote {len(cases)} benchmarks to {output}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--refresh", type=Path, metavar="RUNTIME_NDJSON")
    parser.add_argument("--fixture", type=Path, default=FIXTURES)
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--start", type=int, default=0, help="fixture offset")
    parser.add_argument("--limit", type=int, help="number of expressions")
    parser.add_argument("--batch-size", type=int, default=16)
    parser.add_argument("--timeout-seconds", type=int, default=300)
    parser.add_argument("--output", type=Path, default=HERE / "results/loss_matrix.tsv")
    args = parser.parse_args()
    if args.refresh is not None:
        refresh(args.refresh, args.fixture)
        return
    cases = fixtures(args.fixture)
    if args.start < 0 or args.limit is not None and args.limit < 0:
        parser.error("start and limit must be non-negative")
    selected = cases[args.start : None if args.limit is None else args.start + args.limit]
    if args.list:
        print("index\tregime")
        for index, regime in selected:
            print(f"{index}\t{regime}")
        return
    if not selected:
        parser.error("selected range contains no benchmarks")
    benchmark(selected, args.batch_size, args.timeout_seconds, args.output)


if __name__ == "__main__":
    main()
