# TODO

Outstanding work on `regexity`. This file answers exactly one question: what is
still worth doing to this codebase? Work that is finished and work that was
considered and rejected are both **deleted** — they live in the git history, and
if a rejection needs to be remembered it belongs in
[DESIGN.md](DESIGN.md), not here. Everything below is actionable.

## Contents

### Conformance

- [CON2](#con2) — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

### Performance

- [P17](#p17) — Replace the unspecialized path that dominates meaningful corpus losses
- [P18](#p18) — Remove the 65,536-byte runtime scaling cliff
- [P19](#p19) — Select the forced-backend instruction lower envelope
- [P20](#p20) — Eliminate indexed Pike Count overhead at assignment-marker boundaries

### Competitive feature gaps

- [CFG1](#cfg1) — Add one-pass multi-pattern match iteration with pattern IDs and spans

### Features

- [F1](#f1) — An API that reports a pattern's performance characteristics
- [F2](#f2) — Add a bounded lazy DFA as one independently selected backend
- [F3](#f3) — Guarantee an independent specialized backend with a strict competitive advantage
- [F4](#f4) — Capture source line and column locations when reading a DOM

### Benchmarks

- [B1](#b1) — Compare Regexity with PCRE2/JIT and RE2 on the benchmark corpus
- [B2](#b2) — Bring every corpus workload to a 15% instruction advantage
- [B5](#b5) — Minimize every newly discovered differential performance loss
- [B7](#b7) — Gate the expressions corpus against competitive and complexity cliffs
- [B8](#b8) — Calibrate every portfolio boundary over a geometric regime matrix
- [B9](#b9) — Attribute the generated-code advantage against equivalent data-driven engines
- [B10](#b10) — Measure net retired instructions for every public search operation
- [B11](#b11) — Refresh and classify the complete current-source Count corpus
- [B12](#b12) — Preserve portable, reproducible performance campaign evidence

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

## Performance

<a id="p17"></a>
### P17 — Replace the unspecialized path that dominates meaningful corpus losses

**Area:** default matcher, backend selection and long-haystack scans · **Priority:** Critical · **Effort:** Large

The last complete source-bound sweep, retained in
`credential-seed-current-corpus-validation.json` (artifact location below),
has zero Rust answer mismatches, 198,939 complete Count comparison pairs,
29,735 wall-clock losing pairs across 8,730 expressions, and four timeouts.
These are losses of any size, not the runner's separate greater-than-5%
screen or certified instruction deficits. This snapshot predates subsequent
suffix/DFA guards and indexed Pike optimizations; B11 must establish new
current-tree totals before any overall speed claim.

The slow families include unanchored numeric-token searches, broad classes,
captured repetitions and long homogeneous misses. Wall-clock ratios remain
discovery evidence; representatives need reduction and retired-instruction
confirmation before planner changes are accepted.

- `tools/expression-bench/run.py` — provenance-bound corpus runner
- `tools/expression-bench/inventory.py` — complete-outcome classification

**Resume order:** start with P20's independently confirmed training deficit,
then B11's current-source inventory and B5's reduced training loss queue.
Audit backend availability and complexity floors before expanding callable
operation portfolios; use B8 measurements to drive P19 selection and
calibration, not offer order or pattern identity. B7/B10 define competitive
completion. A 303-cell regression victory is not unseen-pattern dominance.

**Execution constraints:** preserve all existing dirty/untracked work; make
no automatic commits or pushes. In this WSL environment, do not run local
test suites, Miri or mutation testing. Targeted compilation/static checks
and bounded standalone parity/Callgrind measurements are permitted; CI owns
runtime suites. Format changed Rust files only, with the pinned nightly and
`--edition 2024 --config-path rustfmt.toml --config skip_children=true`.
Pause compute when requested. No continuation schedule was active at the
2026-10-13 handoff; do not assume old process IDs or commands survived.

**Recovery authority:** the latest local conversation and operational task
are session `0385bf5e-a950-4bd1-9187-fbb91ebb63c8`, through 2026-10-13
04:25 UTC. Its cloud copy stops on October 9 and is stale. The open task
`fresh-training-floor-attribution` resumes at P20; earlier session
`15abc966-ff23-472a-99c1-5bef6a1d3761` and recovery session
`560883cc-e722-4193-a9a8-254891781d0c` are historical context, not live jobs.
This backlog is sufficient to choose the next work without reopening chats.

**Artifact root for P20 and B11/B12:** `/home/mataille/.copilot/session-state/0385bf5e-a950-4bd1-9187-fbb91ebb63c8/files`
(called `ARTIFACTS` below). These files are outside git; preserve them until
B12 provides a portable archive. `PERF-PLAN.md` and
`tools/expression-bench/README.md` retain detailed mechanisms and historical
experiments; use this file for the open-work order and acceptance criteria.

**Done when:** every loss with a 10-microsecond deficit maps to a minimized
deterministic family; each promoted family uses no more retired instructions
than `regex`; every remaining loss is classified as either a planner-selection
error or a missing-backend gap; and the full sweep has no dominant
unclassified loss cluster.

**See also:** P20, F3, B5, B7, B8, B11, B12

---

<a id="p18"></a>
### P18 — Remove the 65,536-byte runtime scaling cliff

**Area:** size-adaptive dispatch and long-haystack handoff · **Priority:** Critical · **Effort:** Large

The historical sweep comparing `a-run-256`, `a-run-4096` and `a-run-65536` found 3,275 expressions
where Regexity grows by more than 20 times across a 16-times input increase
while `regex` remains at or below 20 times. Many stay near the timer floor
through 4,096 bytes and jump to milliseconds at 65,536 bytes, indicating a
dispatch boundary, retry loop or work representation that changes scaling.

The largest attributed groups are generated span walks (1,296 expressions),
DFA count paths (679), anchored kernels (565), record kernels (204), and exact
literal kernels (125). Repeated isolated measurements show that some
nanosecond-scale exact-literal candidates are timer noise, while captured
end-anchored span walks and large anchored/DFA patterns reproduce the cliff and
need fresh attribution. Those historical cluster counts are not current-tree
counts. Retain both sides of the existing 4,096-byte CPS-to-NFA assignment
boundary: emission/table optimizations must not accidentally change the
planner's original state bound or move that boundary. P20's isolated retry
resolves one old timeout, not every fallback cliff or the full corpus.

- `tools/expression-bench/results/runtime.ndjson` — geometric `a-run` timings
- `crates/regexity/benches/performance.rs` — metabench target for reductions

**Done when:** candidates are clustered and reduced to independent causes;
net retired-instruction growth stays within its declared bound immediately
below and above every size threshold; Regexity's instruction-growth slope does
not exceed `regex` for any promoted geometric family; and the sweep reports no
unexplained greater-than-20 times growth over a 16-times input increase.

**See also:** P17, B5, B8, T2

---

<a id="p19"></a>
### P19 — Select the forced-backend instruction lower envelope

**Area:** operation portfolios, planner cost model and adaptive dispatch · **Priority:** Critical · **Effort:** Large

For each pattern, operation and haystack regime, B8 can measure every
semantically eligible backend and reveal the lowest achievable Regexity
instruction count. The ordinary planner must select that lower envelope rather
than a backend that merely satisfies a complexity floor. A losing selected
plan when another Regexity backend wins is a planner or calibration defect; a
cell where every Regexity backend loses is an implementation gap under F3.

Optimize the planner lexicographically: first eliminate the number of losing
cells, then the worst absolute instruction deficit, then total deficit, and
only then improve already-winning cells. Generate a bounded length or density
dispatch only where different forced backends win different regimes and its
own instruction cost is recovered.

Make each offered operation route genuinely callable: backend, verifier,
Count body, scratch/capture layout, support tables, semantic/complexity proof
and public entry point must travel together through primary, forced,
bounded-floor, banded and operation-DFA reroutes. Reuse
`emit/plan/lower.rs` rather than independently reconstructing precedence in
each emitter. Report semantic, resource-budget and lowering refusals
separately; an unavailable candidate is a coverage gap, a mispriced available
winner is a calibration defect, and a selected kernel bypassed by the public
method is a wiring defect. An absolute-end single result does not by itself
prove linear work to find it.

- `crates/regexity_macros_impl/src/emit/regex.rs` — operation portfolios and generated dispatch
- `crates/regexity_macros_impl/src/emit/plan/select.rs` — count-plan selection
- `crates/regexity_macros_impl/src/emit/plan/calibration.rs` — fitted planner coefficients

**Done when:** every held-out B8 cell selects the minimum-instruction eligible
Regexity backend or a measured dispatch over tied regime winners; no planner
choice loses to another eligible Regexity backend; every residual loss to
`regex` is automatically classified as an F3 missing-backend gap; and a change
cannot improve aggregate instructions by introducing a new losing cell or
worsening the current maximum deficit.

**See also:** F3, B8, B10

---

<a id="p20"></a>
### P20 — Eliminate indexed Pike Count overhead at assignment-marker boundaries

**Area:** capture-free indexed Pike Count, `helpers/search.rs`, `helpers/nfa.rs`, `emit/regex.rs` · **Priority:** Critical · **Effort:** Medium

Resume with AST/HIR-union training index **1022**:
`(?:\w="[^"]*"|\w=\w|\w)+` in the Rust dialect. The retained
`unicode-local-class-v1` already skips exact local class spans, while marker
boundaries use the reusable indexed workspace. The remaining ASCII-prose
case costs **3,891,269 net instructions versus 1,845,037 for `regex`**
(2.109047 times the reference). It is the sole reference deficit among the
13 original regimes; pattern text wins at 67,817 versus 205,411. These are
matched-reference measurements, not interchangeable with the separate
incremental before/after replay. All regimes finish within the original
screening budget, but the full corpus has not been refreshed on this tree.

Attribute the remaining marker-boundary interpreter work before changing it.
Investigate whether a proven bare-class prefix can be consumed before
entering the workspace, with explicit search-origin, assertion, thread-reset,
priority and UTF-8 proofs. No such prefix optimization is implemented at the
handoff. Use structural admission, not corpus-index or exact-pattern checks.
The existing shortcut requires a capture-free, greedy, minimum-one unbounded
choice with a bare scalar class; each other branch starts with one scalar
of that identical class followed immediately by the same excluded ASCII
marker. A boundary without the marker proves an exact whole span; a marker
boundary does not. Preserve unsuccessful/unclosed quoted-tail fallback.

- `crates/regexity_macros_impl/src/emit/regex.rs:28888` —
  `nfa_class_run_span_shortcut`, structural admission and lowering
- `crates/regexity/src/helpers/search.rs:378` —
  `count_spans_indexed_shortcut` and inline first-search preparation
- `crates/regexity/src/helpers/search.rs:400` —
  out-of-line `count_prepared_spans_indexed`, lazy per-Count workspace
- `crates/regexity/src/helpers/nfa.rs:507` — indexed span execution
- `crates/regexity/tests/direct_pike_start_scan.rs` — public regression surface
- `PERF-PLAN.md:3198` — retained local-run proof and remaining attribution

**Baseline to preserve:** under `ARTIFACTS`,
`unicode-local-class-v1-final-validation.json` has SHA-256
`ecf27c96c0c0ed7e2aae0efc9e78ba922c04b132cc59a6de51ef9c2a2509c720`.
It binds ten source snapshots, binaries and 7,678 evidence files; the ten
sources matched the working tree and all evidence paths existed at recovery.
The prior workspace baseline is `unicode-span-workspace-v4-final-validation.json`.
Use `fresh-unicode-local-class-v1-after` and
`unicode-local-class-v1-primary` as immutable retained binaries.

**Evidence map:** `unicode-local-class-v1-reference/summary.json` contains
the 13 reference comparisons; `unicode-local-class-v1-cold/summary.json`
contains incremental cold comparisons; `unicode-local-class-v1-targets/summary.json`
contains 36 targets; `unicode-local-class-v1-floor/summary.json` and
`unicode-local-class-v1-floor-plans.tsv` cover eight assignment-boundary
controls and the 4,096-byte dispatch proof.
`unicode-local-class-v1-final-controls.json`,
`unicode-local-class-v1-protected/summary.json`, and
`unicode-local-class-v1-303/summary.json` bind the wider envelopes.
Standalone sources and collectors are in the same directory:
`unicode-local-class-v1-{codegen,parity,workspace}.rs`,
`unicode-prefix-count.rs`, `evaluate-unicode-local-class-v1.py`,
`measure-unicode-local-class-v1-cold.py`,
`promote-unicode-local-class-v1.py`, `refresh-protected-promotion.py`,
`refresh-historical-303.py`, and `retain-unicode-local-class-v1.py`.
Treat stage scripts as recipes: create a new stage/output namespace and
update source/binary bindings rather than rerunning them over immutable
results or reusing cached Callgrind output.

**Promotion contract:** preserve 303/303 strict historical instruction wins;
all 1,992 protected and 3,934 preceding scoped cells must pass the unchanged
per-cell `after <= before * 1.05` gate. The latest protected maximum ratio
is 1.034014, not a zero-regression claim. Preserve the 36 targets, all 13
original regimes, eight assignment-boundary controls, four tiny forced-NFA
first-search rejects, and actual automatic/forced/rerouted Count wiring.
Keep minimum-length/global guards before allocation, the 4,096-byte primary
boundary, ordinary/captured/direct/legacy/reverse walkers, nullable progress
and conservative complexity metadata intact. B10 specifies measurement.
T1 specifies parity exclusions; do not weaken either contract to promote.

**Done when:** the marker-boundary loss has a structurally proven Count
implementation that uses no more net instructions than `regex` in every
original regime, passes all retained promotion/parity controls, and records
fresh source-bound evidence without changing unrelated operation semantics
or dispatch boundaries.

**See also:** P17, P18, B7, B10, B11, B12, T1

---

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

Implement this on the authoritative portfolio and linear NFA floor interfaces,
which ensure a cache miss, unsupported search mode or exhausted lazy-DFA
budget has somewhere reliable to continue. Build forward and reverse programs
from the same normalized automaton representation used by the reverse engine. Generate direct
hot-state transitions where attributed benchmarks prove a strict advantage, retain a bounded
table/cache for the cold remainder, and include cache initialization, clearing
and miss handling in the planner's total-work model.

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
2. The authoritative portfolio selects over a universal bounded floor.
3. One-pass, reverse and F2 add specialized engines without
   displacing independently better literal, class, bit-parallel or generated
   control-flow plans.
4. The operation portfolios, calibrated total-work model and adaptive dispatch select by operation,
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

Compile-time construction is excluded from the runtime comparison for both
engines: `regex` may build its automaton before the measured region just as
Regexity builds at compile time. Regexity's runtime advantage must therefore
come from stronger specialization, static dispatch, eliminated
pattern-dependent checks and fewer retired instructions in the operation
itself, not from charging `regex` for construction.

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

---

<a id="f4"></a>
### F4 — Capture source line and column locations when reading a DOM

**Area:** DOM ingestion and node metadata · **Priority:** Medium · **Effort:** Medium

Record each parsed DOM node's source line and column during ingestion and make
that location available to callers, so diagnostics can point back to the
original input rather than only identifying a node.

**Done when:** callers can retrieve source line and column locations for parsed
nodes; the indexing convention and treatment of nodes without source locations
are documented; and checks cover multiline input, newline variants and
multibyte characters.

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
overfitting. P17/B11 identify the last complete source-bound discovery snapshot;
its losses are not current-tree instruction verdicts. Extend the differential workflow with a
reducer that shrinks both pattern and haystack while preserving correct
answers, the selected-plan family and the instruction deficit. Cluster failures
by reduced cause and generated-plan identity so one generic fix closes every
equivalent corpus witness.

- `crates/regexity_fuzz_tests/src` — existing differential infrastructure
- `crates/regexity/benches/codegen_cases.rs` — compact generated-case corpus
- `tools/expression-bench/results/outliers.json` — real-world wall-clock losses
  awaiting deterministic reduction

**Done when:** one command reduces a Regexity-versus-`regex` loss to a stable
pattern/haystack pair, preserves a configurable minimum deficit and execution
plan over repeated Gungraun runs, and every future B2 or B7 failure is minimized
or linked to an existing minimized cause. The reduction queue is ordered by
losing-cell count, worst absolute deficit, total deficit and worst ratio, and
includes at least one witness for each dominant fresh expressions-corpus
family: null-strategy long scan, 65,536-byte dispatch cliff, broad greedy
prefix, numeric-token search, captured repetition, dense candidate stream and
homogeneous class-run miss.

**See also:** P17, P18, B2, B7

---

<a id="b7"></a>
### B7 — Gate the expressions corpus against competitive and complexity cliffs

**Area:** `tools/expression-bench`, Gungraun gate, nightly CI · **Priority:** Critical · **Effort:** Large

The last complete Rust-only screening snapshot has zero answer mismatches,
four timeouts and 198,939 complete Count comparison pairs; P17/B11 carry its
source and threshold qualifications. Native-dialect outcomes and older
partial sweeps are separate evidence. The existing gate can miss an entire slow algorithm
family and lets numerous small wins conceal a smaller number of catastrophic
instruction deficits.

Build a two-level gate. The nightly wall-clock sweep runs the complete corpus,
checks answers, records selected plans and detects new losses using both ratio
and absolute-time thresholds. Every distinct loss family is reduced by B5 and
promoted to a deterministic Gungraun tier. The deterministic tier is blocking
and compares identical pattern, haystack, operation, compiler and CPU backend
against `regex`.

Judge the deterministic tier by net retired instructions after subtracting the
same empty-harness baseline from both engines. The hard acceptance rule has no
ratio tolerance: Regexity may not retire more instructions than `regex`.
Maintain the global deficit tuple in P19's lexicographic order and reject any
change that introduces a new losing cell, even if aggregate instructions fall.
Ratios and wall time remain discovery and prioritization signals, never a
waiver from instruction dominance.

Keep the nightly run bounded and actionable: shard the full-corpus compile and
single-regime answer check across workers; run the full geometric regime matrix
over all promoted families plus a rotating corpus partition; enforce per-case
and total wall-clock budgets; and publish which partition remains. Store the
current timeout witnesses in a checked-in
`tools/expression-bench/timeout_cases.txt` fixture so T2 and this gate refer to
one exact set rather than separate narrative counts.

Use geometric haystack sizes and separate hit, miss, sparse-candidate,
dense-candidate, homogeneous and Unicode regimes. A tiny reference denominator
must not create noise: require an absolute instruction deficit as well as a
ratio for triage. Conversely, a timeout or superlinear slope is always blocking
regardless of ratio. Store the selected backend and size-dispatch arm beside
every measurement so a changed plan cannot masquerade as noise.

**Done when:** zero supported corpus expression panics, mismatches or times out;
no deterministic promoted operation cell retires more net instructions than
`regex`; a new wall-clock loss automatically enters the reduction queue; the
gate rejects a deliberately reintroduced every-position end-anchor scan, an
unbounded captured loop and a planner change that trades one new loss for
several wins; and the baseline records compiler, CPU backend, operation,
selected plan and empty-harness subtraction. The nightly workflow has an
explicit worker count, per-case deadline and total wall-clock target, and
reports complete fixture/family coverage even when the rotating discovery
partition is partial.

**See also:** P17, P18, F3, B5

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
the planner's coefficients from training cells and reserve disjoint validation cells;
do not tune and certify on the same patterns.

Record both the selected plan and the minimum-instruction forced backend as the
cell's lower envelope. Classify every selected loss immediately: another
Regexity backend winning is a P19 planner defect, while all eligible Regexity
backends losing is an F3 implementation gap. This classification must be
machine-generated rather than inferred from a primary strategy name because
operations such as count select independently.

Use the conservative transitive AST/HIR union for training selection, not
lexical-only families or an OR of standalone quarantine flags. The exposed
source-selected partition is not sealed validation: create independent sealed
families before certifying unseen-pattern generalization. Preserve parser
failures and the existing quarantine, including class/repeat coarsening
limitations. `MeasuredHeldOut` must denote an actual independently validated
fit; `LoweringDerived` estimates and offer-order protection are not empirical
calibration. Revalidate fits when emitted algorithms or environments change.

Use the authoritative forcing interface; B8 must not implement a second backend-selection
bypass. Compare structurally estimated and actually emitted code size for every
forced lowering and gate their error alongside runtime-cost prediction.

**Done when:** every pair of portfolio members has measured crossover cells or
a proof that one dominates; every runtime threshold has measurements on both
sides; every cell publishes its forced-backend lower envelope and
planner-versus-implementation classification; predicted and measured winners
agree on held-out cells within the documented tolerance; calibration refuses
coefficients that select a worse complexity class outside a bounded band; and
all matrix inputs and outputs are reproducible from one command. The code-size
estimator stays within a stated error tolerance on held-out candidates.

**See also:** P19, F3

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

Use the authoritative forcing interface for both Regexity forms so the comparison cannot
silently select a different backend.

The generated form should remove pattern-dependent loads and branches, but it
can lose through instruction-cache growth, inlining, register pressure or
larger binaries. Select direct code only below measured state/size thresholds;
larger programs retain compact tables or a hybrid with generated hot states.

**Done when:** the NFA, one-pass, reverse and F2 backends each have an
attributed generated-versus-table comparison; direct code is selected only
where it has a strict deterministic advantage after code-size and setup costs;
every threshold is fed into the planner cost model and B8; and no TODO
acceptance criterion relies on code generation being intrinsically faster
without a measurement.

**See also:** F2, F3, B8

---

<a id="b10"></a>
### B10 — Measure net retired instructions for every public search operation

**Area:** Gungraun harness, operation-specific generated entry points, CI baselines · **Priority:** Critical · **Effort:** Large

The expressions sweep primarily times complete match counting, which cannot
establish instruction dominance for a caller that needs only `is_match`,
`find`, or captures. Build independent deterministic matrices for `is_match`,
`find`, `captures` and complete non-overlapping match counting. Each comparison
must use identical haystacks and answer checks, construct both engines outside
the measured region, black-box inputs and outputs, and subtract an equivalent
empty harness so process and wrapper instructions do not decide close cells.

- `crates/regexity/benches/instruction_baseline.py` — checked-in instruction baselines
- `crates/regexity/benches/performance.rs` — unified benchmark workloads
- `tools/expression-bench/src/main.rs` — expression-corpus operation runner

**Done when:** every promoted reduction and rotating corpus cell records net
retired instructions for each operation both engines support; each operation
has an exact no-loss gate plus F3's strict-advantage gate; construction and
harness instructions are excluded symmetrically; answer mismatches fail before
instruction results are accepted; and every record identifies the compiler,
CPU backend, operation, selected plan and generated dispatch arm.

**See also:** F3, P19, B7, B8

**Resume measurement protocol:** for Count, collect one cold public call in a
fresh process inside an exported, non-inlined named boundary, and subtract
the equivalent empty boundary. Exclude haystack creation, reference
compilation and startup symmetrically; include lazy initialization performed
by Count. Replay immutable before/after binaries from the same executable
pathname, verifying archive hashes. Matching `argv[0]` alone is insufficient.
Store separate outputs and exact arguments, region, source and environment
bindings; reuse evidence only with complete binary/path/argument/region
identity. Whole-process subtraction is not a proxy for named-region tiny
Count measurements. The original 13-regime cold attribution is separately
bound evidence; never mix its process totals with named-region results.

The retained environment is x86_64 WSL2, AMD EPYC 7763, nightly-2026-05-30
(`rustc 1.98.0-nightly`, commit `6368fd52c`), Valgrind 3.26.0,
gungraun-runner 0.19.4, empty `RUSTFLAGS`, `regex` 1.13.1 and
`regex-syntax` 0.8.11. Use the standalone tool's fat-LTO, one-codegen-unit
`primary-calibration` profile for its attribution binaries. An isolated
toolchain is available at `ARTIFACTS/recovery-rustup`; verify the compiler
and linked runtime capability, not just the requested forcing label.
Corpus-free compilation uses `EXPRESSION_BENCH_LEN=0` with
`--manifest-path tools/expression-bench/Cargo.toml`. Detailed harness commands
are in `tools/expression-bench/README.md`.

The 5% before/after promotion tolerance protects historical behavior; it does
not relax B7's no-loss, F3's strict-win or B2's 15%-advantage reference targets.
Do not rewrite `instruction_baseline.json` to turn a failing comparison into
a passing gate. Preserve archived baselines and rejected evidence separately.

---

<a id="b11"></a>
### B11 — Refresh and classify the complete current-source Count corpus

**Area:** `tools/expression-bench`, source-bound AST/HIR inventory · **Priority:** Critical · **Effort:** Large

The last complete sweep in `ARTIFACTS/credential-seed-current-corpus` predates
the current indexed Pike and Count guards. Rebuild a complete isolated sweep
before publishing current losses or an overall improvement ratio.
`credential-seed-current-corpus-validation.json` binds its original source,
corpus and flags: 16,728 expressions, 15,307 Rust-compatible compilations,
15,303 complete expressions, 1,421 not-applicable expressions, 198,939
matched pairs, 29,735 wall-clock losses across 8,730 expressions, and no
answer mismatch, runtime process failure or shard-driver failure.
Partial measurements from timeout indexes **955, 1022, 3504 and 15712**
are excluded. Index 1022 is training and now completes isolated retries;
955 is source-selected holdout, and 3504/15712 are quarantined. Do not tune
on the latter three by treating them as new training witnesses.

Freeze source, corpus, toolchain, machine and flags throughout the new sweep
and its same-outcome structural projection. Use a new output directory;
`--resume` is valid only with identical provenance. Budget disk and compute
before launch: the previous sweep required recovery from disk exhaustion.
Prepare documentation first because the runner fingerprints the dirty tree,
including untracked files; do not edit it mid-sweep.

From the repository root, with the verified pinned toolchain selected:

```bash
EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS=2 \
  python3 tools/expression-bench/run.py --rust-only --batch-size 32 \
  --compile-timeout 300 --case-timeout-ms 2000 \
  --results-dir tools/expression-bench/results/resumed-current
```

Choose a fresh directory if that path exists. Export both families into this
same evidence directory, then classify explicitly:

```bash
EXPRESSION_BENCH_LEN=0 cargo run \
  --manifest-path tools/expression-bench/Cargo.toml --bin inventory-families \
  -- expressions.json \
  > tools/expression-bench/results/resumed-current/hir-families.ndjson
EXPRESSION_BENCH_LEN=0 cargo run \
  --manifest-path tools/expression-bench/Cargo.toml --bin inventory-ast-families \
  -- expressions.json \
  > tools/expression-bench/results/resumed-current/ast-families.ndjson
python3 tools/expression-bench/inventory.py \
  tools/expression-bench/results/resumed-current \
  --families tools/expression-bench/results/resumed-current/hir-families.ndjson \
  --ast-families tools/expression-bench/results/resumed-current/ast-families.ndjson \
  --output tools/expression-bench/results/resumed-current/ast-hir-inventory.tsv
```

Preserve schema `rust-ast-hir-coarse-union-v1`: the prior complete structural
screen has 3,033 training, 8,888 quarantined, 3,848 source-selected holdout,
931 non-holdout syntax failures and 28 non-holdout semantic failures.
These are coarse, exposed partitions, not sealed holdouts. Consult
`credential-seed-current-corpus/current-loss-cases.tsv`,
`ast-hir-inventory.{json,tsv}`, `provenance.json`, `compile.ndjson`,
`runtime.ndjson` and `summary.json`, plus the sibling
`credential-seed-current-structural` exports, for exact previous bindings.

Keep historical `loss_cases.tsv`, rejected partial R1, frozen R2 and the
303-cell historical suite separate. R2's 37 generated-support failures were
repaired; preserve their old outcomes rather than rewriting historical
evidence. Review current rejection/compile-failure/timeout categories before
updating repository corpus outcomes. Do not treat partial cells, unsupported
syntax, timeouts or structural-only exports as wins.

**Done when:** all 16,728 current-source outcomes and complete Count regimes
are provenance-bound, both AST/HIR exports classify those same outcomes,
every failure/timeout is explicit, and a separately named complete loss
inventory feeds B5 without relabeling historical or partial evidence.

**See also:** P17, P18, P20, B5, B7, B8, B12, T2

---

<a id="b12"></a>
### B12 — Preserve portable, reproducible performance campaign evidence

**Area:** benchmark evidence, standalone collectors and immutable source/binary archives · **Priority:** High · **Effort:** Medium

P20's baseline, collectors and measured corpus bindings currently depend on
the external `ARTIFACTS` directory rather than repository-contained recipes
and a portable artifact archive. A future machine/session cleanup could
leave a usable backlog but no reproducible promotion baseline. Preserve
the required source snapshots, before/after binaries, collector/proof
sources, raw reports, manifests and transitive dependencies before removing
session storage. Do not copy thousands of benchmark outputs into TODO.md or
replace their exact evidence with prose.

Start from `unicode-local-class-v1-final-validation.json`,
`unicode-span-workspace-v4-final-validation.json` and
`credential-seed-current-corpus-validation.json`; each contains hashed
dependencies. The latest manifest covers historical/protected/scoped
envelopes as well as the target. Separate retained stages from rejected
experiments and preserve the latter's rejection reasons. Extract reusable
recipes without absolute home paths or stale hard-coded `.rlib` identities.
If original evidence is unavailable, regenerate source-bound baselines and
state that they are new measurements, not recovered historical evidence.

**Done when:** a documented archive location and reproducible collector
recipes let a fresh checkout/environment recover or regenerate every
required promotion envelope, verify hashes and source/environment bindings,
and continue P20/B11 without access to conversation history or the original
session directory.

**See also:** P20, B10, B11

## Testing

<a id="t1"></a>
### T1 — Force every eligible backend through the differential oracle

**Area:** `regexity_fuzz_tests`, backend forcing, generated-operation tests · **Priority:** Critical · **Effort:** Large

Planner tests that observe only the chosen backend leave unselected candidates
untested, while ordinary semantic tests cannot tell which backend ran. Add a
test-only forcing interface at the authoritative selection boundary. For
each generated pattern, enumerate every eligible backend and size-dispatch arm,
execute every operation it claims to support, and compare spans, captures,
replacement output, split output and empty-match advancement with the semantic
oracle.

Cross-check operation-specific state layouts and backend decline reasons. The
same pattern must be exercised with capture-free, capture-reading and
capture-publishing operations so erasure/replay mistakes cannot hide. Keep
`regex` and `fancy-regex` as development-only oracles; production remains
independent.

For the P20 continuation, retain bounded checks for default/forced NFA,
Count, IsMatch, complete Find iteration and every capture slot; cover byte
mode/invalid UTF-8, Unicode, class-first alternative ordering, empty
assignment tails, repeated prose, multiple markers and unclosed quotes.
Retain indexed forward/tagged/reverse runtime checks, stamp rollover,
residual-thread clearing, first-search preparation, nullable progress and
ordinary-workspace versus shortcut comparisons.

The Unicode campaign has **19 independently confirmed pre-existing word-table
differences** from the reference: exclude only those exact scalars from
reference parity and verify existing Regexity membership separately.
The 384 nullable-loop screens include 263 capture comparisons that already
differ from the reference in both baseline and optimized versions; they
establish baseline preservation, not reference conformance. Preserve these
distinctions and the exact lists in `ARTIFACTS/unicode-prefix-parity-v3.stderr`,
`unicode-prefix-baseline-check-v2.stdout`,
`unicode-emission-owned-loops-before.stdout` and the latest validation
manifest. Any new mismatch blocks promotion; do not broaden exclusions.

**Done when:** every eligible backend/operation pair can be forced; the corpus
and generated fuzz pool compare all forced answers; intentionally wrong
greediness, branch priority, capture layout and empty-match advancement each
fail a targeted oracle test; and a backend cannot advertise support without
being included automatically.

**See also:** P19

---

<a id="t2"></a>
### T2 — Check geometric runtime growth for every fallback family

**Area:** complexity regression harness, nightly CI · **Priority:** Critical · **Effort:** Medium

Answer parity cannot detect a matcher that becomes quadratic or exponential.
For every backend and fallback family, generate adversarial matching and
non-matching haystacks at geometric sizes, measure net retired instructions,
and fit the observed growth against the backend's declared complexity bound
and the corresponding `regex` instruction slope.
Include nullable loops, ambiguous alternations, greedy and lazy wildcards,
captures, lookaround, prefilter-candidate retries, end anchors and homogeneous
class runs.

Use instruction ratios between adjacent sizes rather than wall-clock deadlines
for the primary verdict. Deadlines remain an emergency ceiling. A bounded
small-input CPS arm is tested only through its declared maximum size and must
hand off to a linear/bounded arm immediately above it.

**Done when:** every selectable backend has adversarial geometric witnesses;
the gate fails when observed growth exceeds its declared bound plus tolerance;
the gate fails when Regexity's instruction slope exceeds `regex`;
every future persistent timeout maps to a covered family; and injecting a
quadratic every-start retry or haystack-depth recursion is detected before the
full corpus sweep.

**See also:** P18, B7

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
