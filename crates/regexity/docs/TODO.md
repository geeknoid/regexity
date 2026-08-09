# TODO

Outstanding work on `regexity`. This file answers exactly one question: what is
still worth doing to this codebase? Work that is finished and work that was
considered and rejected are both **deleted** — they live in the git history, and
if a rejection needs to be remembered it belongs in
[DESIGN.md](DESIGN.md), not here. Everything below is actionable.

## Contents

### Conformance

- [CON2](#con2) — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

### Competitive feature gaps

- [CFG1](#cfg1) — Add one-pass multi-pattern match iteration with pattern IDs and spans

### Features

- [F1](#f1) — An API that reports a pattern's performance characteristics
- [F2](#f2) — Add a bounded lazy DFA as one independently selected backend
- [F3](#f3) — Guarantee an independent specialized backend with a strict competitive advantage

### Benchmarks

- [B1](#b1) — Compare Regexity with PCRE2/JIT and RE2 on the benchmark corpus
- [B2](#b2) — Bring every corpus workload to a 15% instruction advantage
- [B5](#b5) — Minimize every newly discovered differential performance loss
- [B7](#b7) — Gate the expressions corpus against competitive and complexity cliffs
- [B8](#b8) — Calibrate every portfolio boundary over a geometric regime matrix
- [B9](#b9) — Attribute the generated-code advantage against equivalent data-driven engines

### Testing

- [T1](#t1) — Force every eligible backend through the differential oracle
- [T2](#t2) — Check geometric runtime growth for every fallback family

### Maintainability

- [M1](#m1) — Re-evaluate the crate boundaries for downstream performance and convenience

## Conformance

<a id="con2"></a>
### CON2 — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

**Area:** `crates/regexity_fuzz_tests`, `crates/regexity_macros_impl` (`Dialect::Rust`) · **Priority:** High · **Effort:** Large
**Guideline:** [`regex_automata::MatchKind::LeftmostFirst`](https://docs.rs/regex-automata/latest/regex_automata/enum.MatchKind.html#variant.LeftmostFirst) (must), [`regex` crate §Unicode](https://docs.rs/regex/latest/regex/#unicode) and [§Syntax](https://docs.rs/regex/latest/regex/#syntax) (must) · **Confidence:** Medium
**Scope:** not assessed — no enumeration of the axes exists, so the occurrence count is unknown

`Dialect::Rust` exists to *be* the `regex` crate: `regexity_fuzz_tests` declares its
oracle as `Oracle::InProcess("regex")` on the grounds that both are RE2
semantics. That is a strong claim, and it is only as strong as the set of
behaviours the sweep actually observes. Nothing in the repository enumerates
what that set is, so the claim is currently supported wherever the generator
happens to reach and unsupported everywhere else, with no way to tell the two
apart.

What *is* verified is genuine and worth stating precisely. The differential
sweep compares seventeen observable result families per case — `is_match`,
`is_match_at`, `find`, `find_at`, `find_iter`, `captures`, `captures_at`,
`captures_iter`, `captures_read`, `captures_read_at`, `count`,
`count_span_bytes`, `replace`, `replace_all`, `replacen2`, `split` and
`splitn3` — against the linked `regex` crate:

- `crates/regexity_fuzz_tests/src/external.rs:199` — `"Rust" | "Go" => Oracle::InProcess("regex")`
- `crates/regexity_fuzz_tests/src/lib.rs:184` — `Snap`, the snapshot the two engines must agree on field by field
- `crates/regexity_fuzz_tests/src/external.rs:232` — `BYTE_ORACLE`, the same engine over `&[u8]`

**Right to left is the known hole, and it is a hole by construction.**
`RegexBuilder::right_to_left` is orthogonal to `Dialect`, so
`Dialect::Rust` with `right_to_left(true)` is expressible — and the `regex`
crate has no right-to-left mode, so there is no answer to compare against. The
suite says so itself rather than pretending otherwise:

- `crates/regexity_macros_impl/src/regex_builder.rs:281` — the `right_to_left` knob
- `crates/regexity_fuzz_tests/src/external.rs:225` — `RTL_ORACLE` is
  `Oracle::Unoracled`, "neither `regex` nor `fancy-regex` has a right-to-left
  mode and the .NET driver is forward-only, so reduce parity is the whole check"
- The right-to-left pool is compiled in `Dialect::DotNet`, so the *Rust* dialect's
  right-to-left behaviour is not in the pool at all
- `crates/regexity/tests/rtl_metamorphic.rs` — the metamorphic check that stands
  in for an oracle

So "the Rust dialect matches the `regex` crate" is not merely unverified for
right-to-left, it is **undefined**: there is no `regex`-crate behaviour to match.
What regexity's right-to-left mode means for a `Dialect::Rust` pattern therefore
has to be written down as a specification in `DESIGN.md` and checked against
that, and the relationship to the forward direction — whether right-to-left is
required to find the same *set* of matches as leftmost-first does, and where
leftmost-first and rightmost-first legitimately disagree — is the part most
likely to be wrong and least likely to be noticed.

The other axes need enumerating before any of them can be called settled.
Candidates, from most to least likely to bite: leftmost-first preference order
under alternation and greedy/lazy quantifiers; empty-match handling in
`find_iter` and `split`, where the advance-by-one-character rule is easy to get
right for ASCII and wrong at a multi-byte boundary; anchors under `multi_line`
and the `CRLF` conventions; `\b` with Unicode word characters; the `x` flag's
whitespace and comment rules; character-class set operations and nesting; and
the replacement-template syntax, which the snapshot compares but which the
generator may never vary.

This is filed as one item because it is one question — "is the claim true?" —
but the enumeration will almost certainly split it. Each axis that turns out to
deviate becomes its own `CON` item citing its own clause; each axis that is
verified produces no item at all, only coverage.

**Done when:** `DESIGN.md` carries an enumerated list of the semantic axes on
which `Dialect::Rust` claims to match the `regex` crate, each marked as covered
by the differential sweep, covered by a targeted test, or deliberately divergent
with a reason; right-to-left has a written specification and a check against it,
since it cannot have an oracle; and any axis found to deviate is filed as its own
`CON` item.

## Competitive feature gaps

<a id="cfg1"></a>
### CFG1 — Add one-pass multi-pattern match iteration with pattern IDs and spans

**Area:** `regex_set!`, `RegexSet`, multi-pattern code generation · **Priority:** High · **Effort:** Large

`regex_set!` currently generates a type implementing `RegexSet`, whose contract
answers only whether any pattern matches or which declared patterns match the
haystack. It deliberately cannot report where matches occur. By contrast,
`regex-automata`'s multi-pattern matcher, used by the `rust/regex` rebar runner,
scans all patterns together and yields each match with its pattern ID and byte
span. This capability gap prevents regexity from representing three curated
rebar workloads:

This is deliberately distinct from the explicit matcher-batch API. A batch of
independent matcher types may share build artifacts while each matcher still
scans on its own and preserves its full captures/find/count API. A `RegexSet`
performs one combined query over several patterns; extending it with spans
changes runtime semantics and must be requested explicitly. The two features
should reuse the normalized plan and batch-commoning infrastructure without
conflating compilation sharing with combined matching.

- `05-lexer-veryl/multi` — 88 lexer-token patterns, `count-spans`
- `12-dictionary/multi` — about 2,500 literal word patterns, `count`
- `13-noseyparker/multi` — 96 secret-detection patterns, `count`

Running every generated `Regex` separately is not an equivalent fallback: it
rescans the haystack once per pattern, changes cross-pattern match ordering and
overlap semantics, and benchmarks a fundamentally different algorithm. Preserve
the existing set-membership API and add a match-enumeration surface—either a
separate `regex_multi!`/`MultiRegex` pair or an explicitly distinct extension to
`regex_set!`/`RegexSet`. The iterator's public match value must expose the
declared pattern index plus `start` and `end`, and its leftmost/priority,
non-overlap, empty-match, Unicode-boundary, and byte-mode rules must be specified
before choosing the underlying combined automaton.

- `crates/regexity/src/regex_set.rs:5` — documents the current membership-only contract
- `crates/regexity/src/regex_set.rs:81` — explicitly states that sets report “which,” never “where”
- `crates/regexity_macros_impl/src/emit/set.rs:167` — emits the shared set matcher and its current two query paths

**Done when:** regexity can execute all three corpus multi-pattern workloads with
one combined scan, returns pattern IDs and spans matching the
`regex-automata` oracle, has targeted tests for ordering, overlaps, empty
matches, Unicode and arbitrary byte haystacks, and includes fresh Criterion and
Gungraun comparisons against `rust/regex`.

**See also:** B1 (rebar coverage)

---

## Features

<a id="f1"></a>
### F1 — An API that reports a pattern's performance characteristics

**Area:** `regexity_macros_impl`, new public API · **Priority:** Medium · **Effort:** Medium

The compiler already computes almost everything needed to explain why a pattern
is slow, and then discards it. Expose it, so a human or an AI can act on it.

This is deliberately **analysis only** — it reports, it does not rewrite. That
sidesteps the hard part: there is no `Node` → pattern printer anywhere in
`regexity_macros_impl` (the pipeline is one-way, `&str → parse → Node → reduce →
Node → emit → TokenStream`), and building one raises questions about dialects
that cannot express `Atomic` nodes. Reporting needs none of that.

Facts the compiler already has:

- **Whether a required prefix, suffix, or inner literal was extracted, and its
  value** (`inner_literal_runs`, `emit.rs:2057`; `select_inner_literal`,
  `emit.rs:2096`). *"No literal could be extracted, so every input position must
  be tried"* is the single most useful explanation of a slow pattern, and no
  shipping tool words it that way.
- **Prefilter selectivity** — a short or very common literal filters poorly, and
  a Teddy prefilter that fires everywhere is worse than none.
- **Which matcher shape the pattern qualified for, and what disqualified it from
  a better one** — that a single capture group forced the general path, or that
  one non-ASCII branch disabled the first-byte dispatch at `emit.rs:432`.
- **Anchoredness**, and whether an anchor is implied but unwritten.
- **Minimum subject length** — PCRE2 emits exactly this.
- **Generated code size and bounded-repeat expansion** — already tracked by
  `benches/codegen_size_baseline.txt`; this is a build-cost signal no other
  engine can report because no other engine has one.
- **Super-linear backtracking risk** via NFA ambiguity degree, which is the one
  formal predictor of blowup. Uniquely for a build-time engine, this can also
  *fail the build*, since the ambiguity analysis is already there for the
  memoization pass.

Prior art, for shape rather than content: PCRE2's `pcre2test` reports "First code
unit", "Required code unit" and "Subject length lower bound"; Perl's
`use re 'debug'` dumps anchored/floating substrings, minlen and start class;
regex101 shows a step counter, an engine-relative work proxy; .NET emits
`SYSLIB1040`–`1049` diagnostics at build time. The closest thing to a
counter-example is
[`eslint-plugin-regexp`](https://github.com/ota-meshi/eslint-plugin-regexp)
(which absorbed the now-deprecated `eslint-plugin-clean-regex`), whose
`prefer-character-class` and `optimal-quantifier-concatenation` rules do
auto-fix — but they are source-level tidying applied without reference to any
engine's cost model, which is a different thing from explaining a cost.

The gap none of them fills is saying *why* — connecting "no literal extracted"
to "therefore every position is tried". `regexity` can, because unlike every
tool above it has already made the codegen decisions it would be reporting on.

Two open design questions, both worth settling before implementation:

- **Where does the output go?** A returned data structure from a function
  (usable by tooling and tests), a compiler warning on the `regex!` invocation
  (visible without asking, but noisy), or both. The `regexity_macros_impl` API
  is already declared stable, so its shape is a commitment.
- **What is a metric versus a judgement?** "Prefilter literal is 2 bytes" is a
  fact; "this prefilter is too weak" is a threshold that will be wrong for
  someone. Prefer reporting facts with enough context for the caller to judge,
  and keep any verdicts clearly separable.

Explicitly **not** in scope, per the current direction: no CLI, no AI skill, no
rewriting. If those are wanted later they are thin wrappers over this.

**Done when:** a documented API returns, for a pattern, at minimum the extracted
literal (or its absence and the reason), the matcher shape chosen with the reason
for any downgrade, anchoredness, minimum subject length, and generated code size
— with the values covered by tests that would fail if the compiler stopped
computing them.

**See also:** `benches/codegen_size_baseline.txt` (supplies the code-size
metric)

---

<a id="f2"></a>
### F2 — Add a bounded lazy DFA as one independently selected backend

**Area:** `regexity_macros_impl::dfa`, generated DFA runtime · **Priority:** High · **Effort:** Large
**Regime:** runtime and build time · **Evidence:** Measured

Patterns such as the rebar `url` workload exceed any practical eager
determinization budget and therefore fall back to the generated backtracker.
Raising the eager state cap is not viable because determinization can grow
exponentially. Add a bounded lazy transition cache that preserves leftmost-first
semantics, has an explicit memory ceiling, and falls back without hanging the
compiler or changing answers.

The comparison engine demonstrates that a bounded hybrid automaton can cover
this regime, but Regexity must design and implement its backend independently.
Study the upstream limits and eligibility decisions as evidence, not source to
copy. Regexity can spend additional build time precomputing high-value states,
specializing transitions and selecting cache entries from the calibrated plan
scores, while retaining hard memory and time bounds.

This backend is one candidate in the execution-plan portfolio, not the center
of it. Literal, class, bit-parallel, one-pass, generated control-flow, shared
pre-written function and bounded-backtracking plans must remain eligible
wherever they support the requested dialect and API surface more efficiently.
Adding a lazy DFA must not make DFA support a prerequisite for any Regexity
profile.

Implement this after P7 and P8: the authoritative portfolio and linear NFA floor
must exist before a cache miss, unsupported search mode or exhausted lazy-DFA
budget has somewhere reliable to continue. Build forward and reverse programs
from the same normalized automaton representation used by the reverse engine. Generate direct
hot-state transitions where B9 proves a strict advantage, retain a bounded
table/cache for the cold remainder, and include cache initialization, clearing
and miss handling in P12's total-work model.

The remaining boundary is the corpus that cannot be fully determinized:

- `crates/regexity_macros_impl/src/dfa/determinize.rs` — eager state construction and cap
- `crates/regexity_macros_impl/src/dfa/mod.rs` — DFA qualification and fallback
- `crates/regexity/src/helpers/dfa.rs` — generated table-driven runtime
- `crates/regexity/docs/DESIGN.md` — eager-DFA design and capacity measurements
- [`Core::new`](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/strategy.rs#L455-L547) — upstream builds the common NFA and bounded engine portfolio, omitting the lazy DFA when full determinization succeeds
- [`Hybrid` wrapper](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/wrappers.rs#L516-L616) — the lazy DFA owns a bounded transition cache and declines when its search configuration is unsuitable
- [`Full` DFA wrapper](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/wrappers.rs#L839-L881) — eager determinization uses explicit state and size limits

**Done when:** patterns that exceed the eager state cap can use a bounded lazy
DFA; cache memory and reverse-confirmation work have hard bounds; frequently
entered states can be selected for ahead-of-time specialization without
changing those bounds; the engine choice and specialization are visible in
`CodegenFacts`; non-DFA backends remain independently selectable for every
profile they support; and the differential corpora pass unchanged.

**See also:** F1 (should report the engine chosen), B1

---

<a id="f3"></a>
### F3 — Guarantee an independent specialized backend with a strict competitive advantage

**Area:** generated matcher and shared runtime backends · **Priority:** Critical · **Effort:** Large

Regexity must generate or select a matcher faster than `regex` for every
supported regular pattern and profile. Equality is not the target: build-time
analysis, expression-specific constants, direct control flow, compact static
descriptors and pre-written shared functions provide opportunities unavailable
to a runtime compiler. The planner must exploit at least one of them for every
pattern rather than accepting a slower generic generated path.

Even when both implementations eventually call the same primitive, Regexity
should reach it in fewer instructions. The generated entry point already knows
the pattern, dialect, direction, capture layout, match operation, prefilter and
backend; it should not load those facts from a runtime object, dispatch through
a strategy representation, or repeat pattern-dependent eligibility checks.
Large haystacks may amortize that saved setup, but they do not remove it from
total instruction count.

The implementation must be independent. Production Regexity source and
generated matchers must not depend on, invoke, wrap or contain implementation
references to `regex` or `regex-automata`; those crates remain development-only
comparison oracles in tests and benchmarks. Algorithms may be informed by
published techniques and observed architecture, but their design, code and
calibration data belong to Regexity.

Build Regexity's own portfolio from independently useful mechanisms:
literal/set and class scanners, bit-parallel matching, one-pass capture
machines, generated control flow, eager and bounded-lazy automata, bounded or
memoized backtracking, compact table interpreters and pre-written shared
functions. DFA plans are peers, not privileged defaults. Compile-time analysis
should eliminate inapplicable plans; the calibrated cost model should rank the
survivors separately for every dialect, text/byte mode, direction, operation
and search constraint. A bounded runtime choice is acceptable only when the
best strategy genuinely depends on the haystack or invocation and the regime
matrix proves its sampling and dispatch cost is recovered. It must not repeat a
decision that static expression analysis could have made.

- `crates/regexity_macros_impl/src/emit/regex.rs` — backend selection
- `crates/regexity/src/helpers/dfa.rs` — existing table-driven runtime backend
- [`strategy::new`](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/strategy.rs#L78-L186) — upstream first attempts literal-only and reverse wrappers, then uses the core engine portfolio
- [`Core` search selection](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/strategy.rs#L550-L608) — DFA and hybrid engines are attempted before capture-oriented fallbacks
- [`BoundedBacktracker` gates](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/wrappers.rs#L158-L183) — runtime span and earliest-mode limits can decline the engine
- [`OnePass` gates](https://github.com/rust-lang/regex/blob/7b96fdc9d5fe6a0cb4efe30e6689b050493fc1e1/regex-automata/src/meta/wrappers.rs#L339-L400) — one-pass compilation and use depend on captures, Unicode boundaries and anchored input

Treat this as the acceptance umbrella over the ordered implementation:

1. The compiler and operation-correctness foundations remain mandatory.
2. P7 makes portfolio selection authoritative and P8 supplies the universal
   bounded floor.
3. P9, the reverse engine and F2 add one-pass, reverse and bounded-lazy engines without
   displacing independently better literal, class, bit-parallel or generated
   control-flow plans.
4. The operation portfolios plus P12 and adaptive dispatch select by operation,
   total cost, complexity and haystack regime.
5. The CPS execution budget removes every remaining unbounded fallback.
6. T1–T2 run continuously during migration; B7–B9 define completion.

“Every pattern” is measured over the declared dialect/operation/haystack matrix
and supported hardware backends, with deterministic retired instructions as the
runtime currency. Wall-clock corpus sweeps discover new regimes but cannot
weaken the deterministic gate. A newly discovered supported regime that loses
becomes a blocking matrix row rather than an exception to the guarantee.

The thresholds are cumulative and normative: B7 is the safety floor—no
deterministic matrix cell may use more instructions than `regex`; F3 completion
requires a strict advantage in every cell; and B2 adds a 15% margin for curated
rebar workloads. A table-driven Regexity arm is a legitimate portfolio winner
but receives no waiver from those thresholds.

**Done when:** every supported regular pattern can select a backend whose
generated scan uses strictly fewer deterministic instructions than `regex`
across the calibration matrix's applicable profiles and regimes; every
candidate and rejection reason is visible through `CodegenFacts`; the matrix
covers eligibility boundaries between portfolio members; operation-specific
entry points contain no pattern-dependent engine dispatch or configuration
checks; production source and generated output have no dependency on or
implementation reference to the comparison crates; B2 has no loss; and
strategies remain selected only where they demonstrate a strict instruction
advantage.

**See also:** F2, B2

## Benchmarks

The remaining items broaden competitive coverage, make strategy calibration
systematic, and add gates for paths not protected by the current suites.

<a id="b1"></a>
### B1 — Compare Regexity with PCRE2/JIT and RE2 on the benchmark corpus

**Area:** `crates/regexity_bench_corpus`, `crates/regexity/docs/PERF.md` · **Priority:** High · **Effort:** Medium

No maintained result compares the generated matchers with `pcre2/jit` or
`re2`. The 35 curated runtime cases rebar's pinned corpus defined are now
checked-in fixtures in `crates/regexity_bench_corpus`, generated into Regexity
matchers and run against a `regex`-crate arm in `benches/performance.rs`'s single
Criterion suite (see that crate's docs and `PROVENANCE.md`). Adding `pcre2/jit`
and `re2` arms to those same cases — preserving identical patterns, flags,
haystacks and expected-answer checks — would close this gap without a rebar
checkout, KLV, or a second runner process. Compile-time cost stays out of
scope, because rebar's runtime `compile` model never represented Regexity's
build-time compilation.

- `crates/regexity_bench_corpus` — the 35 cases' fixtures, manifest and generated matchers
- `crates/regexity/docs/PERF.md` — destination for the cross-engine result

**Done when:** the corpus suite runs `pcre2/jit` and `re2` arms over every
case in `crates/regexity_bench_corpus`, answer mismatches fail, unsupported
patterns are listed with reasons, and wins and losses are summarized in
`PERF.md` with engine versions, host details and corpus limitations.

**See also:** F1 (reports the compiler decisions that would explain any loss)

---

<a id="b2"></a>
### B2 — Bring every corpus workload to a 15% instruction advantage

**Area:** `crates/regexity_bench_corpus`, Gungraun harness, CI performance gate · **Priority:** High · **Effort:** Medium

Eight supported workloads remain below the 15% retired-instruction floor.
There are no outright losses: `ruff-noqa/tweaked` is now 52.758% ahead, while
the narrowest positive margin is Chinese literal alternation at 0.045%.
Improve or reroute those cases rather than weakening the competitive threshold.

Case-sensitive single literals now use an exact substring backend: a finder hit
is the complete match and is no longer reverified by the generated CPS entry.
This reduced English from 354,966 to 341,568 instructions, Russian from 600,813
to 587,753, and Chinese from 260,735 to 260,167; generated source fell by roughly
one kilobyte per matcher. Driving `memmem::Finder::find_iter` instead of the
direct non-overlapping count loop raised English to 343,633 and was rejected.
Disabling memmem's adaptive auxiliary prefilter appeared to lower English to
341,041 in an isolated binary, but the matched 35-case build remained exactly
341,568 while generated source grew by six bytes; that change was also rejected.

The bounded-repeat capitals case now specializes the AVX2 pair scan when both
classes contain one range, keeping their four bounds in registers rather than
walking two boxed range slices for every vector. It fell from 54,638,556 to
45,820,548 instructions and moved from 4.551% to 19.955% ahead. Disabling the
pair scan instead raised the case to 57,510,194 instructions and was rejected.

Unicode case-fold prefilter expansion was measured in both directions. Raising
the single-literal variant cap from 8 to 16 increased Russian from 2,354,902 to
2,811,537 instructions; lowering it to 4 cost 2,558,130. Lowering the
multi-literal cap from 30 to 16 appeared
to cut Russian alternation from 8,159,069 to 3,422,411 in an isolated one-case
binary, but the matched 35-case build cost 34,224,121 instructions because its
more frequently entered 71-function verifier no longer inlined. Raising the cap
to 128 cost 60,096,733 instructions. All three changes were rejected.

A direct small-literal backend that SIMD-scanned the alternatives' distinct
uppercase initial bytes and then verified candidates in priority order was also
rejected. It raised English literal alternation from 1,231,674 to 4,464,526
instructions; Teddy's multi-byte filtering is much more selective than the
single-byte candidate stream on this corpus.

Captured literal-prefilter matchers now reject a haystack without their rarest
structurally required ASCII byte before constructing or running the prefilter.
On Ruff's line-oriented tweaked `noqa` pattern, the mandatory `#` probe reduced
the matched 35-case build from 317,680,731 to 155,060,336 instructions and
moved it from 3.213% to 52.758% ahead.

For `aws-keys/full`, intersecting required ASCII bytes across alternatives and
rejecting lines without the rarest common byte reduced Regexity from
247,705,453 to 181,625,113 instructions before capture-buffer reuse reduced it
again to 104,139,190, now 48.230% ahead. Two stronger guards were measured and
rejected in the pre-reuse build: a four-literal `Prefilter` cost 196,896,870
instructions, while an `A`-plus-second-byte scan was instruction-for-instruction
neutral with the single-byte guard.

- `crates/regexity_bench_corpus` — the 35 cases now measured (fixtures, manifest, generated matchers)

**Done when:** the Gungraun harness covers every case in
`crates/regexity_bench_corpus`, verifies identical answers, and fails unless
Regexity uses at least 15% fewer retired instructions than `rust/regex`.

**See also:** B1

<a id="b5"></a>
### B5 — Minimize every newly discovered differential performance loss

**Area:** performance differential tooling, `expressions.json`, regression corpus · **Priority:** High · **Effort:** Medium

Large real-world patterns reveal losses but obscure their causes and invite
overfitting. Extend the differential workflow with a reducer that shrinks both
pattern and haystack while preserving correct answers and the instruction
deficit. The reduced reproducer becomes a permanent strategy-boundary fixture
while the original workload remains the end-to-end acceptance case.

- `crates/regexity_fuzz_tests/src` — existing differential infrastructure
- `crates/regexity/benches/codegen_cases.rs` — compact generated-case corpus
- `tools/expression-bench/results/outliers.json` — real-world wall-clock losses
  awaiting deterministic reduction

**Done when:** one command reduces a Regexity-versus-`regex` loss to a stable
pattern/haystack pair, preserves a configurable minimum deficit over repeated
Gungraun runs, and every future B2 or B7 failure is minimized or linked to an
existing minimized cause. The initial queue includes at least one witness for
each dominant expressions-corpus family: end-anchored miss, broad greedy
prefix, dense DFA candidate stream, captured repetition and homogeneous
class-run miss.

**See also:** B2, B7

---

<a id="b7"></a>
### B7 — Gate the expressions corpus against competitive and complexity cliffs

**Area:** `tools/expression-bench`, Gungraun gate, nightly CI · **Priority:** Critical · **Effort:** Large

The 16,728-expression sweep found 74 likely pathological Regexity runtimes, 71
cases still timing out with a ten-second per-case budget, and top-ranked
Rust-compatible losses above 100× and 1,000×. The existing gate compares
Regexity with itself on selected microbenchmarks; it can prove that a known path
did not regress while missing an entire slow algorithm family.

Build a two-level gate. The nightly wall-clock sweep runs the complete corpus,
checks answers, records selected plans and detects new losses using both ratio
and absolute-time thresholds. Every distinct loss family is reduced by B5 and
promoted to a deterministic Gungraun tier. The deterministic tier is blocking
and compares identical pattern, haystack, operation, compiler and CPU backend
against `regex`.

Keep the nightly run bounded and actionable: shard the full-corpus compile and
single-regime answer check across workers; run the full geometric regime matrix
over all promoted families plus a rotating corpus partition; enforce per-case
and total wall-clock budgets; and publish which partition remains. Store the
current 71 timeout witnesses in a checked-in
`tools/expression-bench/timeout_cases.txt` fixture so T2 and this gate refer to
one exact set rather than separate narrative counts.

Use geometric haystack sizes and separate hit, miss, sparse-candidate,
dense-candidate, homogeneous and Unicode regimes. A tiny reference denominator
must not create noise: require an absolute instruction deficit as well as a
ratio for triage. Conversely, a timeout or superlinear slope is always blocking
regardless of ratio. Store the selected backend and size-dispatch arm beside
every measurement so a changed plan cannot masquerade as noise.

**Done when:** zero supported corpus expression panics, mismatches or times out;
no deterministic promoted case is slower than `regex`; a new wall-clock loss
automatically enters the reduction queue; the gate rejects a deliberately
reintroduced every-position end-anchor scan and an unbounded captured loop; and
the baseline records compiler, CPU backend, operation and selected plan. The
nightly workflow has an explicit worker count, per-case deadline and total
wall-clock target, and reports complete fixture/family coverage even when the
rotating discovery partition is partial.

**See also:** F3, B5

---

<a id="b8"></a>
### B8 — Calibrate every portfolio boundary over a geometric regime matrix

**Area:** planner calibration, generated dispatch, benchmark harness · **Priority:** Critical · **Effort:** Large

Algorithm selection needs measurements at the boundaries where the winner can
change, not one representative point per backend. Generate a matrix crossing
pattern shape, state count, literal/class selectivity, capture count, match
density, haystack length, Unicode/byte mode, direction and public operation.
Lengths must include values immediately below and above every proposed
generated-dispatch threshold and continue geometrically far enough to expose
asymptotic growth.

For every cell, force each semantically eligible backend rather than measuring
only the planner's winner. Record retired instructions, generated code size,
compile instructions, peak runtime state and selected CPU implementation. Fit
P12's coefficients from training cells and reserve disjoint validation cells;
do not tune and certify on the same patterns.

Use P7's forcing interface; B8 must not implement a second backend-selection
bypass. Compare structurally estimated and actually emitted code size for every
forced lowering and gate their error alongside runtime-cost prediction.

**Done when:** every pair of portfolio members has measured crossover cells or
a proof that one dominates; every runtime threshold has measurements on both
sides; predicted and measured winners agree on held-out cells within the
documented tolerance; calibration refuses coefficients that select a worse
complexity class outside a bounded band; and all matrix inputs and outputs are
reproducible from one command. P7's code-size estimator stays within a stated
error tolerance on held-out candidates.

**See also:** P9, P12

---

<a id="b9"></a>
### B9 — Attribute the generated-code advantage against equivalent data-driven engines

**Area:** NFA, one-pass, DFA and lazy-DFA backend benchmarks · **Priority:** High · **Effort:** Medium

“Generated code is faster” must be demonstrated per backend rather than assumed.
For each automaton family, benchmark three implementations over the same
normalized program: compact data-driven execution, generated direct control
flow, and the `regex` comparison engine. Hold semantics, prefilter, search
direction and operation constant. Attribute initialization, dispatch, active
state maintenance, transition work and capture publication separately.

Use the P7 forcing interface for both Regexity forms so the comparison cannot
silently select a different backend.

The generated form should remove pattern-dependent loads and branches, but it
can lose through instruction-cache growth, inlining, register pressure or
larger binaries. Select direct code only below measured state/size thresholds;
larger programs retain compact tables or a hybrid with generated hot states.

**Done when:** P8, P9, the reverse engine and F2 each have an attributed generated-versus-table
comparison; direct code is selected only where it has a strict deterministic
advantage after code-size and setup costs; every threshold is fed into P12 and
B8; and no TODO acceptance criterion relies on code generation being
intrinsically faster without a measurement.

**See also:** P8, P9, F2, F3

## Testing

<a id="t1"></a>
### T1 — Force every eligible backend through the differential oracle

**Area:** `regexity_fuzz_tests`, backend forcing, generated-operation tests · **Priority:** Critical · **Effort:** Large

Planner tests that observe only the chosen backend leave unselected candidates
untested, while ordinary semantic tests cannot tell which backend ran. Add a
test-only forcing interface at the authoritative P7 selection boundary. For
each generated pattern, enumerate every eligible backend and size-dispatch arm,
execute every operation it claims to support, and compare spans, captures,
replacement output, split output and empty-match advancement with the semantic
oracle.

Cross-check operation-specific state layouts and backend decline reasons. The
same pattern must be exercised with capture-free, capture-reading and
capture-publishing operations so erasure/replay mistakes cannot hide. Keep
`regex` and `fancy-regex` as development-only oracles; production remains
independent.

**Done when:** every eligible backend/operation pair can be forced; the corpus
and generated fuzz pool compare all forced answers; intentionally wrong
greediness, branch priority, capture layout and empty-match advancement each
fail a targeted oracle test; and a backend cannot advertise support without
being included automatically.

**See also:** P7

---

<a id="t2"></a>
### T2 — Check geometric runtime growth for every fallback family

**Area:** complexity regression harness, nightly CI · **Priority:** Critical · **Effort:** Medium

Answer parity cannot detect a matcher that becomes quadratic or exponential.
For every backend and fallback family, generate adversarial matching and
non-matching haystacks at geometric sizes, measure deterministic work, and fit
the observed growth against the backend's declared P12 complexity bound.
Include nullable loops, ambiguous alternations, greedy and lazy wildcards,
captures, lookaround, prefilter-candidate retries, end anchors and homogeneous
class runs.

Use work ratios between adjacent sizes rather than wall-clock deadlines for the
primary verdict. Deadlines remain an emergency ceiling. A bounded small-input
CPS arm is tested only through its declared maximum size and must hand off to a
linear/bounded arm immediately above it.

**Done when:** every selectable backend has adversarial geometric witnesses;
the gate fails when observed growth exceeds its declared bound plus tolerance;
all 71 persistent timeout expressions map to a covered family; and injecting a
quadratic every-start retry or haystack-depth recursion is detected before the
full corpus sweep.

**See also:** P12, B7

## Maintainability

<a id="m1"></a>
### M1 — Re-evaluate the crate boundaries for downstream performance and convenience

**Area:** workspace packaging and public entry points · **Priority:** Medium · **Effort:** Medium

The workspace currently separates the runtime/facade (`regexity`), procedural
macro wrapper (`regexity_macros`), and reusable compiler
(`regexity_macros_impl`). That split supports both macro and `build.rs` front
ends, but it should be checked against what customers actually pay for and how
they consume the API: dependency-graph size, cold and incremental build time,
feature unification, `no_std` use, documentation discoverability, and the
number of crates or features a customer must understand.

- `crates/regexity/Cargo.toml` — runtime facade with optional `macros` and
  `codegen` dependencies.
- `crates/regexity_macros/Cargo.toml` — proc-macro wrapper over the compiler.
- `crates/regexity_macros_impl/Cargo.toml` — reusable compiler used by both
  front ends.
- `crates/regexity/docs/DESIGN.md:79` — rationale for the current two-front-end,
  one-compiler arrangement.

**Done when:** representative macro-only, `build.rs`, `no_std`, and
multi-pattern customer projects have measured dependency and build costs; the
public setup for each is evaluated for ergonomics; and the evidence-backed
decision to retain or revise the split is documented, with any revision
preserving both front ends and semantic parity.

---
