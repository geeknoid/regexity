// The mutation-killing core: the corpus that `cargo mutants` runs against under
// `REGEXITY_MUTANTS`. It is deliberately DECOUPLED from `specs.rs` and kept empty.
// Aliasing the full `specs.rs` suite here was rejected: the per-mutant rebuild cost
// of compiling even the curated specs is high, and a ground-truth run (empty core,
// full workspace tests) showed every remaining survivor is either (a) an
// optimization-invariant codegen/parser mutant that no behavioural spec can
// distinguish, or (b) killed directly by a unit test in the mutated crate. So all
// kills live in targeted unit tests next to the code they cover —
//   * `crates/regexity_macros_impl/src/emit.rs`   (`mod helper_tests`: exact emitted
//     TokenStream for every loop/range/first-set codegen heuristic),
//   * `crates/regexity_macros_impl/src/parser_tests.rs` (exact parsed tree shapes),
//   * `crates/regexity/src/helpers/*.rs`          (pure runtime helpers),
// plus the workspace differential/oracle corpus in `regexity_tests` (built only in
// normal, non-`REGEXITY_MUTANTS` runs). To kill a new survivor, add a unit test in
// the mutated crate (preferred, keeps the per-mutant rebuild cheap) rather than a
// spec here.
//
// ---------------------------------------------------------------------------
// Known-equivalent survivors
// ---------------------------------------------------------------------------
// The mutants below are *equivalent*: they cannot change observable behaviour for
// any reachable input, so no test (here or anywhere) can kill them. They are
// documented rather than suppressed. Verified by analysis + scoped `cargo mutants`
// runs; line numbers are approximate and may drift.
//
// ---------------------------------------------------------------------------
// Known-equivalent survivors
// ---------------------------------------------------------------------------
// The mutants below are *equivalent*: they cannot change observable behaviour for
// any reachable input, so no test (here or anywhere) can kill them. They are
// documented rather than suppressed. Verified by analysis + scoped `cargo mutants`
// runs; line numbers are approximate and may drift.
//
// Defensive / unreachable guards (the mutated branch is never taken):
//   * captures.rs `Groups::push` — the inline-spill arm (guard `*len <
//     INLINE_GROUPS` -> true/false; `<` -> ==/>/<=). `Groups::with_capacity`
//     sends any pattern with > INLINE_GROUPS (8) slots straight to `Heap`, so an
//     `Inline` value never receives a 9th push and the spill branch is dead.
//   * captures.rs `Groups::with_capacity` (`<=` -> `>`) — inline-vs-heap is a
//     storage choice only; both produce identical capture spans.
//   * search.rs `count_matches` (`at > n` -> ==/>=) — `at` is a match end,
//     always <= haystack length, so the end-of-input guard never fires (a
//     trailing empty match is already suppressed by the `last_end`
//     bookkeeping). The shared `Cursor` has no such guard; `count_matches`
//     keeps one because dropping it moved the icount baseline.
//
// Performance fast-paths whose fallback is behaviourally identical:
//   * simd.rs `CiSubstring::find_scalar` (`-` -> `+`) — extends the scan range
//     past the last valid start, but `matches_at` bounds-checks (`s + nl <=
//     hay.len()`), so the extra positions can never match.
//   * simd.rs `CiTeddy::find` (delete the `Backend::Avx2` arm) — drops to
//     `find_scalar`, which is the behavioural oracle for the SIMD path: identical
//     results, only slower.
//   * literal.rs `scan_to` (delete the `[a]`/`[a,b]`/`[a,b,c]` memchr arms) —
//     each falls through to `hay.iter().position(|x| stops.contains(x))`, which
//     finds the same first stop byte.
//   * literal.rs `Prefilter::find` / `LiteralSet::find` (`>` -> `>=`) — at
//     `from == len` the search runs over an empty slice and returns `None`,
//     exactly what the guard returns.
//   * search.rs `run_forward` (`bytes[start] < 0x80` -> ==/<=/>) — an ASCII
//     fast-path; at a char boundary the byte is ASCII or a lead byte, and
//     `decode_char` yields the same step, so the branch choice never changes
//     advancement.
//
// Unobservable API / not compiled under the tested feature set:
//   * captures.rs `Captures::is_empty` (-> false) — a `Captures` is only built
//     from a successful match, so it always has >= 1 group and `is_empty()` is
//     already always `false`.
//   * once.rs `OnceLock::get_or_init` — `once` is `#[cfg(not(feature = "std"))]`;
//     under the default `std` build it is not compiled, so cargo-mutants reports
//     a phantom "missed" for code that never enters the binary.

pub static MUTATION_CORE: &[Spec] = &[];
// Decoupled from `specs.rs` and intentionally empty: every mutant is killed by a
// unit test in the mutated crate (see the header). Add unit tests, not specs here.
