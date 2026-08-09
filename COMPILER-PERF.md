# TODO

This file is the forward-looking backlog for the speed and memory use of the `regexity_macros_impl` compiler, the proc-macro crate that turns a pattern into Rust code. It came from a static audit on 2026-11-30 that ran no benchmark, profiler or test, so every item is a candidate that a measurement must confirm before anyone acts on it. Each item must keep the generated code byte-identical. Delete an item when it is done, or when a measurement shows that it is not worth doing. Citation paths are relative to `crates/regexity_macros_impl/src/` unless they start with `crates/`, `scripts/`, `perf_baselines/`, `.github/` or `Cargo.toml`. Every Documented percentage is the inclusive share of a case's total Callgrind Ir (instruction count), read from the raw profiles of the uncommitted, gitignored run `perf_baselines/runs/optimized-full-ir-2026-11-29/evidence/raw/{codegen,compiler_optimization}/`. That run used the release profile (`lto = "fat"`, `codegen-units = 1`), `build-override` `opt-level = 2`, and proc-macro2 in fallback mode. Recapture a number before you rely on it.

## Contents

### Correctness
- [COR1](#cor1) — Choose lazy line-end skip triggers from first bytes, in a deterministic order

### Performance
- [P1](#p1) — Defer the emission-time DFA compile until a consumer that needs it is chosen
- [P2](#p2) — Run the cheap guards in `end_byte_class_probe` before `opts.reverse()`
- [P3](#p3) — Memoize the look-assertion closure by byte signature in the determinizer
- [P4](#p4) — Bucket NFA byte transitions by class in one pass per DFA state
- [P5](#p5) — Fold set-operation classes with interval algebra instead of a code-point sweep
- [P6](#p6) — Make downstream builds compile `regexity_macros_impl` with optimization
- [P7](#p7) — Move owned token fragments into the output instead of interpolating them by reference
- [P8](#p8) — Render the COUNT DFA tables only when the generated code uses them
- [P9](#p9) — Render each DFA table once, and encode it more cheaply
- [P10](#p10) — Rebuild the one-pass builder around byte runs, a closure memo and fewer allocations
- [P11](#p11) — Resolve Unicode category masks once and fold ranges with a case-fold table
- [P12](#p12) — Skip assemble-only work during count re-entry
- [P13](#p13) — Stop stringifying and copying token streams in batch sharing
- [P14](#p14) — Give determinizer interning a fast hasher and a flat arena
- [P15](#p15) — Remove reverse-plan clones and the unmemoized reverse compile
- [P16](#p16) — Stop rebuilding invariant token fragments in the emitter
- [P17](#p17) — Share derived artifacts that are rebuilt for the same pattern
- [P18](#p18) — Remove small allocation waste on per-compile paths
- [P19](#p19) — Stop keeping both the parsed and the reduced tree alive
- [P20](#p20) — Resolve each `CharClass` once into intervals for emitter queries
- [P21](#p21) — Speculative: build large token tables in bulk without `quote!`
- [P22](#p22) — Speculative: determinize the forward and reverse DFA in parallel
- [P23](#p23) — Speculative: decline doomed DFA compiles early with a proven bound
- [P24](#p24) — Speculative: cache expansions across builds

### Benchmarks
- [B1](#b1) — Measure allocations and peak heap for the compile benchmarks
- [B2](#b2) — Measure the real proc macro inside a downstream build
- [B3](#b3) — Add compile cases at the edges of every DFA and one-pass limit
- [B4](#b4) — Add the compile cases that the P items need and nothing covers
- [B5](#b5) — Gate the compile benchmarks in CI at a 1% Ir threshold
- [B6](#b6) — Measure the build time of `regexity_macros_impl` itself

### Testing
- [T1](#t1) — Add a generated-code identity gate for the benchmark corpus

## Correctness

<a id="cor1"></a>
### COR1 — Choose lazy line-end skip triggers from first bytes, in a deterministic order

**Area:** `emit/emitter` · **Priority:** High · **Effort:** Small

The lazy line-end skip lets a lazy `.+?`-style loop jump ahead to the next byte that could start an optional suffix element. The trigger for each element is one arbitrary byte from `required_ascii_bytes(child)`. That set holds the bytes the child must contain somewhere, not the bytes the child can start with. The set is also a std `HashSet` with `RandomState`, so the chosen byte can change from one compile to the next.

- `emit/emitter/composites.rs:128` — `triggers.push(required_ascii_bytes(child).into_iter().next()?);`
- `emit/analysis.rs:53` — `pub(super) fn required_ascii_bytes(node: &Node) -> HashSet<u8>`, with the std `HashSet` imported at `emit/analysis.rs:7`
- `emit/emitter/composites.rs:170-174` — the triggers apply when the loop has `min > 0`, `max == INFINITE` and a universal unit class
- `emit/emitter/loops.rs:105-121` — the generated skip advances while `!matches!(bytes[candidate], #( #triggers )|*)`

Repro, from reading only: `(?ms)(.+?)(bc)?$` on `"xybc"`. Under MULTILINE without CRLF, `$` parses as `AnchorKind::Eol` (`parser/grammar.rs:365-377`). If the trigger is `c`, the skip jumps past the `b` at index 2, so group 2 never starts there. The result is then group 1 = `"xybc"` and group 2 = none. Leftmost-first semantics give group 1 = `"xy"` and group 2 = `"bc"`. The overall span is the same, so only the capture groups are wrong. If the trigger is `b`, the result is correct. The same build input can therefore produce different generated code, which also breaks the byte-identical check that every P item relies on. Backend selection might not route this exact pattern to this emitter, so a differential test must confirm the repro before the fix.

Direction: compute the possible first bytes of each optional element, and use all of them as triggers. If that set is large or not ASCII, return `None`. Keep the triggers in a sorted `Vec` or a `BTreeSet`. Check the other consumers of the `HashSet` result for order-dependent use.

**Done when:** a differential test of `(?ms)(.+?)(bc)?$` against the `regex` crate passes; the triggers are first bytes in a deterministic order; and two compiles of the same pattern produce identical tokens.

**See also:** T1 (needs deterministic output), P18

---

## Performance

<a id="p1"></a>
### P1 — Defer the emission-time DFA compile until a consumer that needs it is chosen

**Area:** `emit/regex.rs`, `backend_programs.rs` · **Priority:** High · **Effort:** Medium
**Evidence:** Documented (raw profiles, see header) · **Expected impact:** compile Ir; the ceiling is the `dfa::compiled_dfa::compile` share in each case, 87–99.7% in six cases · **Risk:** `CodegenFacts` and `peek_*` reporting can change; a presence test can depend on the compile's outcome · **Scope:** 9 `operation_dfa()` call sites in `emit/regex.rs` (exhaustive)

Hot path: in these cases almost all instructions go to `dfa::compiled_dfa::compile`, reached from `emit_regex_selected` through `OnceCell::try_init`. None of them emits a DFA table (no `emit::dfa::emit_table` in their profiles), so the compiled DFA is built and then discarded.

- `compiler_optimization/properties_16` 99.69% (6.82 G of 6.84 G Ir)
- `codegen/mandatory_1000` 99.54% (855 M Ir)
- `compiler_optimization/properties_4` 97.02%
- `codegen/class_heavy` 93.24%
- `compiler_optimization/prefix_shared_32` 90.19%
- `codegen/unroll_1000` 87.10%
- `codegen/unicode_class` 60.06%
- `compiler_optimization/fold_ascii_64` 26.12%, possibly through count re-entry (P12)

Mechanism: `hybrid_dfa` asks for the DFA first and applies its filters after.

- `emit/regex.rs:49644-49651` — `opts.dfa.as_deref().or_else(|| opts.operation_dfa()).filter(|_| prefix_any_end_count.is_none()).filter(|_| { dfa_beats_the_alternative(...) || ...`. The filter closures ignore their argument, so they do not need the DFA. `or_else` forces the compile before they run.
- `emit/emit_context.rs:233` `operation_dfa` → `backend_programs.rs:243-260` `operation_dfa_attempt`, a `OnceCell` that calls `artifacts.eager(...)`, which is the full forward and reverse compile.
- `emit/regex.rs:50215` (`opts.dfa.is_some() || opts.operation_dfa().is_some()`) and `:53005` (`has_count_dfa: ...`) force it only to test presence. `:50269` (`.cloned().map(Rc::new)`) also copies the tables. The other sites are `:9803`, `:10190`, `:43646`, `:48175` and `:53156`.

The analysis side already orders this correctly: `regex_builder.rs:1019-1023` decides `NotCompetitive` before it compiles.

Direction: evaluate the DFA-independent filters first and call `operation_dfa()` only when they pass. A presence test means "a DFA compiled within budget", and only the compile can answer that. So each presence site must be checked: either it runs only after a DFA consumer was chosen, or its answer is not needed on the path that skips the compile. Rejected as the main fix: making the compile cheaper (P3, P4). Those items help when the DFA is needed, but skipping the compile is worth more here.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `compiler_optimization/properties_16` and `codegen/mandatory_1000` drops by most of the `compiled_dfa::compile` share; the `operation_dfa` `OnceCell` stays uninitialized for `mandatory_1000`; and generated code is byte-identical for the whole corpus (T1).

**See also:** P2 (the same compile through the reverse probe), P3, P4, P12, T1

---

<a id="p2"></a>
### P2 — Run the cheap guards in `end_byte_class_probe` before `opts.reverse()`

**Area:** `emit/regex.rs` · **Priority:** High · **Effort:** Small
**Evidence:** Documented for `apache_log`, `nested_groups`, `unicode_1024` and `ascii_1024`; Reasoned for `url`, `rfc3339` and `ipv4` · **Expected impact:** compile Ir; ceiling 98.93% of `codegen/apache_log` and 91.97% of `codegen/nested_groups` · **Risk:** low; memo state and `peek_*` facts can change · **Scope:** 1 unguarded call among 11 `opts.reverse()` calls in `emit/regex.rs`; 4 are confirmed guarded (46878, 52777, 53052, 53053), and 6 sit inside an already-selected backend and were not examined (11035, 11114, 11230, 11304, 11406, 48494)

Hot path: the inclusive share of `end_byte_class_probe` is 98.93% of `codegen/apache_log` (2.46 G Ir), 91.97% of `codegen/nested_groups` (3.89 G), 90.19% of `compiler_optimization/unicode_1024` and 21.46% of `compiler_optimization/ascii_1024`. None of these four emits DFA tables. `codegen/url` (93.77%), `codegen/rfc3339` (90.09%) and `codegen/ipv4` (89.94%) do emit tables later (`emit_table` 4.48%, 7.25%, 4.49%). For those three the compile only moves, and the saving is the work that nothing demands later, such as the reverse-confirmation build.

Mechanism: the probe calls `opts.reverse()` before every cheap check.

- `emit/regex.rs:41573` — `if opts.reverse().is_some_and(ReversePlan::positional_pike) {`
- `emit/regex.rs:41576` — `if anchored_to_start(root) {` returns `None`
- `emit/regex.rs:41579-41598` — the trailing-literal check, `end_anchor_kind(root)?`, `end_required_class(root)?`, and the ASCII and density checks. Each returns `None`.
- `emit/emit_context.rs:265-266` → `backend_programs.rs:563` `reverse` → `reverse_engine` (`backend_programs.rs:388-419`), which calls `artifacts.eager(...)` at 399, or `dfa::compile(&rewritten, ...)` at 401 outside any memo.

Every check returns `None`, so running them all before `reverse()` returns the same value for every input. `nested_groups` and `apache_log` are `^…$` patterns and exit at 41576. The rest of the file follows this rule already: `emit/regex.rs:46875-46878` checks `reverse_eligible() && !anchored_to_start(root) && !has_boundary_assertion(root)` before `opts.reverse()`, and the comment at 46869-46874 explains why.

Direction: move lines 41573-41575 to just before `Some((anchor, class))` at 41599. Make sure that no later consumer reads a `peek_*` fact that the early `reverse()` call filled in.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `codegen/apache_log` and `codegen/nested_groups` falls by about the `end_byte_class_probe` share, and generated code is byte-identical (T1).

**See also:** P1, P15, T1

---

<a id="p3"></a>
### P3 — Memoize the look-assertion closure by byte signature in the determinizer

**Area:** `dfa/determinize.rs` · **Priority:** High · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir; `Determinizer::closure` is 56.48% of `codegen/nested_groups`, 58.90% of `apache_log`, 49.94% of `url`, 43.49% of `rfc3339` and 47.46% of `ipv4`. The saving is the repeated part of that share, which grows with the class count. If P2 lands, `nested_groups` and `apache_log` stop compiling the DFA, and only the table-emitting cases remain · **Risk:** the budget charges must stay identical, or decline points move and the generated code changes · **Scope:** `step`, `closure` and the worklist loop (exhaustive)

Mechanism: when the NFA has a `Look` state, `track_prev` is set (`dfa/determinize.rs:205-208`). Each pair of a DFA state and a byte class then calls `step` (341-345), which recomputes the full epsilon closure with `Next::Byte(b)`. `look_holds` (434-472) uses `b` only through two facts: whether `b` is a word byte, and whether `b == terminator` for `EndLine`. `Start` and `End` ignore the byte, and `Crlf`, `Any` and `EndZ` are always false. So at most four distinct closures exist per DFA state, but the loop computes one per class. On the context-free path the Eoi closure is also computed twice: at 248 (`d.closure(&set, prev, Next::Eoi)`) and again at 264 (`d.eoi_match[id] = d.closure(&set, prev, Next::Eoi);`).

Direction: per DFA state, compute the closure once per signature and reuse `closed` for every class with that signature. Reuse the result from line 248 at line 264. The budget must be charged as now: `self.budget.charge(steps)` at 429 must see the same total, as the context-free path already does at 250-253 ("Retain the established conservative work/refusal ceiling"). `dfa/budget.rs:42` sets `MAX_DFA_WORK: u64 = 400_000_000`. The tests at `dfa/tests.rs:437` (`declines_at_the_work_ceiling`), `:474` and `:520` pin it. A larger version of the idea is a per-NFA-state closure cache.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `closure` Ir in `codegen/rfc3339` and `codegen/url` drops; the three budget tests pass unchanged; and generated code is byte-identical (T1).

**See also:** P2, P4, P10 (same idea for one-pass), P14, B3

---

<a id="p4"></a>
### P4 — Bucket NFA byte transitions by class in one pass per DFA state

**Area:** `dfa/determinize.rs` · **Priority:** High · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir; `Determinizer::targets` is 91.72% of `properties_16` (6.27 G), 76.40% of `mandatory_1000`, 74.52% of `properties_4`, 63.50% of `prefix_shared_32`, 48.13% of `dfa_size_decline`, 45.81% of `requirements_32`, 42.31% of `prefix_distinct_32`, 26.90% of `url`, 22.17% of `ipv4` and 20.24% of `rfc3339`. The first four sit inside the discarded compile of P1; the rest remain after P1 · **Risk:** priority order and first-arrival dedup must hold; the budget must not change · **Scope:** `targets` and its 2 callers (exhaustive)

Mechanism: for each class representative byte (`dfa/determinize.rs:249-255`), `targets(b)` (347-370) walks all of `closed` and tests `lo <= b && b <= hi` on every `Byte` state. The work per DFA state is the size of `closed` times the class count. For Unicode property classes, `closed` holds many `Byte` states and the class count approaches 256.

Direction: walk `closed` once, in priority order. Each `Byte` state appends its `next` to the bucket of every class that its `lo..=hi` range covers. Byte classes partition `0..=255`, so the covered classes follow from the class map of `lo..=hi`. Dedup per class with a stamp keyed by class and NFA state. Appending in priority order keeps the order that the comment at 352-356 requires. Rejected: sorting `closed` by `lo`, because it breaks priority order. On the `track_prev` path the closure differs per class, so bucketing applies per signature group from P3.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `compiler_optimization/dfa_size_decline` and `requirements_32` falls by a large part of the `targets` share; the budget tests pass unchanged; and generated code is byte-identical (T1).

**See also:** P1, P3, P14, B3

---

<a id="p5"></a>
### P5 — Fold set-operation classes with interval algebra instead of a code-point sweep

**Area:** `dfa/nfa.rs`, `char_class` · **Priority:** High · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir for classes with set operations; `dfa::nfa::Builder::class` is 99.17% of `compiler_optimization/range_pool_cold` (4.54 G Ir), with `CharClass::contains` at 87.78%, and 99.39% of `range_memo_cold` · **Risk:** interval results must equal `contains` for negation and case folding · **Scope:** `structural_class_ranges` and `sweep_class_ranges` (exhaustive)

Mechanism: `structural_class_ranges` returns `None` when `!cc.ops.is_empty()` (`dfa/nfa.rs:777-778`). The fallback `sweep_class_ranges` (920-928) runs `for cp in 0u32..=0x0010_FFFF` and calls `cc.contains(c)` (`char_class/char_class.rs:305-317`) on each of the 1,112,064 valid scalar values. Each call evaluates the whole operand tree. The thread-local `RANGE_MEMO` (`dfa/nfa.rs:949-950`, 1016, `class_ranges` at 1058) holds 64 entries and 512 KiB, so a repeated class is cheap but every new class pays for the full sweep.

Direction: resolve each operand to sorted ranges, as the structural path already does, and combine them with linear-time union, intersection, difference and symmetric difference. Keep the sweep only for operands that cannot be resolved structurally, such as case-folded ones.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `compiler_optimization/range_pool_cold` falls by most of the `Builder::class` share; a property test shows that the interval result equals `sweep_class_ranges` on a generated class corpus; and generated code is byte-identical (T1).

**See also:** P20, B4

---

<a id="p6"></a>
### P6 — Make downstream builds compile `regexity_macros_impl` with optimization

**Area:** `Cargo.toml`, user documentation · **Priority:** High · **Effort:** Trivial
**Evidence:** Documented (comment at `Cargo.toml:119-123`) · **Expected impact:** wall time of macro expansion in downstream builds; about twelve times for budget exhaustion, per the comment. The factor for typical patterns is unknown · **Risk:** none to generated code, because the budget counts work units and not time · **Scope:** 1 setting

The workspace builds proc macros with optimization, and the comment says why:

- `Cargo.toml:119-123` — "Cargo otherwise builds proc-macro dependencies at opt-level 0 even for release builds, which makes exhausting the deterministic DFA work budget roughly twelve times slower than the measurements used to set it."
- `Cargo.toml:124-128` — `[profile.dev.build-override]` and `[profile.release.build-override]` with `opt-level = 2`

Cargo ignores profiles in a dependency's manifest, so every downstream crate runs the macro at `opt-level = 0`. No README tells users to add an override. `crates/regexity/docs/DESIGN.md:2569-2575` discusses `opt-level` only for test build times. `crates/regexity/benches/codegen_cases.rs:11-16` records 0.42 s of analysis against 31.89 s of build for 100 typical patterns. The twelve-times factor was recorded for budget exhaustion, so it is not known how much of that 0.42 s grows at `opt-level = 0`.

Direction: document `[profile.dev.package.regexity_macros_impl] opt-level = 2` (and the release equivalent) in the user-facing README, as other proc-macro crates do. Measure the effect with B2 first.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: B2 shows the downstream expansion time with and without the override, and the README documents the override if the difference matters.

**See also:** B2

---

<a id="p7"></a>
### P7 — Move owned token fragments into the output instead of interpolating them by reference

**Area:** `emit/nfa.rs`, `emit/onepass.rs`, `emit/emitter`, `emit/next_start.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Documented for fallback mode only · **Expected impact:** compile Ir and allocations; `<proc_macro2::TokenStream as Extend<TokenStream>>::extend` is 24.70% of `compiler_optimization/class_encoding_16`, 26.97% of `codegen/set_literal_poor_32`, 25.79% of `follow_64` and 16.74% of `ascii_1024`; `fallback::TokenStream::take_inner` is 15.78%, 16.64%, 15.82% and 9.23% of the same cases. These shares are upper bounds on the copy cost · **Risk:** none to output; the cost in the compiler's proc-macro bridge is unknown (B2) · **Scope:** 11 sites, sampled

Mechanism: `#body` in `quote!` calls `ToTokens::to_tokens(&self)`. For a `TokenStream` that is `tokens.extend(iter::once(self.clone()));` (quote 1.0.47, `src/to_tokens.rs:273-276`). In fallback mode the clone shares an `Rc`, and the extend then copies the whole vector through `RcVec::make_owned` (`Vec::clone(&self.inner)`, proc-macro2 1.0.107, `src/rcvec.rs:51-59`). Each nesting level copies the fragment again.

Sites:

- `emit/nfa.rs:1560`, `:1562` (`quote!(#id => { #body })`), `:1623` (`#(#closure_arms,)*`), `:1947`, `:1949`
- `emit/onepass.rs:814`, `:868`, `:914`, `:948`
- `emit/emitter/emitter.rs:504-519` (`push_fn` wraps `body`)
- `emit/emitter/loops.rs:750` (`quote! { #initial_unit_guard #candidate_guard #body }`)
- `emit/next_start.rs:494-497`

Direction: build wrappers with `Group::new(Delimiter::Brace, body)` and extend by value, so the fragment moves instead of being copied. Rejected: avoiding fallback mode, because the real build uses the compiler bridge and its cost profile is different.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `Extend` and `take_inner` Ir in `compiler_optimization/class_encoding_16` drops; B2 shows whether it matters in bridge mode; and generated code is byte-identical (T1).

**See also:** P16, P21, B1, B2

---

<a id="p8"></a>
### P8 — Render the COUNT DFA tables only when the generated code uses them

**Area:** `emit/regex.rs` · **Priority:** Medium · **Effort:** Small
**Evidence:** Reasoned (the split between table sets is inferred) · **Expected impact:** compile Ir; in `compiler_optimization/prefix_distinct_32`, `emit_table` is 179.7 M Ir (33.77%), while `emit_dfa_tables` accounts for only 90.1 M; the remainder fits the COUNT tables · **Risk:** the `used` flag of a shared table module must behave the same · **Scope:** 1 construction site, 2 consumers

Mechanism: `dfa_count_support` is built at `emit/regex.rs:53152` whenever `uses_dfa_count_tables` is set. With `DfaTableSource::Inline` it renders `COUNT_F` and `COUNT_R` through `emit_table` (48750-48759). At 53468-53474 the native path uses those tables only `if hybrid_dfa.is_none()`; otherwise it emits a `use self::{...}` of the shared tables instead, and the rendered tables are dropped. The reroutable copy at 53175-53179 reads them too, but a consumer at 48195 prefers `shared_dfa_tokens` when it exists.

Direction: keep the inputs and render the dedicated tables on first use. The `DfaTableSource::Shared` arm calls `used.set(true)` (48762) during construction. If rendering becomes lazy, that call must still happen in the same cases, or a shared module can appear or disappear in the output.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `emit_table` Ir in `compiler_optimization/prefix_distinct_32` falls to about the `emit_dfa_tables` share, and generated code is byte-identical (T1).

**See also:** P9, P12, B4

---

<a id="p9"></a>
### P9 — Render each DFA table once, and encode it more cheaply

**Area:** `emit/dfa.rs`, `emit/reverse.rs`, `emit/regex.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Documented for the cost; Speculative for the cheaper encoding · **Expected impact:** compile Ir; in `compiler_optimization/prefix_distinct_32`, `proc_macro2::Literal::byte_string` is 155.7 M Ir (29.25%) and `core::fmt::write` 119.0 M (22.35%); in `requirements_32`, `byte_string` is 21.7 M of the 38.8 M in `emit_table` · **Risk:** the literal text must stay byte-identical, including the escape choice · **Scope:** 4 `emit_table` callers (exhaustive)

Mechanism: `emit_table` (`emit/dfa.rs:674`) renders transitions (`emit_transitions` at 561, `Literal::byte_string(&runs)` at 581), acceleration bytes (607), class bytes (690) and the Eoi match row (693) as byte-string literals. Each byte is escaped through `fmt::write`. Callers: `emit/dfa.rs:477-478` (forward and reverse), `emit/regex.rs:9424`, `emit/regex.rs:48752-48753` (COUNT, see P8) and `emit/reverse.rs:392`. When two callers render the same `Dfa`, the literal text is built twice. `select_acceleration` (`emit/dfa.rs:611`) is also called again from `emit/count_acceleration.rs:67`.

Direction: cache the rendered table tokens per `Dfa` for the duration of one expansion. Speculative: build the literal text with a 256-entry escape table instead of `fmt::write` per byte. Confirm it by comparing the `Literal::byte_string` Ir in `prefix_distinct_32` and by checking that the text is identical.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `byte_string` Ir in `compiler_optimization/prefix_distinct_32` drops, and generated code is byte-identical (T1).

**See also:** P8, P21

---

<a id="p10"></a>
### P10 — Rebuild the one-pass builder around byte runs, a closure memo and fewer allocations

**Area:** `dfa/onepass.rs` · **Priority:** Medium · **Effort:** Large
**Evidence:** Documented · **Expected impact:** compile Ir; `compile_within` is 41.13% of `compiler_optimization/unicode_1024` (17.47% self) and 11.57% of `ascii_1024` · **Risk:** the one-pass limits must decline the same patterns · **Scope:** the one-pass builder (exhaustive)

Mechanism:

- `dfa/onepass.rs:533` — `for b in 0u16..256 {` visits every byte for every state
- `dfa/onepass.rs:444` — `self.closure_with_writes(raw, prev, NextByte::Byte(rep));` recomputes the closure per class
- `dfa/onepass.rs:393` and `:407` — each stack entry owns a `Vec<u32>` of writes, and every push clones it (`stack.push((t, writes.clone()))`)
- `dfa/onepass.rs:325` — `ids: HashMap<(StateId, Prev), u32>` uses SipHash

In `unicode_1024` this work ends in a `TooLarge` decline (see P23), so the whole 41% is spent on a result that is thrown away.

Direction: iterate byte ranges or classes instead of 256 bytes; memoize the closure by the look signature from P3; keep writes in one shared arena addressed by start and length; and index `ids` densely, or use a faster deterministic hasher.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `compile_within` Ir in `compiler_optimization/unicode_1024` drops, the same patterns decline, and generated code is byte-identical (T1).

**See also:** P3, P23, B3, B4

---

<a id="p11"></a>
### P11 — Resolve Unicode category masks once and fold ranges with a case-fold table

**Area:** `char_class`, `unicode_categories.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir in `compiler_optimization/folded_memo_cold`: `case_variants` 38.93%, `unicode_category_contains` 18.10%, `category_mask` 8.12% · **Risk:** low; results must match the per-code-point path · **Scope:** 3 functions (exhaustive)

Mechanism:

- `char_class/membership.rs:95-106` — `unicode_category_contains(name, c)` resolves `category_mask(name)` again for each code point
- `unicode_categories.rs:170` — `let normalized = normalize(name);`, where `normalize` (146-152) allocates a `String` on every call
- `char_class/folding.rs:78` and `:88` — above `total > 0x1000`, a loop over every code point calls `case_variants`
- `char_class/folding.rs:136-152` — `case_variants` runs `to_uppercase` and `to_lowercase` per character

Direction: resolve the property name to a mask once per class item and store it. Fold ranges with a precomputed sorted table of case-fold pairs, applied per range.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `compiler_optimization/folded_memo_cold` drops by most of the three shares, and generated code is byte-identical (T1).

**See also:** P5, P20

---

<a id="p12"></a>
### P12 — Skip assemble-only work during count re-entry

**Area:** `emit/regex.rs` · **Priority:** Medium · **Effort:** Small
**Evidence:** Documented as an upper bound · **Expected impact:** compile Ir; the re-entered `emit_regex_selected'2` is 27.98% of `compiler_optimization/fold_ascii_64`, and the part saved is only the work done before the early return · **Risk:** the re-entry must leave the same side effects · **Scope:** 1 function

Mechanism: count re-entry calls the emitter with `assemble = false` (`emit/regex.rs:49531-49540`). `dfa_tables_def` is computed at 51609-51610 (`hybrid_dfa.map(|dfa| emit_dfa_tables(dfa, rt, tables))`), before `if !assemble { return (TokenStream::new(), facts); }` at 53464, but it is read only at 53516. `emit_all` runs twice, at 50638 and 50646.

Direction: move the steps that only feed assembled tokens below the return at 53464, or make them lazy. Open question: `used.set(true)` (48762) also runs during re-entry. If that flag reaches the output, the move must keep the call.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `emit_regex_selected'2` Ir in `compiler_optimization/fold_ascii_64` drops, and generated code is byte-identical (T1).

**See also:** P1, P8, B4

---

<a id="p13"></a>
### P13 — Stop stringifying and copying token streams in batch sharing

**Area:** `emit/share.rs`, `emit/batch.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir and allocations for batches; in `compiler_optimization/batch_unique_64`, `collect` is 15.18% and `split_items_with_children` 12.45%. The cost grows with batch size, which nothing measures above 64 (B4) · **Risk:** the sort order must not change, because it reaches the output · **Scope:** 9 sites, sampled

Mechanism:

- `emit/share.rs:267-268` — `let sort_key = admitted.body.to_string();` stringifies a whole body to use as a sort key
- `emit/share.rs:787` — `for token in tokens.clone() {` copies a stream to iterate it
- `emit/share.rs:447` — `self.tokens.iter().cloned().collect()`
- `emit/share.rs:458`, `:713`, `:800` — `ident.to_string().as_str()` allocates for each identifier compared
- `emit/batch.rs:229-231` — `runtime_path.to_string()` per member and `tokens.clone()` per body; also 238-240 and 497

Direction: compare identifiers with `ident == "name"` without allocating; iterate streams by value; and stringify `runtime_path` once per batch. A cheaper sort key must give the same order as the string key, or the order must provably not reach the output.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: Ir for `compiler_optimization/batch_unique_64` drops, the cost at 256 and 1,024 members (B4) grows no faster than now, and generated code is byte-identical (T1).

**See also:** P7, B4

---

<a id="p14"></a>
### P14 — Give determinizer interning a fast hasher and a flat arena

**Area:** `dfa/determinize.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Documented · **Expected impact:** compile Ir; `Determinizer::intern` is 10.16% of `prefix_shared_32` and 10.09% of `properties_4`; SipHash `write` is 1.46% of `properties_16` · **Risk:** the budget charge must stay; the change must not add iteration over a hash map · **Scope:** `intern` and its storage (exhaustive)

Mechanism: `ids: [HashMap<Rc<[StateId]>, u16>; Prev::COUNT]` (`dfa/determinize.rs:286`) uses the std SipHash map (43). Each new state allocates `Rc::from(set)` (330), and each worklist pop copies its set (245).

Direction: store all state sets in one `Vec<StateId>` arena addressed by start and length, and key a table by index with a fast deterministic hasher. Hash maps are only looked up here, never iterated, so the hasher cannot change the output. Keep `self.budget.charge(set.len() as u64)` (317).

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `intern` Ir in `compiler_optimization/prefix_shared_32` drops, the budget tests pass unchanged, and generated code is byte-identical (T1).

**See also:** P3, P4

---

<a id="p15"></a>
### P15 — Remove reverse-plan clones and the unmemoized reverse compile

**Area:** `backend_programs.rs`, `dfa/reverse.rs` · **Priority:** Low · **Effort:** Small
**Evidence:** Documented, small · **Expected impact:** compile Ir and memory; `dfa::reverse::compile` is 1.80% of `compiler_optimization/unicode_1024` and the reverse probe 4.24% of `codegen/rfc3339`; each full `CompiledDfa` clone doubles the table memory for its lifetime · **Risk:** low · **Scope:** 9 sites (exhaustive within these two files)

Mechanism:

- `backend_programs.rs:392` and `:406` — `Box::new(existing.clone())` and `Box::new((*compiled).clone())` copy a full `CompiledDfa`, forward and reverse tables
- `backend_programs.rs:401` — `dfa::compile(&rewritten, ...)` compiles outside the artifacts memo when the end anchor was rewritten
- `backend_programs.rs:347` and `:394` — both call `end_anchor_to_end(&inputs.root)` on the same root
- `backend_programs.rs:440`, `:446` — clone the one-pass and Pike programs
- `dfa/reverse.rs:144-149` — each probe offset clones `seeds` into a `BTreeSet` and allocates a fresh `seen` vector; `:184` fills membership one byte at a time

Direction: hold `Rc<CompiledDfa>` in `ReverseEngine::Dfa`; memoize the rewritten root and its compile; and reuse the probe buffers.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the reverse Ir in `compiler_optimization/unicode_1024` and `codegen/rfc3339` drops, and generated code is byte-identical (T1).

**See also:** P2, P17

---

<a id="p16"></a>
### P16 — Stop rebuilding invariant token fragments in the emitter

**Area:** `emit/emitter`, `emit/nfa.rs`, `emit/onepass.rs` · **Priority:** Low · **Effort:** Small
**Evidence:** Documented · **Expected impact:** compile Ir; `quote::__private::push_ident` is 20.47% of `class_encoding_16`, 20.76% of `follow_64`, 18.12% of `set_literal_poor_32` and 17.38% of `ascii_1024`; `quote::__private::parse` is 3.12–4.80% of three of them. Only the invariant part of that is saved, and its size is unknown · **Risk:** none to output · **Scope:** 10 sites, sampled

Mechanism:

- `emit/emitter/loops.rs:86` and `:91` — `let rt = self.rt.clone();` and `self.read_char(&quote!(s))` for every loop; again at 368-372
- `emit/emitter/emitter.rs:478` — `Ident::new(&format!("{prefix}_{id}"), ...)`; `:533` — `format!("{}_CELL", name.to_string().to_uppercase())`; `:593-595` clone candidate vectors
- `emit/nfa.rs:1528-1550` — each instruction arm re-quotes the same `stack[stack_len] = (…, start); stack_len += 1;` text
- `emit/onepass.rs:778-788` and `:888-898` — two byte-check builders that differ only in how they handle `writes`; also 582-587

In fallback mode a cloned `Ident` still allocates, so prebuilding saves validation, not allocation. In bridge mode each `push_ident` is a call into the compiler, so prebuilding probably saves more there (B2).

Direction: build invariant fragments once per expansion and reuse them, moving them per P7. Merge the twin one-pass builders behind a parameter.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: the `push_ident` Ir in `compiler_optimization/class_encoding_16` drops, and generated code is byte-identical (T1).

**See also:** P7, P21, B2

---

<a id="p17"></a>
### P17 — Share derived artifacts that are rebuilt for the same pattern

**Area:** `dfa`, `emit/plan`, `emit/regex.rs` · **Priority:** Medium · **Effort:** Medium
**Evidence:** Structural, with `RequiredFacts::analyze` at 4.24% of `compiler_optimization/follow_64` · **Expected impact:** compile Ir and peak memory; one tree or NFA build per extra copy, and the magnitude is unknown · **Risk:** lifetime plumbing through `backend_programs` · **Scope:** 5 artifacts, sampled

Mechanism:

- The mirrored NFA is built three times, by `mirror::mirror(root)` and `nfa::build(&mirrored, ...)` at `dfa/compiled_dfa.rs:71-72`, `dfa/lazy.rs:133-134` and `dfa/reverse.rs:234-235`.
- The tagged NFA is built twice, at `dfa/pike_program.rs:225-227` and `dfa/onepass.rs:246-250`.
- `emit/regex.rs:49570-49573` computes `erased_for_count` and `erased_required_facts`. `emit/regex.rs:50242-50245` then clones the erased tree and runs `RequiredFacts::analyze` on it again. `erase_captures(root)` runs again at 50350, 30882 and 30934.
- `as_pure_literal_set(root)` runs at `emit/plan/required.rs:410` and at `emit/plan/pattern_facts.rs:38`. `emit/plan/required.rs:461-462` walks the tree twice for `required_ascii_bytes` and `nonempty_required_ascii_bytes`.

Direction: keep a per-compile artifact cache, like the existing `OnceCell` fields in `backend_programs.rs`, for the mirrored NFA, the tagged NFA and the erased tree. Pass `erased_required_facts` down to 50245 instead of recomputing it.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: B1 shows fewer allocations per compile, `compiler_optimization/follow_64` Ir drops, and generated code is byte-identical (T1).

**See also:** P15, B1

---

<a id="p18"></a>
### P18 — Remove small allocation waste on per-compile paths

**Area:** `regexity_macros_impl` · **Priority:** Low · **Effort:** Small
**Evidence:** Structural · **Expected impact:** allocations per compile, a few per site; the magnitude is unknown and probably small · **Risk:** none · **Scope:** 10 sites, sampled

- `emit/emit_context.rs:147-152` — `without_forced_backend` clones the whole context, including `attributes`
- `emit/regex.rs:46221-46223` — builds a `Vec` of capture numbers only to test `!captures.is_empty()`
- `emit/regex.rs:49690-49692` — builds a `HashSet` only to test `points.is_empty()`
- `regex_builder.rs:304` — `self.entries.entry(builder.pattern.clone())` clones the pattern even when the entry exists
- `bounded_cache.rs:42` — `self.order.push_back(key.clone())`
- `emit/nfa.rs:2353` — `flat_arrays()` builds four arrays and only `arg_c` is used
- `emit/nfa.rs:2374` — `program.clone()` before it is known that anything changes
- `emit/analysis.rs:53` — `HashSet<u8>` where a 256-bit set would do (see COR1)
- `dfa/determinize.rs:484` — `compute_byte_classes` refines through `&dyn Fn(u8) -> bool`

Direction: short-circuit the emptiness tests, look up before cloning keys, return only the array needed, clone on first change, and use a bitset for byte sets.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: B1 shows the allocation count per compile before and after, and generated code is byte-identical (T1).

**See also:** COR1, B1

---

<a id="p19"></a>
### P19 — Stop keeping both the parsed and the reduced tree alive

**Area:** `regex_builder.rs`, `regex_set_builder.rs` · **Priority:** Low · **Effort:** Small
**Evidence:** Structural · **Expected impact:** peak memory; one extra tree per pattern for the whole compile · **Risk:** low · **Scope:** 3 sites (exhaustive)

- `regex_builder.rs:953-954` — `(!crate::emit::simple_literal_tree(&parsed.root)).then(|| Rc::new(parsed.root.clone()))`
- `regex_builder.rs:1045` — `parsed_root.unwrap_or_else(|| Rc::new(reduced.clone()))`
- `regex_set_builder.rs:244` — the same clone of `parsed.root`

Direction: if `parsed` is not read after line 954, move the root instead of cloning it. Otherwise, keep only the tree that the emitter reads.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: B1 peak heap for a large-pattern case drops, and generated code is byte-identical (T1).

**See also:** B1

---

<a id="p20"></a>
### P20 — Resolve each `CharClass` once into intervals for emitter queries

**Area:** `emit/regex.rs`, `reduce/disjoint.rs`, `emit/plan/cost.rs` · **Priority:** Medium · **Effort:** Large
**Evidence:** Structural · **Expected impact:** compile Ir for Unicode classes; about 63,000 or 1.1 million `contains` calls per query; the share is unknown · **Risk:** interval results must match `contains` exactly · **Scope:** 9 query sites plus 12 `class_member_rank` calls, sampled

Mechanism:

- `emit/regex.rs:13986-13992` — `utf8_class_unit` calls `class.contains` for every value in `0u32..0x10000`
- `emit/regex.rs:30301` and `:30322` — `emit_class_start` iterates `(0x80..=0x10_FFFF).filter_map(char::from_u32)`
- `emit/regex.rs:26759`, `:27438`, `:27785`, `:27950`, `:28076` and `reduce/disjoint.rs:182`, `:190` — call `builtin_contains` once per code point across ranges
- `emit/plan/cost.rs:82` — `class_member_rank` evaluates a predicate on 128 bytes, at 12 call sites, and `total_ascii_rank` is recomputed

Direction: resolve each class once into sorted ranges (P5 supplies the algebra) plus a 128-bit ASCII bitmap, and answer these queries by range intersection and popcount.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: a Unicode-class case from B4 (`emit_class_start`) shows lower Ir, and generated code is byte-identical (T1).

**See also:** P5, P11, B4

---

<a id="p21"></a>
### P21 — Speculative: build large token tables in bulk without `quote!`

**Area:** `emit` · **Priority:** Low · **Effort:** Large
**Evidence:** Speculative · **Expected impact:** compile Ir in token-heavy cases, bounded by the combined `push_ident`, `Extend` and `take_inner` shares of P7 and P16 · **Risk:** a large rewrite of emitter code; harder to read · **Scope:** design

`quote!` builds each fragment token by token and copies nested fragments (P7, P16). For large uniform outputs such as match arms and tables, a builder that reserves capacity and pushes `TokenTree`s directly could skip both costs. The allocator effect of this is part of PF-ALLOC-11, which nothing measures today.

Confirm it by rewriting one hot generator, such as the arm builder in `emit/nfa.rs:1524-1563`, and comparing Ir and allocations in `compiler_optimization/class_encoding_16` (B1).

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. The experiment above runs, with byte-identical output (T1).

**See also:** P7, P9, P16, B1, B2

---

<a id="p22"></a>
### P22 — Speculative: determinize the forward and reverse DFA in parallel

**Area:** `dfa/compiled_dfa.rs` · **Priority:** Low · **Effort:** Large
**Evidence:** Speculative · **Expected impact:** wall time only, up to half of the DFA compile when both directions cost the same; Ir does not change · **Risk:** high; `Rc` and thread-local memos are not `Send`; the threads compete with rustc's jobserver; the shared budget makes decline points order-dependent · **Scope:** design

`dfa/compiled_dfa.rs:87` passes the same budget to the reverse determinization after the forward one has spent from it. Running the two in parallel needs a deterministic split of the budget, or the decline points move and the generated code changes. This is PF-ASYNC-10.

Confirm it by measuring wall time for `compiler_optimization/properties_16` with a prototype that uses a fixed budget split, and check that every budget test still declines the same patterns.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. The experiment above runs, with byte-identical output (T1).

**See also:** P3, P4, B2, B3

---

<a id="p23"></a>
### P23 — Speculative: decline doomed DFA compiles early with a proven bound

**Area:** `dfa` · **Priority:** Medium · **Effort:** Large
**Evidence:** Speculative, on Documented waste · **Expected impact:** compile Ir for declined patterns; `compiler_optimization/dfa_size_decline` spends 186 M Ir, 97.47% of it in a compile that declines; `unicode_1024` spends 41% in a one-pass build that ends `TooLarge`; work-ceiling shapes spend the whole 400 M-unit budget · **Risk:** an early decline must be exact, so that it refuses only patterns the full compile would refuse · **Scope:** design

Mechanism: `dfa/compiled_dfa.rs:96` checks `table_size_fits(compiled.table_entries())` only after both directions are determinized (`MAX_TABLE_BYTES = 8_500_000` at 115-117). `MAX_DFA_STATES = 16_384` (`dfa/determinize.rs:173`) stops at the state that crosses it. `dfa_size_decline` is `(?:a|b)*a(?:a|b){20}`, a classic exponential blow-up, and it builds 16,384 states before it gives up.

Direction: (1) check the table size during forward determinization, because the table only grows, so the check is exact; (2) skip the reverse pass when the forward table alone cannot fit; (3) larger idea: a structural lower bound on the state count, for example an unbounded loop followed by a counted repeat that overlaps it, which proves the state limit will be exceeded before any state is built. Only (3) needs proof work. (1) and (2) are exact by construction.

Confirm it by logging the forward table size and state count at the point of decline for `dfa_size_decline` and the budget-edge cases (B3).

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. To land it: `compiler_optimization/dfa_size_decline` Ir drops, every budget and size test declines the same patterns, and generated code is byte-identical (T1).

**See also:** P10, B3

---

<a id="p24"></a>
### P24 — Speculative: cache expansions across builds

**Area:** `regexity_macros_impl` · **Priority:** Low · **Effort:** Large
**Evidence:** Speculative · **Expected impact:** wall time of repeated builds; `crates/regexity/benches/codegen_cases.rs:11-16` records analysis at 1.3% of the build for typical patterns, so the upside is mainly for outliers such as `properties_16` · **Risk:** high; invalidation by macro version and options, sandboxed builds without a writable directory, and reproducible-build concerns · **Scope:** design

Direction: key a persistent cache on the pattern, all options and the macro crate version, and store the generated tokens.

Confirm it by using B2 to measure how often a real downstream build expands the same pattern with the same options, and how much of its build time expansion takes.

**Done when:** explored and decided either way. Closing it as not worth doing is a valid outcome. B2 gives the share of build time that a cache could remove.

**See also:** B2, P6

---

## Benchmarks

<a id="b1"></a>
### B1 — Measure allocations and peak heap for the compile benchmarks

**Area:** `perf_baselines`, `scripts/baseline.rs` · **Priority:** High · **Effort:** Small

Purpose: improve. It unblocks P7, P13, P17, P18, P19 and P21, whose wins are in allocations or memory, which Ir does not show. Dimension: allocations, allocated bytes and peak heap per compile. Input: the 45 `compiler_optimization` and 23 `codegen` cases.

The harness supports allocation counting already, but the configuration turns it off, and nothing records peak heap:

- `perf_baselines/config.json:5` — `"engines": ["gungraun"],`
- `perf_baselines/config.json:8` — `"allocation_threshold_percent": 0.0,`
- `scripts/baseline.rs:73`, `:93` and `:660-661` — accept an `"allocations"` engine that reports `Allocations` and `Allocated bytes`

**Done when:** the compile benchmarks record allocations, allocated bytes and peak heap per case in the baseline, as a report without a gate.

**See also:** B5, P17, P18

---

<a id="b2"></a>
### B2 — Measure the real proc macro inside a downstream build

**Area:** benchmarks · **Priority:** High · **Effort:** Medium

Purpose: improve. All current numbers are Callgrind Ir of the compiler called as a library, in proc-macro2 fallback mode, with the workspace's `opt-level = 2` build override. A downstream user runs the macro through the compiler bridge at `opt-level = 0` (P6). Dimension: wall time and peak RSS of macro expansion. Input: the patterns in `crates/regexity/benches/codegen_cases.rs`, expanded in a separate crate without the workspace profiles, with and without the P6 override. This also settles PF-GEN-03 (calls across crates with no LTO in the macro build) and PF-ALLOC-11 (the allocator inside rustc), which this audit could not assess.

**Done when:** a script reports expansion wall time and peak RSS for that crate under both settings, as a report without a gate.

**See also:** P6, P7, P16, P21, P24

---

<a id="b3"></a>
### B3 — Add compile cases at the edges of every DFA and one-pass limit

**Area:** `crates/regexity/benches/compiler_optimization.rs` · **Priority:** Medium · **Effort:** Small

Purpose: maintain. P3, P4, P10, P14, P22 and P23 change the determinizers, and a moved decline point changes the generated code. Dimension: Ir, plus the decline outcome. Input: patterns just under and just over `MAX_DFA_WORK` (`dfa/budget.rs:42`), `MAX_DFA_STATES` (`dfa/determinize.rs:173`), `MAX_TABLE_BYTES` (`dfa/compiled_dfa.rs:115`) and the one-pass `TooLarge` limit. The tests at `dfa/tests.rs:437`, `:474` and `:520` pin the work ceiling for correctness, but nothing measures cost at the edges.

**Done when:** the cases exist and the gate from B5 fails when a decline outcome changes or Ir grows by more than 1%.

**See also:** B5, P3, P4, P23

---

<a id="b4"></a>
### B4 — Add the compile cases that the P items need and nothing covers

**Area:** `crates/regexity/benches/compiler_optimization.rs`, `crates/regexity/benches/codegen.rs` · **Priority:** Medium · **Effort:** Small

Purpose: improve. Dimension: Ir. Inputs, each tied to the item it unblocks:

- count re-entry with a hybrid DFA (P8, P12)
- a realistic Unicode set-operation class such as `[\p{L}--\p{Lu}]` (P5)
- an accepted large one-pass program, because `unicode_1024` declines (P10)
- an end-anchored pattern with captures that selects the reverse engine (P2, P15)
- `batch_duplicate_64`, which does not exist, and batches of 256 and 1,024 members (P13)
- a class that reaches `emit_class_start` (P20)

**Done when:** each case exists in the baseline and reports Ir.

**See also:** B5

---

<a id="b5"></a>
### B5 — Gate the compile benchmarks in CI at a 1% Ir threshold

**Area:** `.github/workflows` · **Priority:** High · **Effort:** Medium

Purpose: maintain. It protects the past compiler optimizations and every P item from regression. Dimension: Callgrind Ir. Input: the 45 `compiler_optimization` and 23 `codegen` cases. `.github/workflows/` is empty, and `.github/` holds only `dependabot.yml`, so no benchmark runs on a change today.

**Done when:** a CI job runs these cases against the committed baseline and fails when any case's Ir grows by more than 1%.

**See also:** B1, B3, T1

---

<a id="b6"></a>
### B6 — Measure the build time of `regexity_macros_impl` itself

**Area:** `crates/regexity_macros_impl` · **Priority:** Low · **Effort:** Small

Purpose: improve. Every clean downstream build compiles this crate once, and `emit/regex.rs` alone is 53,654 lines in one module. Dimension: wall time and peak RSS of `cargo build -p regexity_macros_impl` in the dev and release profiles. This settles PF-START-05 (expansion and code-size cost at compile time), which this audit could not assess.

**Done when:** a script reports those numbers per profile, as a report without a gate.

**See also:** B2

---

## Testing

<a id="t1"></a>
### T1 — Add a generated-code identity gate for the benchmark corpus

**Area:** `crates/regexity_macros_impl/tests` · **Priority:** High · **Effort:** Medium

Every P item must keep the generated code byte-identical, and nothing checks that today. The 16 snapshot files in `crates/regexity_macros_impl/tests/snapshots` cover parse errors only. If a test is added before COR1 is fixed, it can fail at random, because the trigger choice there depends on `HashSet` order.

**Done when:** a test snapshots the expanded token text for every pattern in `crates/regexity/benches/compiler_optimization.rs`, `codegen.rs` and `codegen_cases.rs`, runs under `cargo test`, and fails on any change in output.

**See also:** COR1, B5
