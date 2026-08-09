# `regexity_benches`

Standalone benchmark and attribution suite for `regexity`, kept out of the published `regexity` crate so workspace builds and downstream dependents do not pull in benchmark-only dependencies (`criterion`, `gungraun`, `metabench`).

## Layout

- `benches/*.rs` — 22 microbenchmark, stress, codegen, and planner-attribution targets.
- `benches/expressions/` — 615 per-expression benchmark targets (plus `haystacks.rs` and `support.rs`) for isolated Callgrind measurement.
- `benches/support/` — helpers shared across multiple benchmarks (`attribution_benchmark.rs`, `benchmark_case.rs`, `gungraun_config.rs`, `instruction_label.rs`).
- `benches/<bench>/` — benchmark-specific suites, fixtures, and corpora (`codegen/`, `features/`, `literal_set/`, `matcher_loss_families/`, `sherlock/`, `stress/`).
- `tests/contracts.rs` — correctness and CLI contract tests (`benchmark_cli`, `expressions`, `matcher_loss_families`, `sherlock_counts`).
- `tests/{class_run_attribution,count_attribution,feature_counts,pike_attribution}.rs` — separate test binaries because each includes a `metabench::main!` harness (which defines a `#[global_allocator]`).
- `tests/compiler_code_size.rs` — generated source-size regression checks (requires `--features codegen`).

## Running

```sh
# Run a specific Criterion / Gungraun benchmark
cargo bench -p regexity_benches --bench sherlock

# Run codegen benchmarks (opt-in feature)
cargo bench -p regexity_benches --features codegen --bench codegen

# Run benchmark contract tests
cargo test -p regexity_benches --test contracts
```

Baseline recording and comparison across all targets is driven by `scripts/baseline.rs` at the workspace root.
