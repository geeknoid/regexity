#!/usr/bin/env python3
"""B5: the differential performance loss reducer.

Shrinks a Rust-compatible regex pattern and its haystack together, in
lock-step, to the smallest pair that still shows Regexity retiring at least
`--min-deficit` more Callgrind-counted instructions than the `regex` crate
does on the same workload (optionally also at least `--min-ratio` times as
many), while every candidate along the way keeps exact answer parity between
the two engines (both accept the pattern, and both report the same match
count on the candidate haystack). This is delta debugging (Zeller's `ddmin`)
with a performance-preserving oracle instead of a crash-preserving one.

It deliberately does not implement its own matcher, timer, or instruction
counter. Every measurement goes through the same three pieces of existing
infrastructure the rest of the repository's performance tooling uses:

- `build.rs`'s `EXPRESSION_BENCH_AD_HOC_PATTERN` compiles exactly one
  candidate pattern into `expression-runner`, always under Regexity's Rust
  dialect (see `write_entry` in `build.rs`) -- the same compiler entry point
  every corpus expression goes through, not a bench-only shortcut.
- `expression-runner --measure regexity|regex --haystack-file PATH` (see
  `measure_case` in `src/main.rs`) is the cheap, Gungraun-free answer-parity
  check, and also the exact workload `command_gungraun` wraps for counting.
- `crates/regexity/benches/gungraun_measure.sh`'s `gungraun_instructions`
  shells out to `cargo bench --bench command_gungraun`, the same generic
  Callgrind-command wrapper `regime_matrix.sh` and `backend_attribution.sh`
  use, with `--empty` subtracted to isolate the workload from process
  startup and haystack construction (their own convention, reused exactly).

Two entry points seed a reduction:

    reduce.py --index 3839 --regime literal-dense
    reduce.py --pattern 'foo[0-9]+bar' --haystack-file seed.txt

The first re-derives the exact pattern and haystack `results/outliers.json`
measured for one corpus index/regime pair (via `--dump-seed`, itself built
from the same `haystacks()` generator `run.py`'s runtime sweep uses, so the
seed can never silently diverge from what was actually measured). The second
starts from an arbitrary pattern and haystack, e.g. one already hand-reduced
partway, or a witness pulled from `crates/regexity/benches/regime_matrix.rs`.

Output is a single JSON object on stdout (and, unless `--output -`, written
to `--output`) with the minimized `pattern`, `haystack` (as a Python
`repr`-safe string; non-UTF-8 or unprintable bytes are impossible here since
haystacks are always constructed from `str`), and the final measured
instruction counts. Nothing here is randomized: `ddmin` is a deterministic
fixed-point algorithm over an ordered sequence, so the same seed and the same
flags always produce the same minimized pair.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import TypeVar

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
REGEXITY_CRATE = ROOT / "crates" / "regexity"
GUNGRAUN_MEASURE = REGEXITY_CRATE / "benches" / "gungraun_measure.sh"
RESULTS = HERE / "results"

T = TypeVar("T")


class Invalid(Exception):
    """Raised internally when a candidate fails to build or is rejected.

    `ddmin` only ever needs a bool predicate, but the richer diagnostics are
    worth surfacing at the top level (why the *original* seed was rejected,
    say), so measurement raises this instead of returning a sentinel and the
    predicates below turn it back into `False`.
    """


def cargo_env() -> dict[str, str]:
    """B5's required build settings, isolated from the caller's own env."""
    env = dict(os.environ)
    env["CARGO_INCREMENTAL"] = "0"
    return env


def run(command: Sequence[str], *, cwd: Path, env: dict[str, str] | None = None) -> str:
    result = subprocess.run(
        command,
        cwd=cwd,
        env=env if env is not None else cargo_env(),
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise Invalid(
            f"{' '.join(command)} exited {result.returncode}\n"
            f"stdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result.stdout


def build_ad_hoc(pattern: str) -> Path:
    """Compiles `pattern` as the sole ad hoc entry and returns the binary path.

    Isolated to `tools/expression-bench`'s own standalone target directory
    (its `Cargo.toml` is an empty `[workspace]`), so this never contends with
    the main workspace's own build directory or lock.
    """
    env = cargo_env()
    env["EXPRESSION_BENCH_AD_HOC_PATTERN"] = pattern
    stream = run(
        [
            "cargo",
            "build",
            "-j",
            "2",
            "--release",
            "--bin",
            "expression-runner",
            "--message-format=json",
        ],
        cwd=HERE,
        env=env,
    )
    executable = None
    for line in stream.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        target = message.get("target", {})
        if target.get("name") == "expression-runner" and message.get("executable"):
            executable = message["executable"]
    if executable is None:
        raise Invalid(f"expression-runner binary not found for pattern {pattern!r}")
    return Path(executable)


def build_seed_source(index: int) -> Path:
    """Builds the ordinary corpus binary restricted to one index, for `--dump-seed`."""
    env = cargo_env()
    env["EXPRESSION_BENCH_INDEXES"] = str(index)
    stream = run(
        [
            "cargo",
            "build",
            "-j",
            "2",
            "--release",
            "--bin",
            "expression-runner",
            "--message-format=json",
        ],
        cwd=HERE,
        env=env,
    )
    executable = None
    for line in stream.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        target = message.get("target", {})
        if target.get("name") == "expression-runner" and message.get("executable"):
            executable = message["executable"]
    if executable is None:
        raise Invalid(f"expression-runner binary not found for index {index}")
    return Path(executable)


def dump_seed(index: int, regime: str) -> tuple[str, str]:
    binary = build_seed_source(index)
    stdout = run(
        [str(binary), "--dump-seed", "--case", "0", "--regime", regime],
        cwd=HERE,
    )
    record = json.loads(stdout)
    return record["pattern"], record["haystack"]


def answer_parity(binary: Path, haystack_path: Path) -> tuple[int, int]:
    """Cheap, Gungraun-free match-count check for both engines.

    Raises `Invalid` if either engine rejects the ad hoc pattern (the
    candidate is not "Rust-compatible", B5's own precondition) rather than
    letting a subprocess failure look like a generic build error.
    """
    counts = {}
    for engine in ("regexity", "regex"):
        result = subprocess.run(
            [str(binary), "--measure", engine, "--haystack-file", str(haystack_path)],
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode != 0:
            raise Invalid(f"{engine} rejected the candidate pattern:\n{result.stderr}")
        counts[engine] = int(result.stdout.strip())
    return counts["regexity"], counts["regex"]


def gungraun_instructions(binary: Path, *args: str) -> int:
    """Python wrapper around `gungraun_measure.sh`'s `gungraun_instructions`.

    Sources the exact same shell function `regime_matrix.sh` and
    `backend_attribution.sh` use, run from `crates/regexity` (where
    `command_gungraun`'s `cargo bench` target lives), so a change to how
    Gungraun is invoked only ever needs to happen in one place.
    """
    script = f'source "{GUNGRAUN_MEASURE}" && gungraun_instructions "$@"'
    result = subprocess.run(
        ["bash", "-c", script, "bash", str(binary), *args],
        cwd=REGEXITY_CRATE,
        env=cargo_env(),
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise Invalid(f"gungraun_instructions failed:\n{result.stdout}\n{result.stderr}")
    return int(result.stdout.strip())


def workload_instructions(binary: Path, haystack_path: Path, engine: str, repeats: int) -> int:
    """`--empty`-subtracted instruction count for one engine, repeated for stability.

    Callgrind counting is deterministic for a fixed binary and arguments, so
    every repeat is expected to agree exactly; a disagreement almost always
    means the candidate haystack path or binary changed underneath the call,
    which is a bug in the caller, not measurement noise. Reports the minimum
    across repeats defensively rather than trusting the first one blindly.
    """
    values = []
    for _ in range(max(1, repeats)):
        base = gungraun_instructions(
            binary, "--measure", engine, "--haystack-file", str(haystack_path), "--empty"
        )
        total = gungraun_instructions(
            binary, "--measure", engine, "--haystack-file", str(haystack_path)
        )
        values.append(total - base)
    if len(set(values)) != 1:
        print(
            f"warning: {engine} instruction count was not stable across {repeats} "
            f"repeats: {values}; using the minimum",
            file=sys.stderr,
        )
    return min(values)


def evaluate(
    binary: Path,
    haystack: str,
    *,
    min_deficit: int,
    min_ratio: float,
    repeats: int,
    scratch: Path,
) -> dict:
    """The reduction predicate's full diagnostic result for one candidate.

    A candidate is accepted only when all three of B5's requirements hold at
    once: both engines accept the pattern and agree on the match count
    (semantic answer parity), and the instruction deficit -- and, if
    `min_ratio` is above 1.0, the ratio -- meets the configured floor.
    """
    scratch.write_text(haystack)
    regexity_count, regex_count = answer_parity(binary, scratch)
    if regexity_count != regex_count:
        raise Invalid(
            f"answer parity broken: regexity counted {regexity_count}, "
            f"regex counted {regex_count}"
        )
    regexity_instructions = workload_instructions(binary, scratch, "regexity", repeats)
    regex_instructions = workload_instructions(binary, scratch, "regex", repeats)
    deficit = regexity_instructions - regex_instructions
    ratio = (
        regexity_instructions / regex_instructions
        if regex_instructions > 0
        else float("inf")
    )
    ok = deficit >= min_deficit and (min_ratio <= 1.0 or ratio >= min_ratio)
    return {
        "ok": ok,
        "regexity_count": regexity_count,
        "regex_count": regex_count,
        "regexity_instructions": regexity_instructions,
        "regex_instructions": regex_instructions,
        "deficit": deficit,
        "ratio": ratio,
    }


def ddmin(sequence: Sequence[T], test: Callable[[Sequence[T]], bool]) -> list[T]:
    """Zeller's delta-debugging minimization, generic over any sequence.

    Returns a 1-minimal subsequence (removing any single further element
    fails `test`) of `sequence` that still satisfies `test`. `test` receives
    plain Python lists (or strings, for `str` input) rather than the original
    sequence type, so callers reassemble whatever representation (bytes,
    joined `str`) their predicate actually needs.
    """
    sequence = list(sequence)
    granularity = 2
    while len(sequence) >= 2:
        chunk_size = max(1, len(sequence) // granularity)
        chunks = [
            sequence[start : start + chunk_size]
            for start in range(0, len(sequence), chunk_size)
        ]
        reduced = False
        for skip in range(len(chunks)):
            candidate = [item for index, chunk in enumerate(chunks) if index != skip for item in chunk]
            if candidate and test(candidate):
                sequence = candidate
                granularity = max(granularity - 1, 2)
                reduced = True
                break
        if not reduced:
            for chunk in chunks:
                if chunk != sequence and test(chunk):
                    sequence = chunk
                    granularity = 2
                    reduced = True
                    break
        if not reduced:
            if granularity >= len(sequence):
                break
            granularity = min(granularity * 2, len(sequence))
    return sequence


def reduce_pair(
    pattern: str,
    haystack: str,
    *,
    min_deficit: int,
    min_ratio: float,
    search_repeats: int,
    final_repeats: int,
    max_rounds: int,
    scratch: Path,
) -> dict:
    build_cache: dict[str, Path] = {}

    def binary_for(candidate_pattern: str) -> Path:
        cached = build_cache.get(candidate_pattern)
        if cached is None:
            cached = build_ad_hoc(candidate_pattern)
            build_cache.clear()  # only ever need the most recent pattern's binary
            build_cache[candidate_pattern] = cached
        return cached

    def full_predicate(candidate_pattern: str, candidate_haystack: str) -> bool:
        try:
            binary = binary_for(candidate_pattern)
            return evaluate(
                binary,
                candidate_haystack,
                min_deficit=min_deficit,
                min_ratio=min_ratio,
                repeats=search_repeats,
                scratch=scratch,
            )["ok"]
        except Invalid:
            return False

    seed_ok = full_predicate(pattern, haystack)
    if not seed_ok:
        raise Invalid(
            "the seed pattern/haystack pair does not itself satisfy the "
            "reduction predicate (answer parity and/or the configured "
            "minimum deficit/ratio) -- nothing to reduce"
        )

    for _ in range(max_rounds):
        changed = False

        new_haystack = "".join(
            ddmin(
                list(haystack),
                lambda candidate: full_predicate(pattern, "".join(candidate)),
            )
        )
        if new_haystack != haystack:
            haystack = new_haystack
            changed = True

        new_pattern = "".join(
            ddmin(
                list(pattern),
                lambda candidate: full_predicate("".join(candidate), haystack),
            )
        )
        if new_pattern != pattern:
            pattern = new_pattern
            changed = True

        if not changed:
            break

    binary = binary_for(pattern)
    final = evaluate(
        binary,
        haystack,
        min_deficit=min_deficit,
        min_ratio=min_ratio,
        repeats=final_repeats,
        scratch=scratch,
    )
    if not final["ok"]:
        raise Invalid(
            "the minimized candidate no longer satisfies the predicate under "
            "the final, higher-repeat verification pass -- this indicates "
            "measurement instability rather than a real reduction; rerun "
            "with a larger --repeats or a looser --min-deficit"
        )
    return {"pattern": pattern, "haystack": haystack, **final}


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    seed = parser.add_mutually_exclusive_group(required=True)
    seed.add_argument(
        "--index", type=int, help="expressions.json index to seed the reduction from"
    )
    seed.add_argument("--pattern", type=str, help="pattern text to seed the reduction from")
    parser.add_argument(
        "--regime",
        type=str,
        help="haystack regime name (see haystacks() in src/main.rs); required with --index",
    )
    haystack_source = parser.add_mutually_exclusive_group()
    haystack_source.add_argument(
        "--haystack", type=str, help="inline haystack text; required with --pattern"
    )
    haystack_source.add_argument(
        "--haystack-file", type=Path, help="path to a file containing the haystack text"
    )
    parser.add_argument(
        "--min-deficit",
        type=int,
        default=100,
        help="minimum regexity_instructions - regex_instructions required to "
        "keep a candidate (default: 100)",
    )
    parser.add_argument(
        "--min-ratio",
        type=float,
        default=1.0,
        help="minimum regexity_instructions / regex_instructions required to "
        "keep a candidate; 1.0 disables this check (default: 1.0)",
    )
    parser.add_argument(
        "--search-repeats",
        type=int,
        default=1,
        help="Gungraun repeats per candidate while searching (default: 1)",
    )
    parser.add_argument(
        "--repeats",
        type=int,
        default=3,
        help="Gungraun repeats for the final verification pass (default: 3)",
    )
    parser.add_argument(
        "--max-rounds",
        type=int,
        default=6,
        help="maximum haystack/pattern alternation rounds (default: 6)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=RESULTS / "reduced.json",
        help="where to write the minimized pair as JSON; '-' for stdout only",
    )
    args = parser.parse_args(argv)
    if args.index is not None and not args.regime:
        parser.error("--regime is required with --index")
    if args.pattern is not None and args.haystack is None and args.haystack_file is None:
        parser.error("--haystack or --haystack-file is required with --pattern")
    return args


def main(argv: Sequence[str] | None = None) -> int:
    args = parse_args(argv)
    RESULTS.mkdir(parents=True, exist_ok=True)
    scratch = RESULTS / "reduce_scratch_haystack.txt"

    if args.index is not None:
        pattern, haystack = dump_seed(args.index, args.regime)
    else:
        pattern = args.pattern
        haystack = args.haystack if args.haystack is not None else args.haystack_file.read_text()

    try:
        result = reduce_pair(
            pattern,
            haystack,
            min_deficit=args.min_deficit,
            min_ratio=args.min_ratio,
            search_repeats=args.search_repeats,
            final_repeats=args.repeats,
            max_rounds=args.max_rounds,
            scratch=scratch,
        )
    except Invalid as error:
        print(f"reduction failed: {error}", file=sys.stderr)
        return 1
    finally:
        scratch.unlink(missing_ok=True)

    payload = json.dumps(result, indent=2, sort_keys=True)
    if str(args.output) != "-":
        args.output.write_text(payload + "\n")
    print(payload)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
