# TODO

Outstanding work on `regexity`. This file answers exactly one question: what is
still worth doing to this codebase? Work that is finished and work that was
considered and rejected are both **deleted** — they live in the git history, and
if a rejection needs to be remembered it belongs in
[DESIGN.md](DESIGN.md), not here. Everything below is actionable.

## Contents

### Conformance

- [CON1](#con1) — Implement legacy octal escapes in the JavaScript dialect
- [CON2](#con2) — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

### Competitive feature gaps

- [CFG1](#cfg1) — Add one-pass multi-pattern match iteration with pattern IDs and spans

### Features

- [F1](#f1) — An API that reports a pattern's performance characteristics
- [F2](#f2) — Add a bounded lazy DFA for patterns that exceed the eager state cap
- [F3](#f3) — Add a competitive floor for patterns without a predicted advantage

### Benchmarks

- [B1](#b1) — Compare Regexity with PCRE2/JIT and RE2 through rebar
- [B2](#b2) — Bring every supported rebar workload to a 15% instruction advantage
- [B3](#b3) — Benchmark pattern and haystack regimes rather than named cases alone
- [B5](#b5) — Minimize every newly discovered differential performance loss

### Maintainability

- [M1](#m1) — Re-evaluate the crate boundaries for downstream performance and convenience

## Conformance

<a id="con1"></a>
### CON1 — Implement legacy octal escapes in the JavaScript dialect

**Area:** `regexity_macros_impl` parser, `Dialect::JavaScript` · **Priority:** Medium · **Effort:** Small
**Guideline:** [ECMA-262 Annex B.1.2.1, *Regular Expressions Patterns*](https://tc39.es/ecma262/#sec-patterns-annexB) (must, for a non-`u` pattern) · **Confidence:** High
**Scope:** sampled — 3 escape forms probed against `node`, 2 disagree

In a JavaScript `RegExp` without the `u` flag, `\` followed by decimal digits is
a backreference **only if** its value is at most the number of capturing groups
in the pattern; otherwise Annex B re-reads it as a `LegacyOctalEscapeSequence`.
We implement only the first half of that rule, so a pattern that is legal and
well-defined in every browser is either mis-parsed or rejected outright.

The crate already has the machinery: `RegexOptions::OCTAL` selects octal
interpretation, and `parser_tests.rs` pins that `\141` is `'a'` under `OCTAL` and
that `(a)\1` stays a backreference. What is missing is that JavaScript's rule is
not a flag — it is conditional on the group count, so `\1` is a backreference and
`\11` is octal *in the same pattern*.

Probed against `node` v22:

- `\101` — node matches `"A"`; we **reject the pattern** with "reference to
  undefined group number". A compile error is the worse failure mode: it is not a
  wrong answer, it is a pattern the user cannot express at all.
- `()()()\11` on `"\t"` — node matches the tab (3 groups, so `\11` is octal 11 =
  U+0009); we return no match.
- `\0` (NUL) and `(a)\1` both agree, so this is specifically the
  `DecimalEscape`-overflows-the-group-count path, not octal handling in general.

Found by the differential fuzz sweep, whose `corpus_sweep_node` mismatch on
`^(?<!…)\11?|([ab0])…` reduces to exactly this; the disagreement reproduces on
commits long predating that run, so it is not a regression.

- `crates/regexity_macros_impl/src/parser_tests.rs:43` — the existing `OCTAL` tests
- `crates/regexity_macros_impl/src/regex_builder.rs:331` — where `OCTAL` is set
- `crates/regexity_macros_impl/src/dialect.rs:134` — `Dialect::JavaScript`

Note that the group count is only known once the whole pattern is parsed, so
this needs either a second pass or a deferred decision on each numeric escape —
which is the reason it was not simply a flag in the first place.

**Done when:** in the JavaScript dialect without Unicode mode, a numeric escape
greater than the pattern's capturing-group count parses as a legacy octal escape
rather than erroring; `\101`, `()()()\11` and the `\8`/`\9` identity-escape cases
agree with `node`; and Unicode mode still rejects them, as the spec requires.

---

<a id="con2"></a>
### CON2 — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

**Area:** `crates/regexity_fuzz`, `crates/regexity_macros_impl` (`Dialect::Rust`) · **Priority:** High · **Effort:** Large
**Guideline:** [`regex_automata::MatchKind::LeftmostFirst`](https://docs.rs/regex-automata/latest/regex_automata/enum.MatchKind.html#variant.LeftmostFirst) (must), [`regex` crate §Unicode](https://docs.rs/regex/latest/regex/#unicode) and [§Syntax](https://docs.rs/regex/latest/regex/#syntax) (must) · **Confidence:** Medium
**Scope:** not assessed — no enumeration of the axes exists, so the occurrence count is unknown

`Dialect::Rust` exists to *be* the `regex` crate: `regexity_fuzz` declares its
oracle as `Oracle::InProcess("regex")` on the grounds that both are RE2
semantics. That is a strong claim, and it is only as strong as the set of
behaviours the sweep actually observes. Nothing in the repository enumerates
what that set is, so the claim is currently supported wherever the generator
happens to reach and unsupported everywhere else, with no way to tell the two
apart.

What *is* verified is genuine and worth stating precisely. The differential
sweep compares ten observable results per case — `is_match`, `find`,
`find_iter`, `captures`, `captures_read`, `replace`, `replace_all`, `replacen2`,
`split` and `splitn3` — against the linked `regex` crate:

- `crates/regexity_fuzz/src/external.rs:199` — `"Rust" | "Go" => Oracle::InProcess("regex")`
- `crates/regexity_fuzz/src/lib.rs:184` — `Snap`, the snapshot the two engines must agree on field by field
- `crates/regexity_fuzz/src/external.rs:232` — `BYTE_ORACLE`, the same engine over `&[u8]`

**Right to left is the known hole, and it is a hole by construction.**
`RegexBuilder::right_to_left` is orthogonal to `Dialect`, so
`Dialect::Rust` with `right_to_left(true)` is expressible — and the `regex`
crate has no right-to-left mode, so there is no answer to compare against. The
suite says so itself rather than pretending otherwise:

- `crates/regexity_macros_impl/src/regex_builder.rs:281` — the `right_to_left` knob
- `crates/regexity_fuzz/src/external.rs:225` — `RTL_ORACLE` is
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

**See also:** CON1 (the same question answered for the JavaScript dialect, where
it found a real deviation)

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

**Done when:** regexity can execute all three rebar multi-pattern workloads with
one combined scan, returns pattern IDs and spans matching the
`regex-automata`/rebar oracle, has targeted tests for ordering, overlaps, empty
matches, Unicode and arbitrary byte haystacks, and includes fresh rebar and
callgrind comparisons against `rust/regex`.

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
### F2 — Add a bounded lazy DFA for patterns that exceed the eager state cap

**Area:** `regexity_macros_impl::dfa`, generated DFA runtime · **Priority:** Critical · **Effort:** Large
**Regime:** runtime and build time · **Evidence:** Measured

Patterns such as the rebar `url` workload exceed any practical eager
determinization budget and therefore fall back to the generated backtracker.
Raising the eager state cap is not viable because determinization can grow
exponentially. Add a bounded lazy transition cache that preserves leftmost-first
semantics, has an explicit memory ceiling, and falls back without hanging the
compiler or changing answers.

The remaining boundary is the corpus that cannot be fully determinized:

- `crates/regexity_macros_impl/src/dfa/determinize.rs` — eager state construction and cap
- `crates/regexity_macros_impl/src/dfa/mod.rs` — DFA qualification and fallback
- `crates/regexity/src/helpers/dfa.rs` — generated table-driven runtime
- `crates/regexity/docs/DESIGN.md` — eager-DFA design and capacity measurements

**Done when:** patterns that exceed the eager state cap can use a bounded lazy
DFA, with the engine choice visible in `CodegenFacts` and the differential
corpora passing unchanged.

**See also:** F1 (should report the engine chosen), B1

---

<a id="f3"></a>
### F3 — Add a competitive floor for patterns without a predicted advantage

**Area:** generated matcher backends, optional `regex-automata` integration · **Priority:** High · **Effort:** Large

Regexity should never knowingly generate a matcher slower than `regex` for a
supported regular pattern. At minimum it can emit calls to the same backend or
generate the same automaton and therefore match its performance; where
build-time knowledge can remove data indirections, bake transitions into
control flow, specialize captures or select a better prefilter, it should beat
that floor. The compiler needs an explicit competitive backend for patterns
where static analysis cannot predict that a custom strategy improves on it.

This should normally be a compile-time choice. Running both engines for every
query would consume the margin it is meant to protect, while a bounded adaptive
choice is acceptable only if B3 shows its sampling cost is recovered.

- `crates/regexity_macros_impl/src/emit/regex.rs` — backend selection
- `crates/regexity/src/helpers/dfa.rs` — existing table-driven runtime backend

**Done when:** every supported regular pattern can select a backend whose
generated scan is instruction-equivalent to or faster than `regex`; the choice
is visible through `CodegenFacts`; B2 has no loss; and custom strategies remain
selected only where they demonstrate a strict instruction advantage.

**See also:** B2, B3

---

## Benchmarks

The remaining items broaden competitive coverage, make strategy calibration
systematic, and add gates for paths not protected by the current suites.

<a id="b1"></a>
### B1 — Compare Regexity with PCRE2/JIT and RE2 through rebar

**Area:** `tools/rebar`, `crates/regexity/docs/PERF.md` · **Priority:** High · **Effort:** Medium

No maintained result compares the generated matchers with `pcre2/jit` or
`re2`. Run the supported curated runtime workloads against both engines,
preserving identical patterns, flags, haystacks and expected-answer checks.
Report unsupported patterns explicitly and keep compile-time cost separate,
because rebar's runtime `compile` model does not represent Regexity's build-time
compilation.

- `tools/rebar` — generated Regexity adapter and supported-case inventory
- `tools/rebar/rebar_icount_baseline.tsv` — current `rust/regex` comparison
- `crates/regexity/docs/PERF.md` — destination for the cross-engine result

**Done when:** `rebar measure` runs a `regexity` engine over the `curated` set
against `pcre2/jit` and `re2`, answer mismatches fail, unsupported patterns are
listed with reasons, and wins and losses are summarized in `PERF.md` with engine
versions, host details and corpus limitations.

**See also:** F1 (reports the compiler decisions that would explain any loss)

---

<a id="b2"></a>
### B2 — Bring every supported rebar workload to a 15% instruction advantage

**Area:** rebar runner, Callgrind harness, CI performance gate · **Priority:** High · **Effort:** Medium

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

- `tools/rebar/rebar_icount_baseline.tsv` — per-workload instruction ratios and strategies
- `tools/rebar/icount.sh` — differential runner and regression check

**Done when:** every supported curated runtime case verifies identical answers,
and the gate fails unless Regexity uses at least 15% fewer retired instructions
than `rust/regex`.

**See also:** B1

---

<a id="b3"></a>
### B3 — Benchmark pattern and haystack regimes rather than named cases alone

**Area:** benchmark generation, strategy calibration corpus · **Priority:** High · **Effort:** Large

Named rebar cases are regression fixtures, not enough data for a general cost
model. Build a generated matrix varying pattern structure, literal count and
length, overlap, repetition bounds, captures, anchoring and Unicode together
with haystack length, alphabet, match density and success/failure position.
Each cell should run both Regexity and `regex` with deterministic instruction
counts so thresholds describe a regime instead of overfitting one corpus file.

- `crates/regexity/benches/codegen_cases.rs` — generated case precedent
- `crates/regexity/benches/suite.rs` — shared benchmark case representation

**Done when:** the matrix covers every selectable regular-pattern strategy and
its boundary values; includes dense-hit, sparse-hit and miss haystacks;
produces comparable Regexity/`regex` instruction counts; and calibrates the
strategy thresholds.

**See also:** F3

---

<a id="b5"></a>
### B5 — Minimize every newly discovered differential performance loss

**Area:** performance differential tooling, regression corpus · **Priority:** Medium · **Effort:** Medium

Large real-world patterns reveal losses but obscure their causes and invite
overfitting. Extend the differential workflow with a reducer that shrinks both
pattern and haystack while preserving correct answers and the instruction
deficit. The reduced reproducer becomes a permanent strategy-boundary fixture
while the original workload remains the end-to-end acceptance case.

- `crates/regexity_fuzz/src` — existing differential infrastructure
- `crates/regexity/benches/codegen_cases.rs` — compact generated-case corpus

**Done when:** one command reduces a Regexity-versus-`regex` loss to a stable
pattern/haystack pair, preserves a configurable minimum deficit over repeated
Callgrind runs, and every future B2 failure is minimized or linked to an
existing minimized cause.

**See also:** B2, B3

---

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
