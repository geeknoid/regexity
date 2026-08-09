# Temporary expression benchmark

This standalone tool compiles and times the real-world patterns in
`../../expressions.json`. It is intentionally outside the root Cargo workspace
and writes only under `tools/expression-bench/results/`.

Run a smoke sample:

```bash
tools/expression-bench/run.py --limit 16 --batch-size 4
```

Run the complete staged sweep:

```bash
tools/expression-bench/run.py
```

Useful controls:

- `--resume` continues at the first expression whose compile and runtime records
  are not complete. It removes partial records for that expression first, so a
  killed build or case can continue without duplicating measurements.
- `--start N --limit N` selects a corpus range.
- `--batch-size N` controls how many generated matchers share one build.
- `--compile-timeout SECONDS` bounds each build. Failed batches are bisected
  until the responsible expression is isolated.
- `--case-timeout-ms MILLISECONDS` bounds one expression over the complete
  synthetic runtime corpus.
- `EXPRESSION_BENCH_INDEXES=10,42,99 cargo build --release` builds a compact
  runner containing only those corpus indexes for targeted investigation.

Each expression is compiled with the closest Regexity dialect:

| Source engine | Regexity dialect |
|---|---|
| `.NET Regex` | `DotNet` |
| `ECMAScript RegExp`, `Rust regress` | `JavaScript` |
| `Go regexp (RE2)`, Prometheus RE2 | `Go` |
| `Java Pattern`, Kotlin Regex | `Java` |
| `Python re` | `Python` |
| `Rust regex` | `Rust` |
| PCRE-family, Perl, Ruby, Oniguruma, YARA, POSIX, XML Schema | `Pcre` |

The last row is an approximation where Regexity has no exact source dialect.
Rejections are recorded rather than silently retried under a different dialect.
The original corpus also does not record flags supplied outside the pattern
string, so expressions depending on external ignore-whitespace, multiline,
case-insensitive, or similar options are measured with dialect defaults.

If both Regexity's Rust dialect and `regex` 1.12.4 accept a pattern, the runner
generates a separate Rust-dialect Regexity matcher and compares its answers and
runtime with `regex`. Runtime inputs cover empty and pattern-text inputs, ASCII
and Unicode prose, repeated-byte miss/candidate regimes, alternating input, and
sparse/dense occurrences of a literal derived from the pattern.

Outputs:

- `results/compile.ndjson` — dialect acceptance, Rust compatibility, selected
  Regexity strategy, generated size, and compile errors.
- `results/runtime.ndjson` — per-regime timings, counts, progress markers, and
  timeout records.
- `results/summary.json` — aggregate compile/runtime result.
- `results/outliers.json` — timeouts, answer mismatches, Regexity losses over
  5%, and the slowest native-dialect regimes.
- `results/build.log` and `results/runner.err` — diagnostics.

After a complete sweep, merge every expression's outcome and the reviewed
failure classifications back into the corpus:

```bash
tools/expression-bench/analyze.py
```

The analysis pass refuses to update `expressions.json` unless all compile
rejections, compile timeouts, runtime timeouts, process failures, Rust answer
mismatches, and Rust-comparison compile rejections belong to an exhaustive,
non-overlapping classification.

Wall-clock timings are triage data, not final evidence. Suspicious patterns
should be reduced and remeasured with the repository's deterministic
Callgrind tooling before changing production strategy selection.

## B5: reducing a differential performance loss

`reduce.py` shrinks a Rust-compatible pattern and its haystack together to the
smallest pair that still reproduces a measured Regexity-versus-`regex`
instruction loss, so a large real-world outlier becomes a small, permanent
fixture instead of a workload nobody can read. It is a delta-debugging
(`ddmin`) reducer with a performance-preserving oracle: a candidate is only
accepted when both engines still accept the pattern, both still report the
same match count (answer parity), and Regexity still retires at least
`--min-deficit` more Callgrind-counted instructions than `regex` (optionally
also at least `--min-ratio` times as many) across `--repeats` Gungraun runs.

It reuses the repository's own performance tooling rather than a bench-only
matcher path: `build.rs`'s `EXPRESSION_BENCH_AD_HOC_PATTERN` compiles exactly
one candidate through the same compiler entry point every corpus expression
uses; `expression-runner --measure regexity|regex --haystack-file` is both the
cheap answer-parity check and the exact workload
`crates/regexity/benches/command_gungraun.rs` wraps; and
`crates/regexity/benches/gungraun_measure.sh`'s `gungraun_instructions` is the
same Callgrind-counting primitive `regime_matrix.sh` and
`backend_attribution.sh` already use.

The exact command to reduce a real outlier recorded by a sweep (see
`results/outliers.json` for the `index`/`regime` pair of a Rust-compatible
loss):

```bash
tools/expression-bench/reduce.py --index 3839 --regime literal-dense
```

Or start from an arbitrary pattern and haystack directly:

```bash
tools/expression-bench/reduce.py --pattern 'foo[0-9]+bar' --haystack-file seed.txt
```

Useful controls:

- `--min-deficit N` (default 100) is the minimum
  `regexity_instructions - regex_instructions` a candidate must keep to
  survive reduction.
- `--min-ratio X` (default 1.0, disabled) additionally requires
  `regexity_instructions / regex_instructions >= X`.
- `--search-repeats N` (default 1) bounds Gungraun runs per candidate while
  searching; Callgrind counting is deterministic for a fixed binary and
  arguments, so more than one is rarely needed until the final check.
- `--repeats N` (default 3) is the higher-confidence repeat count for the
  final verification pass only, after the pattern and haystack have both
  stopped shrinking.
- `--max-rounds N` (default 6) bounds how many haystack/pattern alternation
  rounds `ddmin` runs before giving up on further shrinking.
- `--output PATH` (default `results/reduced.json`) is where the minimized
  `pattern`, `haystack` and final instruction counts are written as JSON;
  `-` writes to stdout only.

Nothing here is randomized: `ddmin` is deterministic given the same seed and
flags, so a reduction is exactly reproducible.

`reduce.py` only ever handles patterns both Regexity's Rust dialect and the
`regex` crate accept (B5's own "Rust-compatible" precondition); a pattern
either engine rejects fails the reduction predicate immediately rather than
being silently skipped.

Once a reduction stabilizes, promote it into a permanent fixture in
`crates/regexity/benches/reduced_regressions.rs` (see that file's module doc)
and verify the whole fixture set, including the two families already linked
to `regime_matrix.rs`'s own deterministic tier, with:

```bash
crates/regexity/benches/reduced_regressions.sh --gate
```

Reducer-mechanics tests (the `ddmin` algorithm, the deficit/ratio acceptance
arithmetic, the haystack/pattern alternation loop, and CLI argument parsing)
are pure Python and need neither cargo, Gungraun, mutation testing, nor Miri:

```bash
python3 tools/expression-bench/test_reduce.py
```
