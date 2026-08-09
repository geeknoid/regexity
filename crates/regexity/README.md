# regexity

Compile static regular expressions into dedicated Rust matchers at build time.
See the [crate documentation](https://docs.rs/regexity) for the full guide.
Licensed under the [MIT license](../../LICENSE).

## Rust version and release packages

The minimum supported Rust version is 1.95.
The repository pins Rust 1.95.0, including Clippy and rustfmt, in `rust-toolchain.toml`.
Both Rust scripts use that compiler through `rust-script`.

The published crates contain their source and README.
The runtime crate also includes the design guide, a basic example, and the optional RE2 shim.
The runtime and compiler share their matcher kernels and Unicode rules through `regexity_core`.
The full tests, benchmark sources, and corpus inputs stay in the Git repository.
Run the basic example with:

```bash
cargo run -p regexity --example basic
```

## Tests

Ordinary runtime and public-API regressions live in `tests/`.
The root files select focused suites. Their subdirectories contain related cases.
Suite names start with `api_`, `syntax_`, `semantics_`, `engine_`, `scan_`,
`count_`, `compiler_`, `corpus_`, or `benchmark_` to identify their purpose.
Allocator, generated-type lint, and self-reexecution tests keep separate binaries.
From the repository root, run them with:

```bash
cargo test -p regexity --tests
```

For a focused change, select one test target:

```bash
cargo test -p regexity --test engine dfa::byte_end_of_input
```

The generated source-size suite lives in `crates/regexity_benches/` and requires the `codegen` feature:

```bash
cargo test -p regexity_benches --features codegen --test compiler_code_size
```

The invocation-origin cases use the linked PCRE2 reference library.
The Python boundary cases use fixed byte-offset expectations for Python 3.12.
Neither suite requires a reference interpreter or `pcre2test` executable.
Two ignored tests separately audit conditional-pattern snapshots against live
Python 3.12 and PCRE2 installations.

Compiler tests stay in `crates/regexity_macros_impl/`.
The generated comparison suite lives in `crates/regexity_differential_tests/`.
It compares the macro frontend, builder frontend, and reference engine.
Tests that depend on its generated corpus or comparison helpers stay there.
Run that suite separately:

```bash
cargo test -p regexity_differential_tests
```

Random-pattern generation, randomized inputs, and external reference engines
stay in `crates/regexity_fuzz_tests/`. That suite also owns its watchdog and
growth checks. Run it separately:

```bash
cargo test -p regexity_fuzz_tests
```

See [the fuzzing guide](../regexity_fuzz_tests/README.md) for seeds, pool sizes,
resource limits, and longer runs.
Ordinary runtime tests do not build either generated comparison pool.

The differential suite also compiles matchers and sets from files that its
build script writes. It tests both frontends in one crate, not the builder
without the `macros` feature.

`regexity_nostd_tests` tests matchers without the Rust standard library.
Run its commands separately so workspace builds do not combine their features:

```bash
cargo build -p regexity_nostd_tests
cargo test -p regexity_nostd_tests
```

The plain `build` command checks the `no_std` library without a standard test harness.
Keep these configuration checks separate from `cargo test --workspace`.

## Benchmark runners

The `performance` target includes 45 fixed corpus workloads in `benches/corpus/`.
Their Rust definitions and effective input files are checked in.
There is no corpus download, import, or Rust generation step.
The corresponding answer checks live in `tests/benchmark_contracts/corpus_parity.rs`.

PCRE2 comparisons use a vendored library.
For optional RE2 comparisons, enable `bench-re2` and provide the system RE2/Abseil development libraries:

```bash
cargo bench -p regexity --features bench-re2 --bench performance -- --criterion
```

The feature compiles only the native C++ shim. It does not generate Rust or download corpus data.
If the headers are unavailable, the benchmarks report RE2 as unsupported.
The performance-report script enables this optional comparison automatically.
See `benches/corpus/PROVENANCE.md` for the input sources and licensing notes.

The standalone benchmark crate `crates/regexity_benches/` holds the `reverse_plans`, `stress`, `operation_attribution`, and other micro/attribution targets, which use metabench to select their measurement engine.
The target names describe the workloads, not the measurement engines.
Select `--gungraun` for instruction measurements or `--criterion` for wall-clock measurements.

```bash
cargo bench -p regexity_benches --bench reverse_plans -- --gungraun
cargo bench -p regexity_benches --bench stress -- --criterion
```

The command adapter keeps native Gungraun binary measurements for external programs.
Its metabench entry point does not measure command construction instead of the external program.
Criterion measures command completion time. It does not measure allocations inside the external program.
The `batch_economics --emit-native` generator also writes metabench benchmark harnesses.
Generated harnesses need `criterion`, `gungraun`, `metabench`, `regex`, and `regexity` dependencies.

## Benchmark names and comparisons

Runtime cases that use Rust-style expressions have a `regex` counterpart in the same binary.
The counterpart has the same complete case name with `_competitive` added.
Names identify the operation, expression or scenario, input size, and forced backend where these apply.
Different expressions, input sizes, operations, dialect semantics, and forced backends remain separate.
Identical measurements appear only once.

The `regex` crate has no streaming API.
Competitive streaming cases use a buffered version of the same job and input.
Compiler work and external commands do not have runtime competitors.

## Performance baselines

Run the baseline manager from the repository root.
It requires `rust-script`, Valgrind, and the matching `gungraun-runner`.
Install the script interpreter with `cargo install rust-script --version 0.36.0 --locked`.

```bash
scripts/baseline.rs list
scripts/baseline.rs record initial
scripts/baseline.rs promote initial
scripts/baseline.rs record candidate
scripts/baseline.rs compare candidate
```

The configuration lives in `perf_baselines/config.json`.
The default measurements are instruction counts and allocations.
The manager discovers Cargo targets and enables their required features.
It builds with two jobs and uses the locked, cached dependencies.
The configuration excludes `batch_economics` and `command_profile` because they
are a generator and an external-command adapter, not standalone measurement suites.

Candidate data lives in the ignored `perf_baselines/runs/` directory.
Approved data lives in `perf_baselines/snapshots/`.
Check in approved snapshots and `perf_baselines/current.json` together.
The index selects a baseline for each compiler, dependency, CPU, and build configuration.
Raw engine artifacts remain in metabench's build-output directories.
The saved JSON measurements do not depend on those artifacts.

Use `record NAME --resume` to continue a stopped capture without replacing completed results.
The source, configuration, and tools must remain unchanged.
For a targeted comparison, use `record NAME --bench literal_set`.
Then use `compare AFTER --baseline BEFORE` to compare two complete candidates.
Targeted captures cannot replace an approved full-suite baseline.

Comparisons report missing cases, changed metrics, and changed benchmark inputs.
Instruction increases over one percent fail by default.
Any increase in allocations or allocated bytes fails by default, including zero-to-one changes.
Competitive ratios are reported separately and cannot hide absolute regressions.
Use `promote NAME --accept-regressions` only after reviewing reported regressions
or workload changes. Approved snapshots cannot be overwritten.

## Expression benchmarks

`crates/regexity_benches/benches/expressions/` contains 615 Cargo targets for all 16,728 distinct patterns.
The Rust files contain the fixed expressions and benchmark definitions.
Each entry retains its original index, expression, engine, and source URL.
Each target contains at most 32 patterns.
The groups separate source dialects and similar pattern structures.
There is no source JSON, helper crate, or regeneration command.

Every accepted pattern uses metabench to count matches on 13 synthetic inputs.
The comparisons use Regexity with the source dialect,
Regexity with the Rust dialect, and Rust `regex`, when each implementation accepts
the pattern. Pattern-derived identifiers connect results to corpus entries.
When the original and Rust dialects emit identical matcher code, the suite measures that code only once under its Rust name.
The original dialect declaration remains available to the bounded probes.
Reference case names add `_competitive` to the Rust measurement name.
The benchmark declarations in `crates/regexity_benches/Cargo.toml` list the targets.

From the repository root, run one group with Criterion:

```bash
cargo bench -p regexity_benches --bench expressions_rust_literal_ascii_000 -- --criterion
```

To measure instruction counts, select Gungraun instead:

```bash
cargo bench -p regexity_benches --bench expressions_rust_literal_ascii_000 -- --gungraun
```

Metabench also supports its allocation and hardware-counter selectors.
Each enabled Regexity comparison calls the normal `regexity::regex!` macro.
Cargo rebuilds its matcher with the current compiler implementation.
The source files do not contain frozen matcher implementations.
Normal library builds do not compile these benchmarks.

To record allocations without wall-clock sampling, use:

```bash
cargo bench -p regexity_benches --bench expressions_rust_literal_ascii_000 -- \
  --allocations --criterion-arg=--test
```

With metabench 0.1.1, do not combine `--allocations` with a workload name supplied
through `--criterion-arg`. Metabench adds its own workload name.
Criterion rejects the duplicate names.

To export a group's source metadata and comparison availability, use its inventory command:

```bash
cargo bench -p regexity_benches --bench expressions_rust_literal_ascii_000 -- --expression-inventory
```

Comparisons rejected during conversion retain their reasons with status `not-compiled`.
These records describe fixed exclusions, not fresh compiler results.
Compiler support changes do not automatically add excluded comparisons.
An excluded comparison needs a normal source edit to enable its benchmark.
Enabled Regexity comparisons must compile successfully on each rebuild.
A group without an enabled implementation prints its inventory instead of measurement results.

Before measurement, each input runs once in a separate process with a two-second
timeout. A timeout or Rust count mismatch fails the run and names the expression.
This preparation stays outside the measured workload. To change the timeout,
set `REGEXITY_EXPRESSION_PROBE_TIMEOUT_MS` to a positive number of milliseconds.
The measurement process warms its search caches before recording results.
Every measured invocation must return the prepared match count.

The inputs include empty text, pattern text, ASCII and Unicode prose, repeated
characters, alternating text, and sparse or dense guessed literals. They do not
guarantee a match. The corpus does not store original inputs or external flags.
Unmapped source engines use a PCRE approximation.

Do not build every expression target for a small optimization. Compiling all 615
targets creates substantial build output.

The former top-level benchmark archives, standalone tools, and original corpus
file are retired. Historical measurements are not current benchmark results.
