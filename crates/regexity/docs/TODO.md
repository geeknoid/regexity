# TODO

Outstanding work on `regexity`. This file answers exactly one question: what is
still worth doing to this codebase? Work that is finished and work that was
considered and rejected are both **deleted** — they live in the git history, and
if a rejection needs to be remembered it belongs in
[DESIGN.md](DESIGN.md), not here. Everything below is actionable.

## Contents

### Correctness

*(none)*

### Conformance

- [CON1](#con1) — Implement legacy octal escapes in the JavaScript dialect
- [CON2](#con2) — Establish that `Dialect::Rust` matches the `regex` crate on every axis, not just the oracled ones

### Competitive feature gaps

- [CFG1](#cfg1) — Add one-pass multi-pattern match iteration with pattern IDs and spans

### Performance

- [P1](#p1) — Two fuzz-corpus patterns run at the sweep's reporting threshold
- [P12](#p12) — The DFA tier enumerates all 1.1M scalars for each distinct Unicode built-in
- [P13](#p13) — Measure moving reusable generated helpers into the runtime crate

### Features

- [F1](#f1) — An API that reports a pattern's performance characteristics
- [F2](#f2) — Compile a DFA for the patterns that do not need backtracking

### Benchmarks

- [B1](#b1) — Measure `regexity` against other engines with `rebar`

### Testing

*(none)*

### Maintainability

- [M1](#m1) — Re-evaluate the crate boundaries for downstream performance and convenience

## Correctness

*There are no open correctness items.*

---

## Conformance

Each of the deviations that once stood here has been either fixed or recorded in
`DESIGN.md` as a deliberate departure with its reason. Two are checked
mechanically by `crates/regexity/tests/doc_conventions.rs`.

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

## Performance

Every item here states its **regime** — *runtime* (the user's loop over haystacks; must not
get slower) or *compile time* (build cost, a lower bar) — because the two must never be
conflated. Every item also carries an **Evidence** label:

- **Measured** — the number is read from a file in this repository and cited to `path:LINE`.
- **Reasoned** — the mechanism is read from the code; the magnitude is argued, not measured.
- **Speculative** — the shape is plausible and the confirming experiment is named.

Per the project rule in the preamble, no item here may be closed on argument alone: each
names the cases that decide it. **Closing an item with numbers showing the idea does not pay
is a success, not a failure**, and the numbers should be recorded next to the code.

<a id="p1"></a>
### P1 — Two fuzz-corpus patterns run at the sweep's reporting threshold

**Area:** `regexity_macros_impl::reduce`, `emit` · **Priority:** Low · **Effort:** Medium
**Regime:** runtime · **Evidence:** Measured (cost) / Reasoned (cause)

`crates/regexity_fuzz/sweep.sh` reports any case exceeding 10 s. Two do, on a
256-byte haystack of `b`s. Every comparison still *agreed* — this is a slow
answer, not a wrong one, which is why it is Low rather than High. It is worth an
item anyway because the sweep now fails on every run for a known reason, and a
suite that is expected to fail is a suite nobody reads.

The two cases, from `REGEXITY_FUZZ_SEED=20260818 REGEXITY_FUZZ_PATTERNS=500`:

- 10009 ms, JavaScript:
  `(\d(?:(?=b?)a)|_?\w+?b*)(?=(?<!\B(?!\Ba1?0|a)|(cc|b?)[ab0](?<=0b{0,2}0{1}))|…)1|c??^a`
- 10068 ms, DotNet, `s` flag: `.*?(?<=(?<=(?>c){1}(?:0ca|bbΔ)|\D(?=c1))\w*)`

Both predate the capture-boundary atomicity work: measured in debug on a
256-byte haystack, the first takes 638 ms before that change and 612 ms after,
the second 562 ms before and 559 ms after. The sweep's 10 s is that per-search
cost multiplied across the models and haystacks in a case.

Reasoned causes, each of which names its own experiment:

- The first has a lookahead immediately after the capture, so
  `content_disjoint_from_following` has a zero-width assertion rather than a
  character class to test `b*` against and cannot prove disjointness — the loop
  stays backtrackable next to a lazy `\w+?`. **Confirm by** looking through a
  leading assertion to the first node that can consume, and re-measuring.
- The second re-enters a variable-width lookbehind containing `\w*` at every
  position `.*?` advances to. **Confirm by** counting lookbehind entries per
  search and checking whether the inner `\w*` result depends on the start
  position at all; if it does not, it is memoizable.

Decide explicitly between fixing these and tightening `gen.rs`'s bounds so the
generator stops producing them: the sweep's own message offers both, and
narrowing the generator to hide a real cost would be the wrong one.

- `crates/regexity_fuzz/sweep.sh` — the harness and its 10 s threshold
- `crates/regexity_macros_impl/src/reduce/disjoint.rs` — `content_disjoint_from_following`
- `crates/regexity/benches/icount_baseline.txt` — where a fix should show up

**Done when:** either both cases are under the threshold with the improvement
visible in a committed benchmark, or the decision to leave them is recorded in
`DESIGN.md` and the harness stops reporting them as failures.

**See also:** B1 (cross-engine measurement would say whether other engines find
these slow too)

---

<a id="p12"></a>
### P12 — The DFA tier enumerates all 1.1M scalars for each distinct Unicode built-in

**Area:** `crates/regexity_macros_impl` (`dfa/nfa.rs`) · **Priority:** Medium · **Effort:** Medium
**Regime:** build time · **Evidence:** Measured (cost and cause)

`CharClass` answers membership one character at a time and carries set
operations and named properties with no range list to read off, so
`sweep_class_ranges` recovers those ranges by testing every code point from 0
to U+10FFFF. `class_ranges` memoizes the result, but only per *distinct* class.

- `crates/regexity_macros_impl/src/dfa/nfa.rs:512` — `sweep_class_ranges`, the
  `0u32..=0x0010_FFFF` loop.
- `crates/regexity_macros_impl/src/dfa/nfa.rs:587` — `class_ranges`, the memo.
- `crates/regexity_macros_impl/src/dfa/nfa.rs:541` — the memo is a `Vec` scanned
  linearly with full `CharClass` equality, which is a second cost on top.

Measured by building each rebar pattern's NFA cold and then warm in one process:
`bibleref` takes 7.67 s cold and 3.0 ms warm, `date` 6.11 s, `noseyparker` 22 s,
`ucd-parse` 0.31 s and `unstructured-to-json` 0.47 s. The warm figure is what
the work actually costs; everything above it is sweeping. Note that this is paid
even when the tier goes on to *decline* the pattern, so a `url` that refuses
after 53 seconds spends most of that here.

Explicit ranges no longer take that path. `structural_class_ranges` now sorts
and merges their existing ranges, complements negated classes, and splits the
surrogate hole without enumerating a scalar. Its test checks both agreement
with the sweep and that the sweep counter remains zero. This was necessary but
not sufficient: `bibleref` improved only from 7.67 s to 7.32 s in a debug NFA
build because its `\pL`, `\pZ`, `\d` and `\s` built-ins still enumerate the
whole scalar space.

The remaining work is to obtain those built-ins' range sets directly (or cache
them by built-in rather than by enclosing class) and reserve the sweep for
genuine set-operation expressions with no structural representation.

**Done when:** building the NFA for `bibleref` costs under 100 ms cold and the
differential tests in `crates/regexity_macros_impl/src/dfa/tests.rs` still pass.

**See also:** F2 (this is build-time cost inside the tier)

---

<a id="p13"></a>
### P13 — Measure moving reusable generated helpers into the runtime crate

**Area:** `crates/regexity_macros_impl/src/emit`, `crates/regexity/src/helpers` · **Priority:** Medium · **Effort:** Medium
**Regime:** code size and build time · **Evidence:** Reasoned

Each compiled pattern emits its own module and function set. Some functions are
necessarily specialized to the pattern, but common control flow or utility
operations may be duplicated in every expansion when they could instead be
generic helpers compiled once in `regexity`. Moving the right functions could
reduce generated source, downstream compile time, and instruction-cache
pressure; moving the wrong ones could prevent inlining or constant propagation
and make searches slower.

- `crates/regexity_macros_impl/src/emit/emitter/state.rs:18` — `Emitter::funcs`
  accumulates the functions emitted for one matcher.
- `crates/regexity_macros_impl/src/emit/regex.rs:1148` — every accumulated
  function is inserted into the generated matcher module.
- `crates/regexity/src/helpers` — the existing home for shared runtime
  operations that generated code calls.

**Done when:** generated functions from representative simple, backtracking,
Unicode, and DFA patterns are classified as pattern-specific or reusable; the
best reusable candidates are measured both in generated-code/build cost and
runtime instructions; and helpers move into `regexity` only where the
measurements show no runtime regression.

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
### F2 — Compile a DFA for the patterns that do not need backtracking

**Area:** `crates/regexity_macros_impl` (new automaton tier), `crates/regexity` (runtime) · **Priority:** Critical · **Effort:** Large
**Regime:** runtime and build time · **Evidence:** Measured (the losses) / Reasoned (the remedy)

We are a backtracker. Every AST node becomes a function that calls its
continuation, and the call stack is the backtracking stack. That buys
backreferences, lookaround and leftmost-first semantics, and it costs us
asymptotically on any pattern where the number of alternatives is the dominant
term: cost grows with the branch count, because the branches are tried in order.

`rust/regex` is automata-based, and on exactly those patterns it can win by an
amount no constant factor can recover. The eager DFA tier has since closed the
former 22x to 31x date loss; patterns that exceed its state cap remain the
reason to pursue lazy determinization.

**The proposal is to choose the engine per pattern, at build time.** A pattern
with no backreference and no lookaround has no need of backtracking, and can be
compiled to a DFA instead. Everything else keeps the emitter it has today. This
is not a new idea in the codebase — `emit/shift_and.rs` already qualifies a
narrow shape, packs a bit-parallel NFA, and falls back when the shape does not
fit. This is that gate at full strength.

**Why a build-time DFA should beat a lazy one.** `rust/regex` determinizes
lazily because determinization can blow up exponentially and it must happen
while the program runs; it therefore pays a state-cache lookup per byte and can
have its cache cleared mid-search. We determinize during compilation, where a
blow-up costs us nothing but a fallback to the backtracker. So we can emit a
*complete* DFA as a `static` transition table in rodata: no warmup, no cache, no
miss path, no clearing. With the alphabet compressed to equivalence classes
(also computed at build time) the table stays small. This is the one place our
build-time advantage is asymptotic rather than constant, and it is the honest
answer to "we precompile everything, why are we slower".

For a pattern without captures the table replaces the emitted matcher entirely.
A captured pattern keeps those functions as a one-shot group resolver inside
the span; it no longer executes them once per candidate position.

**The parts still outstanding**, in dependency order. The automaton is built and
verified against `rust/regex`, and it is wired into codegen behind a
`SearchStrategy::Dfa` chosen at the `parsed.root` seam — see the "A DFA tier"
section of `DESIGN.md`. Packing and capture resolution now let `date` and
`bibleref` reach it; what remains is the corpus that cannot be fully
determinized:

- **Full determinization is still the capacity boundary.** Measuring each
  pattern with the caps lifted (NFA to 100M, DFA states to 200K) split the
  corpus three ways:

  | pattern | NFA | forward DFA | reverse DFA | total entries | verdict |
  |---|---|---|---|---|---|
  | `unstructured-to-json` | 291 | 424 x 33 | 172 x 33 | 19,668 | compiles today |
  | `ucd-parse` | 428 | 280 x 23 | 106 x 23 | 8,878 | compiles today |
  | `bibleref` | 9,865 | 2,668 x 121 | 7,665 x 116 | 1,211,968 | compiles in 2.4 MB |
  | `date` | 74,088 | 10,876 x 153 | 13,416 x 153 | 3,716,676 | compiles in 7.43 MB |
  | `date` (`(?i)`, as rebar runs it) | 74,088 | 11,535 x 156 | 15,009 x 156 | 4,140,864 | compiles in 8.28 MB |
  | `url` | 10,870 | did not finish in 14 min | — | — | does not determinize |
  | `noseyparker` | 117,510 | over 200K states after 625 s | — | — | does not determinize |

  So `MAX_NFA_STATES` was never the binding constraint for `date`, `url` or
  `bibleref` — all three build an NFA well inside it. Transitions are now packed
  uniformly as `u16` with bit 15 as the match flag, the state ceiling is 16,384,
  and the budget is expressed as 8.5 million emitted bytes rather than a
  representation-dependent entry count. Exact case-fold membership is proven
  exhaustively over every scalar value, so that budget admits the actual
  case-insensitive `date` pattern and `bibleref`
  without admitting either explosion. `url` and `noseyparker` do not
  determinize at any cap worth having. Nosey Parker is now handled by the
  first-byte dispatcher; closing `url` still needs a lazy DFA, not a bigger
  number.
- **Unicode `\b` fallback is complete.** The byte DFA handles ASCII haystacks
  and returns `Quit` for non-ASCII input, where the generated backtracker takes
  over. Span-only APIs retain the DFA path; capture APIs use the backtracker
  directly because Veryl's dense capture workload measured 69.5 billion
  instructions through DFA-plus-resolution versus 9.90 billion through the
  backtracker. The latter also beats `rust/regex`'s 12.27 billion instructions
  on the exact rebar pattern and haystack.
- **A measured `MIN_ALTERNATION_FOR_DFA`.** The gate is 16 alternation branches,
  chosen so that the whole icount suite is unmoved — an upper bound that is
  safe, not one that is known to be the point where the table starts winning.
  Choosing "no prefilter" instead regressed 36 cases, `class/dense` by 39x,
  because `StartOpt::FirstSet` is a vectorized byte-set scan and not the absence
  of one. Widening the gate the *other* way — admitting a run of two or more
  unbounded repeats, which is the second shape whose per-position cost is
  unbounded — was tried and reverted: it took `.*.*=.*` and made it 36% to 42%
  worse because a table walk still reads every byte.

  What the gate is *not* short of any more is evidence that the tier is worth
  selecting at all. `dfa/wide-alternation` in
  `crates/regexity/benches/icount_baseline.txt` measures the twenty-branch shape
  over the `Digits` corpus, and with `MIN_ALTERNATION_FOR_DFA` raised out of
  reach so the same source takes the backtracker instead, the same case costs
  4,179,185 instructions against the table's 1,048,253. **The table is 4.0x
  faster at twenty branches**, and `03-date` has 990. The tier's problem is
  reach, not merit. `dfa/captured-date` and `dfa/captured-date-bytes` additionally
  guard the actual rebar shape: captures are present, but the measured operation
  asks only for whole-match spans.
- **Refusal reasons**: `\Z`, `BolCrlf`, `EolCrlf`, `BolAny`, `EolAny` and
  `EndZAny` are all declined as `TooLarge`, which is a lie about why.

**Captures use the standard two-phase split.** Whole-match APIs return the DFA
span directly; only capture APIs run the existing emitted matcher once at that
exact start to recover groups. If the resolver ever disagrees with the DFA's
end, generated code falls back to the ordinary search rather than changing the
answer. Strategy tests pin simple, branch-local, optional and named captures on
that path. Byte mode lowers classes directly to one-byte transitions instead of
UTF-8 encoding them.

**Risks to hold in view:** the semantics work is where correctness will be lost
if anywhere, so the differential oracle against `rust/regex` and the AT&T corpus
are the gate, not a nicety; determinization blow-up must fail over rather than
hang the compiler; and the emitted table must be measured against the code it
replaces, since a large table with poor locality can lose to a small chain.

**Done when:** patterns that exceed the eager state cap can use a bounded lazy
DFA, with the engine choice visible in `CodegenFacts` and the differential
corpora passing unchanged.

**See also:** F1 (should report the engine chosen), B1

---

## Benchmarks

Every gap that once stood here has been closed by a case, a tier or a gate:
per-case isolation, a symmetric gate that fires on unexplained improvements too,
a PR-tier subset, machine-code size, the downstream profile, the SIMD arms this
host does not select, and peak search memory. What each one measured is recorded
in `DESIGN.md` or in the header of the file that measures it.

What none of them does is compare `regexity` to anything else. Every number in
`benches/` is measured against our own past, so the suite can only ever say
"faster than yesterday" — never "faster than `rust/regex`". B1 is that missing
axis.

<a id="b1"></a>
### B1 — Measure `regexity` against other engines with `rebar`

**Area:** `crates/regexity/benches`, a new `rebar` runner crate · **Priority:** High · **Effort:** Large

Every benchmark in this repository is self-relative. `icount_baseline.txt`,
`codegen_size_baseline.txt` and `memory_baseline.txt` all compare `regexity` to
`regexity`, which catches regressions and answers nothing about whether the
build-time approach actually wins. The project's central claim — that compiling
a pattern into Rust at build time beats compiling it into a program at run time
— is currently untested against any other engine.

[`rebar`](https://github.com/BurntSushi/rebar) is the standard cross-engine
regex barometer: 34 engines and 360 benchmark definitions (52 in the `curated`
set), across the `compile`, `count`, `count-spans`, `count-captures`, `grep`,
`grep-captures` and `regex-redux` models. It already carries the engines we
would want to be measured against — `rust/regex`, `pcre2/jit`, `re2`,
`hyperscan`, `dotnet/compiled`, `javascript/v8` — and its harness is engine-
agnostic: an engine is a TOML table naming a command, and a runner is any
program that reads a benchmark execution as key-length-value pairs on stdin
(`KLV.md`, `BYOB.md`).

**The structural problem, which is the bulk of the work.** `rebar` hands a
runner its pattern *at run time*; `regexity` needs it at *build* time. No
existing engine in the list has that constraint — `dotnet/compiled` is
`RegexOptions.Compiled`, still a run-time compile — and notably .NET's
`[GeneratedRegex]` source generator, the one true analogue of `regexity`, is
absent from `rebar` entirely. So the runner cannot be written by hand against
the protocol. It has to be **generated**: a build script that reads the
benchmark definitions, emits one `regex!` invocation per distinct
pattern-and-flags combination, and builds a dispatch table the run-time half
looks the incoming KLV pattern up in, failing loudly on a miss rather than
silently falling back to another engine.

**What `rebar` cannot tell us, and why it is still worth running.** `rebar`
states its own bias plainly ([`BIAS.md`](https://github.com/BurntSushi/rebar/blob/master/BIAS.md)):
its author also wrote `rust/regex`, and *"all benchmarks in this barometer
measure true regular expressions … they essentially avoid any fancy features
that are not known how to implement efficiently, such as arbitrary look-around."*
Backreferences, arbitrary lookaround, atomic groups and conditionals — the
features `regexity` exists to provide, and the ones `rust/regex` refuses on
principle — are therefore absent from the corpus by construction.

So `rebar` measures us only on the subset where a DFA is expected to win, and a
poor showing there is a real result rather than an unfair one: on a true-regular
pattern a user *could* have used `rust/regex`, so that is the comparison they
would actually make. Run it, publish the losses, and do not explain them away.

What it must not be allowed to imply is the converse — that the barometer is a
verdict on `regexity` overall. It has no case that a `rust/regex` user could not
already run. Measuring the backtracking features needs a second comparison
against the engines that have them (`pcre2/jit`, `dotnet`, `javascript/v8`) on
patterns `rebar` does not carry; that is separate work, and it should not be
started until this item has produced a number, because *this* is the comparison
most likely to be unflattering and therefore the one most worth having first.

Two things must not be fudged:

- **The `compile` model does not map, and must be skipped rather than faked.**
  It measures the time to build a regex to the point it can search
  (`MODELS.md`). For `regexity` that time is paid by `cargo build` and is
  already measured by `benches/compile_time.rs` and
  `benches/codegen_size_baseline.txt`. A runner reporting a near-zero compile
  time would be a true statement of a different quantity, and would read as a
  fraudulent win. Report `regexity`'s build cost separately, in its own terms.
- **Patterns our dialects reject must be recorded, not quietly dropped.** The
  skip list is itself a result: it measures which of 360 real-world patterns
  `regexity` cannot express, which is competitive-gap evidence that no other
  benchmark here produces.

Start with the 52 `curated` definitions rather than all 360 — they are the set
`rebar`'s own README reports on, they cover the models that matter, and they
bound the generated crate to something that still compiles in reasonable time.
Keep the suite out of the default `cargo bench` path: it needs `rebar` and the
other engines installed, so it is a deliberate, occasional run, not a gate.

- `crates/regexity/benches/icount_baseline.txt` — self-relative, 111 cases
- `crates/regexity/benches/codegen_size_baseline.txt` — build-cost measurement, the honest home for the `compile` model
- `crates/regexity/benches/compile_time.rs` — build-cost harness
- `crates/regexity/docs/PERF.md` — where the cross-engine results should be summarized

**Done when:** `rebar measure` runs a `regexity` engine over the `curated` set
against at least `rust/regex`, `pcre2/jit` and `re2`; the generated runner
verifies its match counts against `rebar`'s expected values so a wrong answer
fails rather than scores; the patterns `regexity` cannot compile are listed with
the reason; and the results — wins *and* losses — are summarized in `PERF.md`
with the engine versions and host they were taken on, alongside a statement of
which feature classes the corpus does not cover.

**See also:** F1 (reports the compiler decisions that would explain any loss)

---

## Testing

*There are no open testing items.* The harness's known-wrong-oracle exclusions
are documented in `crates/regexity_fuzz/src/exclusion.rs`, which states the bar
for adding one. The direction a lookaround body is reduced in is pinned by
`backtracks_into_a_lookbehind_loop` in `crates/regexity/tests/feature_lookaround.rs`.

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
