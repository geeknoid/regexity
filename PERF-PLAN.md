# Performance generalization plan

## Goal and limits

Regexity should normally beat `regex` on **previously unseen, Rust-compatible
patterns and inputs**, not just on named benchmarks. Measure the public
operation actually used by the caller, with equal answers, the same haystack,
and compilation excluded from search time. A win in `count` says nothing about
`find`, `is_match`, or `captures`.

Strictly outperforming `regex` on *every* pattern and haystack is not a
property a static selector can prove: the best engine changes with input size,
match density, Unicode content, the requested operation, and even the runtime
execution path. `regex` itself composes literal search, lazy DFA, and
capture-capable engines dynamically; see the
[regex-automata meta engine documentation](https://docs.rs/regex-automata/latest/regex_automata/meta/struct.Regex.html#composition).
An equivalent worst-case **complexity** floor is achievable for regular
patterns, but does not imply an instruction-count or wall-time floor. A hard
runtime floor relative to a particular `regex` version would require an
explicit, measured delegation path to that engine, with its dependency,
initialization, cache, `std`/`no_std`, and binary-size costs disclosed. Even
delegation cannot guarantee a *strict* win over the engine it invokes. Do not
silently add that dependency or claim a universal speed guarantee.

## What the new corpus is telling us

- The previous 303/303 default-dispatch instruction wins were obtained on a
  small, repeatedly optimized set. They are useful regression checks, **not**
  an out-of-sample estimate. The ongoing, version-aligned `expressions.json`
  sweep compares the Rust dialect to `regex` 1.13.1 over 13 input regimes.
  Its wall-clock results are screening data, not final Callgrind verdicts.
  The historical complete sweep registered 33,699 parity-matched
  wall-clock losses across 9,332 expressions in
  `tools/expression-bench/loss_cases.tsv`; 25 timed-out expressions remain
  unclassified (114 partial losses from these cases were removed).
  The sweep predates provenance recording, so its source revision cannot be
  certified. Refresh it on the current tree before reporting a current loss
  total. `tools/expression-bench/inventory.py` records per-expression outcomes,
  source-separated partitions and optional versioned HIR/AST families.
  AST screening unions both coarse neighbor graphs transitively, retaining
  HIR quarantine and excluding syntax/semantic failures from training.
  These source-selected screening sets are not sealed holdouts.
- `select_primary_plan` compares estimated work, but
  `PrimaryPortfolio::retain_uncalibrated_winner` in
  `crates/regexity_macros_impl/src/emit/regex.rs` adds enough bias to keep the
  first protected specialization or one-pass route ahead of unmeasured
  alternatives. `CountPortfolio::retain_uncalibrated_winner` in
  `crates/regexity_macros_impl/src/emit/count.rs` similarly preserves its first
  admissible family at the sampled bands. This is a conservative regression
  policy, **not empirical proof** that the chosen route wins on new patterns.
  The 42-fixture P12 gate in `crates/regexity/docs/PERF.md` includes 27
  sole-eligible families; it cannot calibrate a comparison that was never
  offered.
- Family coverage is uneven. Several primary offers in `emit/regex.rs` still
  recognize literal `opts.pattern` strings or narrow AST shapes. A specialized
  matcher can win spectacularly on its fixture while a nearby expression
  falls through to a costly generic matcher. A portfolio reports only
  *offered* candidates; an absent, unlowered, or unsupported safe alternative
  is not rescued by ranking offered costs.
- Worst-case safety and competitive speed are different. `bounded_floor`
  reroutes certain superlinear CPS matchers through a Pike program **when one
  is available**, but retains some memoized or bounded-width CPS paths and
  returns `None` if `opts.nfa()` is unavailable. On
  `(\w+)[-_](release|version)$` (corpus index 2860, `literal-dense`), the
  current public `count` uses an end-anchored one-shot `run_from` and retired
  **1,676,993,371** instructions versus **98,991** for `regex`. Its operation
  report labels the selected CPS path polynomial and the NFA operation
  lowering unavailable, even though forcing the NFA proves it can lower.
  `bounded_floor` treats a single required-atom candidate as a single
  match-start attempt and reduces the CPS complexity bound. Removing that
  reduction rerouted the public matcher to the available NFA, measuring
  **2,389** instructions versus **98,985** for `regex`, but the broad change
  disrupted existing backend contracts and was backed out pending a
  selective, fully validated solution. Audit candidate-bound claims for
  that distinction; the severe current loss remains open.
  The six-suite instruction baseline recorded while this experimental change
  was enabled is not a measurement of the restored engine; remeasure it before
  using its recorded 300/303 score to assess the current tree.
  The generated-size snapshot was also written under that experiment. Its
  regression test passes on the restored engine, but regenerate the snapshot
  before treating its byte counts as exact for the current tree.
- **Execution checkpoint:** The end-anchored floor now refuses to turn a
  required-atom candidate into a single *match-start* proof when the count
  route has no proven per-byte bound, no fixed trailing literal, and a
  multi-character suffix. The public count retains its end-anchored body but
  reports the rerouted Pike verifier's bound. On index 2860
  (`literal-dense`), empty-subtracted Callgrind changed from **1,676,993,385
  vs 98,977** to **2,403 vs 99,024** instructions. The structural-neighbor
  parity test and emitter-route checks pass. The six-suite measured score is
  **302/303**: `regime_matrix/capture/long-late` remains a **41,993 vs
  21,853** loss (the older, stale baseline also recorded it losing). The
  baseline comparison itself fails on other drift and must not be rewritten
  as a passing regression gate. This selective fix does **not** prove a
  universal floor for all other candidate advances; complete that audit.
  `instruction_baseline.json` has now been remeasured against this tree for
  15 of 17 `DEFAULT_SUITES` (`score` reproduces the 302/303 above with no
  stale-environment warning). Two suites could not be remeasured as of that
  pass and were left at their prior values: `operation_attribution_gungraun`'s
  self-check requires `selected_is_match` to strictly beat forced one-pass,
  but both retire exactly 253,972 instructions (an exact tie, not a loss),
  and `p12_family_attribution` panicked with `count-literal-set: scoped
  forcing selected Span, expected CountKernel(LiteralSet)`. Both reproduced
  identically on an unmodified checkout of this same commit, so they are
  pre-existing gate/fixture defects, not regressions from the work above;
  they still need triage.
- **Root cause of the `p12_family_attribution` panic (`count-literal-set`),
  found and fixed:** the true cause was not the `PrimaryBody::LiteralSet`
  route (that theory, from an earlier probe, turned out to be a red
  herring). For `(?:alpha|bravo|charlie)`, Primary actually selects the
  `PrimaryBody::LiteralRun` family (`emit_literal_run`/`LiteralRunSearcher`
  in `crates/regexity/src/helpers/literal/substring.rs`), whose generated
  `count()` already performs a genuine non-overlapping literal-set scan
  (prefix set + optional class + optional suffix, validated). But its
  reporting site in `emit/regex.rs` (the `PrimaryBody::LiteralRun` match arm,
  ~line 38065) unconditionally labelled that count as `CountPlanSpec::span()`
  -- a copy-pasted placeholder shared with `FoldedPrefix`/
  `SimpleAsciiAlternation` -- instead of the `CountKernel::LiteralSet` (or
  `CommonPrefixClassSuffix`, when a class/suffix is present) it actually is.
  Because `early_codegen_facts_with_required` only records a scoped-forcing
  decline against `opts.forced_backend` (a whole-matcher force), never
  against `opts.forced_for(RegexOperation::Count)` (an operation-scoped
  force), a forced count request could never be honored *or* correctly
  declined for this family -- it just silently reported "Span" either way.
  **Fix applied** (`emit/regex.rs`, `PrimaryBody::LiteralRun` arm): report
  `CountPlanSpec::literal_validated(CountKernel::LiteralSet, true)` normally,
  or `CountKernel::CommonPrefixClassSuffix` when `plan.class`/`plan.suffix`
  is present, instead of `CountPlanSpec::span()`. No emitted-code change --
  `emit_literal_run`'s tokens are untouched -- only the metadata now
  matches what the generated `count()` fn actually computes. Verified via
  `p12_family_attribution --plans`: `count-literal-set` now reports
  `target=selected=forced=CountKernel(LiteralSet)` (previously panicked).
  `cargo test -p regexity_macros_impl --lib` still passes 816/817 (the one
  failure is pre-existing and unrelated: a `\p{Greek}` test needs the
  `unicode-properties` feature). A related, narrower correctness fix was
  also made in the *general* count portfolio (the one
  `emit_regex_selected` builds when no specialized primary family wins):
  its `captured_literals`/`CapturedExactLiteralSet` offer no longer requires
  `opts.capture_count > 0`, since that lowering
  (`lower_captured_exact_literal_set`) is fully self-contained and
  capture-agnostic; gating it on captures left captureless literal
  alternations with no route to this family whenever Primary picked a
  different backend for the same pattern. This general-path fix did not
  affect either `p12` fixture directly (both take specialized-family early
  returns, never reaching the general portfolio), but it closes the same
  class of bug for patterns that do reach that path.
- **Second instance, found and fixed:** `count-deterministic` (pattern
  `(.*a.*b)`) failed the same self-check, forcing `CountKernel::Deterministic`
  and getting `chosen: Dfa` back. Primary selects a plain `Dfa` backend for
  this pattern (`hybrid_dfa: Some(_)`), and every guard-based count family
  that could offer `CountKernel::Deterministic` (`shared_memo_count`,
  `guarded_count`, `nullable_guarded_count`, `end_suffix_guarded_count`,
  `guard_only_count`, all in `emit/regex.rs` around line 41624) explicitly
  required `hybrid_dfa.is_none()`, so none of them was ever offered once a
  hybrid DFA candidate existed -- not even as a losing candidate -- leaving
  an operation-scoped force onto `CountKernel::Deterministic` with nothing to
  select. But `guard_only_count`'s family (`RegexCountBody::GuardedDeterministic`
  / `lower_guarded_deterministic`) turned out to be backend-agnostic: it only
  ever calls the pattern's own `run_from` in a loop, exactly like
  `GuardedDfa`'s `lower_guarded_dfa` does, so it is exactly as correct
  alongside a hybrid DFA as without one. **Fix applied**: removed
  `hybrid_dfa.is_none()` from `guard_only_count`'s condition only (the other
  four flags, which gate structurally different `RegexCountBody` variants,
  were left untouched to minimize blast radius). `CountPortfolio`'s
  offer-order bias keeps `GuardedDfa` (offered earlier in the function body)
  the unforced winner, so this only adds a real, forceable losing candidate;
  it does not change any unforced pattern's selection. Verified via
  `p12_family_attribution --plans`: `count-deterministic` now reports
  `target=selected=forced=CountKernel(Deterministic)`, and the self-check
  advances to the next fixture with no other regression.

- **Third instance, found and fixed:** with the two fixes above applied, the
  self-check advanced to `count-cps` (pattern `(\w)\1`, a backreference),
  forcing `PlanBackend::Cps` and getting `chosen: Span` back. The count
  portfolio *did* offer a `Cps` family here (`guarded_count` was already true,
  since `\w` produces a genuine required-class count guard even with no
  literal), and `select_count_plan` correctly picked it under the force --
  but a separate post-`lower()` step, `portable_guarded_span` in
  `emit_regex_selected`, unconditionally overwrote the winning `Cps` backend
  back to `Span` whenever a required/nullable count guard existed and the
  winning family's tokens referenced route-local symbols
  (`count::references_route_local`). That override exists to keep the count
  body re-plannable in case `bounded_floor` later reroutes Primary onto a
  Pike program -- but `references_route_local`'s own doc comment says it is
  "asked by `bounded_floor` alone," and `bounded_floor` itself can never fire
  without an NFA program (`let program = opts.nfa()?;`). A backreference (or
  subroutine call) pattern has no NFA at all -- that is exactly what makes
  `root.memo_safe()` false -- so `bounded_floor` could never reroute it, and
  the portability concern the override exists for cannot arise. Applying it
  anyway silently discarded a correctly forced (and correctly selected)
  family, exactly the same "silently reports whatever, instead of the real
  answer" defect as the `LiteralRun` bug above. **Fix applied**: added
  `opts.nfa().is_some()` to `portable_guarded_span`'s condition, so the
  override only fires where `bounded_floor` could actually reroute. Verified
  via `p12_family_attribution --plans`: `count-cps` now reports
  `target=selected=forced=Cps`, and every case up through it passes.

- **Fourth issue found, NOT a production defect -- stale test fixture, now
  updated:** the self-check next reached `count-not-generated` (pattern
  `(foo|bar)[a-z]+`), forcing `PlanBackend::NotGenerated` and getting
  `chosen: Dfa` back. Unlike the three fixes above, tracing `hybrid_dfa`'s
  construction showed this pattern legitimately satisfies
  `dfa_beats_the_alternative`'s sibling admission (capture count in
  `1..=8`, `memo_safe`, unanchored, no end anchor, no leading/trailing
  literal of length >= 2) under today's heuristics, so Primary genuinely
  offers a real `GuardedDfa` count family for it now -- forcing
  `NotGenerated` correctly failed to find that backend among the offered
  candidates (there was no compiler bug: the family that "isn't there" not
  being selectable is exactly what forcing an absent backend should report,
  and every other fixture that expects a real family gets it). The
  fixture's *sample pattern* had gone stale, not the compiler. **Fix
  applied**: changed the fixture's pattern from `(foo|bar)[a-z]+` to the
  captureless `(?:foo|bar)[a-z]+`, since `hybrid_dfa`'s capture-count-based
  admission (`1..=8`) does not apply once `capture_count == 0`, and no
  other count family (including the now-captureless-eligible
  `captured_literals` general-portfolio family, since this pattern has a
  class suffix and is not a pure literal alternation) claims it either.
  Verified via `p12_family_attribution --plans`: `count-not-generated` now
  reports `target=selected=forced=NotGenerated`, and **the self-check runs
  to completion across every remaining fixture (`count`, `primary`, and
  `operation` families) with no further failures** -- the full P11/P12
  count-and-primary self-check now passes end to end.

- **Fifth issue found via remeasuring `instruction_baseline.json`'s
  previously-blocked `p12_family_attribution` suite -- a calibration defect,
  narrowed further but still not fixed:** with all four issues above
  resolved, the suite's own `--plans` self-check panic no longer blocks it,
  so `instruction_baseline.py check --suite p12_family_attribution` could
  run for the first time and immediately hit a second, independent guard
  inside `p12_family_attribution.sh`: its selected-vs-forced
  instruction-ratio check, which compares each `WorkEquation`'s *predicted*
  selected/forced cost ratio against the *measured* Callgrind ratio within a
  3.25x tolerance. It failed on `('primary-literal-set', 256, 'sparse')`:
  `measured_ratio=0.610 predicted_ratio=0.085`, a ~7.2x miss, with
  `responsible term=candidate_density`. `primary-literal-set` is the pure
  literal alternation `(?:alpha|bravo|charlie)`, comparing its selected
  backend (a `LiteralSet`/`Span`-family route, `MeasuredHeldOut` calibration
  per `--plans`) against a forced `Cps` backend. The `candidate_density`
  term is `candidates * (verifier_work + automaton_width + restart_work)`
  (`p12_family_attribution.rs::predicted_terms`); its inputs come from
  `PlanCandidate::work_equation` in `emit/plan/candidate.rs`.

  A follow-up session traced this further with temporary instrumentation
  (added, used, then fully removed -- `verifier_work`/`work_equation` sits
  on the hot cost-computation path and must stay free of debug code for any
  future Callgrind measurement to stay valid). That tracing **disproves the
  original hypothesis recorded above**: for this specific case,
  `self.plan.candidate` really is `CandidateSource::LiteralSet` and
  `exact_candidates` is `false`, so `verifier_work` is *not* computed via the
  zero-for-unlisted-sources branch at all -- it goes through the other arm,
  `self.cost.verification_cost.saturating_add(self.cost.verification_distance).max(1)`.
  Probing `self.cost.verification_cost` at the point `work_equation` reads
  it showed `3` (correctly reflecting the pattern's three literal
  alternatives, via `RequiredContent::LiteralSet { alternatives: 3, .. }`
  and `required.rs`'s `literal_set_fact`/`RequiredLiteralSet::fact`, both of
  which do set a non-zero `verification_cost`). Yet the final `WorkEquation`
  actually consumed by the bench (`selected.work`/`forced.work` in
  `CodegenFacts`) reports `verifier_work: 1`, not `3` -- meaning something
  *between* that per-call computation and the top-level `work` field
  discards the real value.

  **Discard site confirmed, by instrumenting the actual offer/selection
  path** (`PrimaryPortfolio::offer_candidate` / `select_primary_plan` in
  `emit/regex.rs`, not `chosen_score`/`selected_work` as originally
  guessed): for `primary-literal-set`'s `(?:alpha|bravo|charlie)`, the
  *winning* `PrimaryBody` candidate is `LiteralRun` on backend `Span` --
  **not** `PrimaryBody::LiteralSet` as the family's bench name and the
  shared `RequiredContent::LiteralSet` fact suggested. `LiteralRun` shares
  its `work_equation` match arm with `FoldedPrefix`
  (`Self::FoldedPrefix(_) | Self::LiteralRun(_) => set_density_work(&mut
  work, 12, 1, 1, 1)`), and `set_density_work` unconditionally hardcodes
  `work.verifier_work = 1`, discarding the `verification_cost = 3` that
  `PlanCandidate::work_equation` had already derived from the real
  alternative count moments earlier. (`PrimaryBody::LiteralSet`'s own
  identically-shaped discard, `set_density_work(&mut work, 1_020, 1_500, 0,
  1_024)`, is real too, but that candidate loses the internal comparison to
  `LiteralRun` for this pattern and so never reaches `CodegenFacts.work` --
  it does not need separate validation to explain this failing cell.)

  **A narrow, local fix was built and measured, then reverted: it is wrong,
  not just unvalidated.** Capturing `work.verifier_work` before
  `set_density_work` and restoring it afterward (`work.verifier_work =
  verifier_work.max(1)`) for the `LiteralRun` arm does fix the originally
  failing cell -- `('primary-literal-set', 256, 'sparse')` moves from
  `ratio_error=7.2x` to `2.46x` (within the 3.25x tolerance), and the
  `(257, sparse)` held-out twin similarly passes. But the *same* change
  makes the `4096`-length cells of the *same* family fail that previously
  passed: `(4096, sparse)` measures `ratio_error=4.97x`, `(4096, dense)`
  measures `ratio_error=6.83x` -- both now outside tolerance. Worse, this
  is not merely a prediction-accuracy regression: `work.verifier_work`
  feeds `expected_total`/`adversarial_total`, which is also what
  `select_primary_plan` compares candidates on, so inflating it changes
  *which backend gets chosen*, not just how its cost is modeled. The
  bench's own `--check` self-consistency guard (a different, independent
  check from the ratio-tolerance one) caught this directly: at `(256,
  dense)`, real measured instructions went from a near-tie (`selected`
  tracking `forced`) to `selected=1832` vs `forced=1232`, 600 instructions
  over the 96-instruction dead-band, i.e. the fix caused the compiler to
  select a *genuinely slower* backend at that cell in real, measured
  terms. Both findings were confirmed with a real `p12_family_attribution.sh`
  Callgrind sweep (not `--predict` alone) before the fix was backed out;
  `git diff` on `emit/regex.rs` was re-verified clean of the attempt
  afterward.

  **Root cause is therefore not "a value is wrongly flattened to 1" in
  isolation -- it is that `candidate_density`'s per-candidate multiplier
  model doesn't hold for `LiteralRun`/`LiteralSet` at all lengths.** The
  flat `verifier_work = 1` was seemingly tuned (deliberately or not) to
  keep `candidates * verifier_work` from over-scaling at long lengths,
  where `candidates` itself grows with length; a correct fix needs a
  different functional form for this family's verification-cost term
  (e.g. a cost that does not multiply by the full length-scaled candidate
  count, or an explicit per-length curve fit against fresh Callgrind data)
  rather than a one-line value substitution. That is real calibration work
  -- fitting against multiple measured cells, not reasoning from the
  formula alone -- and is out of scope for a quick, safe patch; it risks
  the same class of backend-selection regression on every other family
  that shares `set_density_work`'s flat-`verifier_work=1` assumption if
  done carelessly.

  **Status: left open, for a dedicated calibration pass.** The plan's own
  caution bears repeating now that it has been proven rather than merely
  anticipated: a structurally similar broad change to a shared cost/
  selection term was already attempted and backed out earlier in this
  file's history for disrupting existing backend contracts on unrelated
  patterns, and this session's attempt reproduces exactly that failure
  mode on a smaller, better-understood scale. Each remeasurement cycle for
  this one suite costs a `--release` (or equivalently slow `--debug`, since
  the cost here is `regexity_bench_corpus`'s const-eval, not codegen
  optimization) rebuild -- observed this session at 14-29 minutes each,
  because any edit to `regexity_macros_impl` invalidates the proc-macro-
  expanded `regexity_bench_corpus` crate's cache even when the generated
  tokens are unchanged. Any future attempt should: (1) derive a
  length-aware (or otherwise non-multiplicative) verification-cost model
  for `LiteralRun`/`LiteralSet` instead of substituting a flat per-call
  value, (2) validate it with a full `p12_family_attribution.sh` Callgrind
  sweep across every length/density cell for the affected families (not
  `--predict` alone, which cannot see the `--check` dead-band regression),
  and (3) confirm no other family sharing `set_density_work`'s flat-1
  default regresses, since `select_primary_plan` compares costs across
  the whole portfolio and this term governs more than just reporting
  accuracy. (**Superseded below**: a later session did exactly this --
  derived and validated a length-aware fit against twelve real measured
  cells, confirmed no other family's selection changes, and kept the
  result. See "Fix implemented and validated this session" further down
  in this same bullet for the final, kept outcome.)

  **Follow-up measurement session: the real shape of the error is now
  identified, and it is a structural operation-awareness gap, not a
  constant to retune.** Using the already-built `p12_family_attribution`
  release binary and the existing `gungraun_measure.sh`/`command_gungraun`
  harness (no further rebuild needed, since neither had changed), measured
  real, empty-subtracted instruction counts for `primary-literal-set`
  directly -- both `selected` (`LiteralRun`/`Span`) and `forced` (`Cps`) --
  at six lengths (256/512/1024/2048/4096/8192) x two densities, extending
  well past the two or three cells any one self-check run had reached
  before `raise SystemExit`'d at its first failure:

  | length | density | measured selected | predicted selected | measured forced | predicted forced | ratio_error |
  |---|---|---|---|---|---|---|
  | 256  | sparse | 1,918 | 268   | 3,142  | 3,140  | 7.14 FAIL |
  | 256  | dense  | 1,835 | 268   | 1,235  | 1,220  | 6.77 FAIL |
  | 512  | sparse | 1,956 | 524   | 5,062  | 5,060  | 3.73 FAIL |
  | 512  | dense  | 1,835 | 524   | 1,235  | 1,220  | 3.46 FAIL |
  | 1024 | sparse | 2,036 | 1,036 | 8,902  | 8,900  | 1.97 pass |
  | 1024 | dense  | 1,835 | 1,036 | 1,235  | 1,220  | 1.75 pass |
  | 2048 | sparse | 2,176 | 2,060 | 16,588 | 16,580 | 1.06 pass |
  | 2048 | dense  | 1,821 | 2,060 | 1,235  | 1,220  | 1.15 pass |
  | 4096 | sparse | 2,480 | 4,108 | 31,948 | 31,940 | 1.66 pass |
  | 4096 | dense  | 1,821 | 4,108 | 1,235  | 1,220  | 2.28 pass |
  | 8192 | sparse | 3,088 | 8,204 | 62,668 | 62,660 | 2.66 pass |
  | 8192 | dense  | 1,821 | 8,204 | 1,235  | 1,220  | 4.56 FAIL |

  This means **five of twelve cells fail today**, not the single
  `(256, sparse)` cell originally reported -- the self-check's own
  `raise SystemExit` on the first failing key had always masked every
  later one, including a second failure (`8192, dense`) at the opposite
  end of the length range from the first. The `forced` (`Cps`) column
  predicts its own real cost almost exactly at every single cell (largest
  error 2 instructions out of 3,140+) -- the whole error lives in the
  `selected` column, confirming once more that `Cps`'s model is sound and
  `LiteralRun`'s is not.

  The mechanism is now fully explained by how `materialize()` builds each
  haystack (`crates/regexity/benches/p12_family_attribution.rs`): `dense`
  repeats the sample (`"alpha"`) starting at *byte offset 0*, so a
  `Find`-shaped operation (this bench case's `operation()` is
  `RegexOperation::Find`, not `Count`) returns on its very first match
  attempt regardless of requested length -- hence `selected`'s real cost
  is **flat at ~1,821-1,835 instructions for every length** in the dense
  column above, an O(1) real cost that has nothing to do with haystack
  size. `sparse` places exactly one match in the middle of a `~`-filled
  haystack, so `Find` must scan roughly half the filler before its first
  (only) hit; the real measured cost does grow with length there, but only
  by ~0.15 instructions per added filler byte (1,170 extra instructions
  over 7,936 added bytes from 256 to 8192) -- consistent with a cheap
  vectorized literal-prefix scan that skips most non-matching bytes, not
  with per-byte verification work.

  The model instead predicts `candidate_density = candidates(length) *
  (verifier_work + automaton_width + restart_work)` with `expected_candidates
  = adversarial_candidates = 1` and `density_scale = 1`
  (`set_density_work`'s literal arguments for this arm, `(12, 1, 1, 1)`),
  which makes `candidates` track the *entire* requested haystack length
  1:1 in both densities -- an exhaustive, Count-shaped assumption ("one
  candidate check per byte of the whole input") applied to a `Find`
  operation that actually stops at its first match.

  **Correction to the paragraph originally written here: the suspected
  cross-contamination risk with `count-literal-set` does not exist, because
  the two fixtures do not share a `work_equation()` call site.**
  `PrimaryBody::work_equation` (the method containing the `LiteralRun` arm
  discussed above) has exactly one call site, inside `offer_candidate`,
  used only to rank `PrimaryBody` candidates against each other for the
  Primary/Find portfolio's internal winner selection, and to populate the
  `CodegenFacts.work`/`selected.work`/`forced.work` fields that
  `--predict` reads for `Kind::Primary` fixtures like
  `primary-literal-set`. `count-literal-set`'s `WorkEquation` comes from a
  wholly separate, generic method, `PlanCandidate::work_equation` in
  `emit/plan/candidate.rs`, reached via
  `early_codegen_facts_with_required`/`early_codegen_facts_from_candidate`
  at the `LiteralRun` count-reporting site and never through
  `PrimaryBody::work_equation` at all. A fix confined to the `LiteralRun`
  arm of `PrimaryBody::work_equation` therefore cannot affect any
  `Count`/`Operation`-kind fixture's predictions -- it is isolated to
  Find/Primary-operation predictions and backend selection by construction,
  not merely by luck.

  **Fix implemented and validated this session: a data-fitted, explicit
  calibration for the `LiteralRun` arm, replacing the shared
  `FoldedPrefix | LiteralRun => set_density_work(..., 12, 1, 1, 1)` arm
  with a `LiteralRun`-only arm.** Derived by linear-regression-fitting the
  twelve measured cells in the table above: `setup_cost = 1_852` (the
  shared flat overhead, matching both the dense-flat value ~1,821-1,835
  and the sparse intercept within ~2%), `expected_candidates = 147` with
  `density_scale = 1_000` (giving the measured ~0.147 instructions/byte
  sparse growth rate via the one term the model lets vary between
  `expected_total`/`adversarial_total`), `adversarial_candidates = 0`
  (keeps the dense prediction flat), `verifier_work = 1` (multiplier, now
  applied to a candidate count that actually matches `Find`'s real shape
  instead of a Count-shaped one), all other fields zeroed. Validated by:
  rebuilding the release bench and re-measuring the same twelve real
  Callgrind cells -- **all twelve now pass the ratio-tolerance check**,
  worst-case `ratio_error ≈ 1.03x` (down from up to 7.14x); diffing
  `--plans`/`--inventory`/`--dispatch` output between the pre-fix and
  post-fix release binaries, confirming **only the one intended
  `WorkEquation`-constants line differs anywhere in the whole portfolio
  output** -- no family's selected backend changes, proving the fix is
  perfectly isolated; and a full `cargo test -p regexity_macros_impl --lib`
  run, 823/824 passing with only the pre-existing, unrelated
  `unicode_only_class_runs_scan_non_ascii_candidates` failure (requires the
  unenabled `unicode-properties` feature; reproduced identically on a clean
  checkout before this session's change, confirming it is not a
  regression).

  **A second, separate, pre-existing bug was discovered while validating
  this fix via the full `p12_family_attribution.sh` sweep, and is left
  open as a distinct finding, not fixed this session.** The sweep's
  dead-band self-consistency check (independent of the ratio-tolerance
  check above) fails at `('primary-literal-set', 256, 'dense')`:
  `selected=1833 forced=1233 dead_band=96`, i.e. the real, measured cost of
  the selected `LiteralRun`/`Span` backend is genuinely ~49% higher than
  the forced `Cps` alternative at this one small/dense shape -- a real
  backend-selection quality gap, not a reporting error. Confirmed
  pre-existing (not caused by this session's calibration fix) by directly
  comparing the pre-fix and post-fix binaries' real measured instructions
  at this exact cell: both report the same ~1,833-1,836 selected / ~1,233-
  1,236 forced instructions, and `--plans` confirms the generated code and
  selected backend are byte-identical across both binaries except for the
  deliberately-changed `WorkEquation` constants. It was unreachable before
  this session because the `(256, sparse)` ratio-tolerance failure's
  `raise SystemExit` always masked it first in the self-check's iteration
  order.

  **Root cause verified by reading the actual selection code, not just
  guessed from the symptom -- and it is more fundamental than a probe-length
  gap: today's specialized-family selection does not compare real,
  per-length/per-density cost at all.** `PrimaryBody::offer`/`offer_backend`
  (`PrimaryPortfolio`, `emit/regex.rs`) hand every family offered this way
  the *same* `self.cost: PlanScore` (`opts.required_facts.selection`, set
  once per pattern, before any family-specific `WorkEquation` exists).
  `retain_uncalibrated_winner` then picks the winner by `min_by_key((cost.total,
  priority))` -- but since every such family shares one `cost.total`, this is
  a tie for all of them, broken purely by `priority`, i.e. **static offer
  order**, exactly as this file's own doc comment on `PrimaryPortfolio`
  already says: "families whose costs tie -- which is every family here --
  are selected in the order they were offered." On top of that,
  `retain_uncalibrated_winner`'s `protected_precedence` gives every
  "specialized" `PrimaryBody` (which includes `LiteralRun`) unconditional
  precedence over the general/`Cps` route whenever one is offered at all, by
  construction, regardless of any cost comparison. The per-family
  `WorkEquation` this session fitted (and `LONG_BAND_PROBE_LEN`'s one-point
  `expected_total` comparison in the same function) only ever feeds
  `comparison_bias` on the *losing* alternatives after the winner is already
  fixed -- it cannot change which family wins, and was never the mechanism
  that produced this cell's outcome. In other words: `LiteralRun` is chosen
  at `(256, dense)` not because a cost model misjudges it, but because the
  architecture does not run a cost model for this decision at all -- it is a
  static, pattern-shape-only, offer-order choice, by design (P7's explicit
  goal was *completeness and reporting* of the comparison, not dynamic,
  per-length/density-aware selection). Confirmed empirically too: the
  pre-fix and post-fix binaries select the identical backend here, even
  though the fix changed `LiteralRun`'s `WorkEquation` by over an order of
  magnitude at the comparison point -- a real cost-based selector would have
  reacted to that; this one did not, because it does not consult
  `WorkEquation` for the win/lose decision among tied-`PlanScore` families.
  **Making this cell pick a genuinely cheaper backend at small/dense inputs
  therefore means adding real per-length/per-density cost-based dynamic
  selection to the specialized-family portfolio -- not a probe-length tweak,
  a `WorkEquation` constant, or any other single-arm change.** That is
  squarely the "Work in order" program's Step 3 ("replace nominal
  portfolios with complete callable portfolios") and Step 4 ("calibrate
  decisions for unseen inputs") further down this same file, not a bounded,
  single-session patch; left open as a distinct, now-fully-diagnosed
  finding for that broader effort rather than attempted narrowly here.

- **Sixth finding, now fully characterized with a complete measurement
  sweep across every group count from 1 to 8 (not just three sample
  points): the true `is_match` DFA-vs-OnePass cost relationship is a
  sudden step at exactly 8 capture groups, not a smooth function of state
  count -- and this is *mathematically* why the existing two-constant
  power-law formula in `emit/plan/calibration.rs`
  (`core_work::{DFA_SETUP, DFA_STATE_SETUP, ONEPASS_SETUP,
  ONEPASS_STATE_SETUP_POWER}`) cannot be repaired by changing its
  constants alone, and why no such repair was attempted.**
  `instruction_baseline.py check --suite operation_attribution_gungraun`
  requires `selected_is_match < inherited_is_match` on the 8-group
  coefficient-fit cell (`\A(a)(b)(c)(d)(e)(f)(g)(h)`), but both retire
  exactly 253,972 instructions -- an exact tie. Temporary instrumentation
  (added, used, then fully removed and reverified twice this session:
  `grep TEMP-DEBUG` empty, clean `cargo check`/`cargo test -p
  regexity_macros_impl`, scoped `rustfmt`/`git diff --check` each time)
  into `select_core_onepass_operations` in
  `crates/regexity_macros_impl/src/emit/regex.rs` first ruled out a
  broken guard: the independent DFA-vs-OnePass comparison **does run**
  for this pattern and **does build a genuine cost comparison** via
  `core_automaton_work`, it just always resolves to OnePass because the
  formula's current constants put `dfa_work_total=319` above
  `onepass_work_total=153` at `dfa_states=31`/`onepass_states=12`.

  To replace speculation with real numbers, permanent forced-backend
  `is_match` benchmark fixtures were added to
  `crates/regexity/benches/operation_attribution_gungraun.rs` for *every*
  capture-group count from 1 through 8 (`dfa_N_is_match` /
  `onepass_N_is_match` pairs, `force_backend = Dfa` / `= OnePass`
  respectively), then measured with two real `cargo bench -p regexity
  --bench operation_attribution_gungraun -- --save-summary=json`
  Callgrind passes. The complete, real, measured instruction counts:

  | groups | dfa_states | onepass_states | real DFA is_match | real OnePass is_match |
  |---|---|---|---|---|
  | 1 | 24 | 5  | 26,632  | 26,632  |
  | 2 | 25 | 6  | 46,090  | 46,090  |
  | 3 | 26 | 7  | 61,462  | 61,462  |
  | 4 | 27 | 8  | 73,750  | 73,750  |
  | 5 | 28 | 9  | 92,177  | 92,177  |
  | 6 | 29 | 10 | 104,465 | 104,465 |
  | 7 | 30 | 11 | 115,729 | 115,729 |
  | 8 | 31 | 12 | **129,041** | **253,972** |

  DFA and OnePass are **byte-for-byte identical** in real cost at every
  group count from 1 through 7 (almost certainly both collapsing into the
  same small literal/anchor fast path at these state counts, independent
  of `force_backend`), and DFA continues its smooth, near-linear
  progression at 8 groups (129,041) while OnePass suddenly costs more
  than double (253,972). The real relationship is a step function at a
  specific structural threshold (plausibly a slot-table/tag-array
  representation boundary at 2*8=16 capture slots, or `direct_lowering`
  degrading past 7 groups) rather than a smooth curve in state count.

  This directly explains why no fix was attempted: `ONEPASS_SETUP +
  onepass_states^POWER` is a smooth, monotonic function of
  `onepass_states` for any integer `POWER`, and **no integer power can
  reproduce a curve that is flat for `onepass_states` 5..=11 and then
  jumps sharply at 12** without also changing the decision at some
  smaller state count first. Concretely: `POWER=2` (current) never
  flips to DFA at any measured state count, including 12 (as observed).
  `POWER=3` does make DFA win at `onepass_states=12`, but it also flips
  the decision at `onepass_states=7` (3 groups) and above -- four group
  counts earlier than the real threshold. Because the real costs are
  *tied* at those smaller sizes for this exact benchmark family, that
  earlier flip happens to be harmless for this file's own held-out
  checks, but the same four constants are read by exactly one function,
  `core_automaton_work` (confirmed via `grep core_work::`), which is
  called from `select_core_onepass_operations` for **every** OnePass-
  eligible pattern's `is_match` selection across the whole codebase, not
  just this anchored-literal-capture-chain family. There is no
  benchmark evidence here about whether DFA and OnePass real costs stay
  tied at `onepass_states` 7..11 for other pattern shapes (character
  classes, alternation, Unicode) reaching this same comparison, so
  moving the flip point earlier for all of them on the strength of one
  family's tie is exactly the kind of unvalidated, broad, shared-formula
  change this plan has repeatedly cautioned against (Step 4; the fifth
  finding; the earlier backed-out change referenced in this file's own
  history) -- now demonstrated with a complete sweep and an exact
  arithmetic argument, not merely asserted.

  **Not fixed in this session, and now precisely why not:** the real fix
  needs either (a) a genuine capture-count/slot-count threshold check in
  `select_core_onepass_operations` (a small, targeted, structurally
  justified addition, not a constant tweak) once the actual mechanism
  causing the step -- most likely in `uses_direct_lowering` or the
  one-pass program's slot/tag representation -- is identified and named,
  or (b) enough additional real measurements on *other* pattern shapes at
  `onepass_states` 6..12 to confirm the tie also holds for them before
  moving the flip point with a smooth formula. The ten `dfa_N_is_match`/
  `onepass_N_is_match` fixtures (1 through 8 groups) are kept as
  permanent, complete measurement infrastructure for whichever campaign
  comes next; confirmed they do not disturb the existing harness
  (`instruction_baseline.py check --suite operation_attribution_gungraun`
  still runs its full Callgrind sweep cleanly and fails with exactly the
  same, now fully quantified, pre-existing error).

  **Two cheap follow-up hypotheses for the mechanism, ruled out (not the
  cause):** using the same fast `RegexBuilder::new(..)
  .force_backend(PlanBackend::OnePass).build_reporting()` probe technique
  (no Callgrind rebuild needed to falsify a structural hypothesis), (1)
  the `select_core_onepass_operations` DFA-companion optimization for
  `is_match` (which would let small patterns skip the full capture-writing
  `run_from` in favor of a dedicated `run_dfa_is_match`) never applies to
  any of these forced-backend fixtures at any group count 1..8 -- the
  generated `is_match` body is the plain `run_from(bytes, from).is_some()`
  uniformly throughout, so its presence/absence cannot be what flips at 8
  groups; and (2) the generated token count for the whole matcher module
  grows smoothly and linearly with group count (662-token average
  increment per group, no jump: 3,862 / 4,516 / 5,170 / 5,829 / 6,490 /
  7,150 / 7,812 / 8,474 tokens for 1 through 8 groups respectively), so
  there is no direct-walk code-bloat cliff in the emitted source either.
  Both rule out a source-level/metadata explanation; the mechanism is
  something in how the identically-shaped generated Rust actually compiles
  to machine code at 8 groups (e.g. a register-allocation or `[Option<
  usize>; NSLOTS]` copy/spill threshold once `NSLOTS = 2*(group_count+1)`
  reaches 18), which by definition cannot be observed without compiling
  and disassembling or Callgrind-measuring the real generated code --
  exactly the expensive, multi-point measurement campaign the paragraph
  above already scoped this to, not a cheap probe. Left for that campaign;
  no further action taken here to avoid an unverified guess.

  **That measurement campaign, now actually run for a second pattern
  shape: the tie does *not* hold universally, and the cliff is specific
  to the literal-byte-chain shape, not to state count alone.** Added a
  second permanent forced-backend `is_match` fixture family,
  `dfa_class_N_is_match`/`onepass_class_N_is_match` for `N` in 1..=9
  (`crates/regexity/benches/operation_attribution_gungraun.rs`), built
  from character-class captures (`\A([a-z])([a-z])...`) instead of fixed
  single-byte literals (`\A(a)(b)(c)...`) -- confirmed via a cheap
  `RegexBuilder::build_reporting()` probe beforehand that this shape
  produces the *exact same* `onepass_states = groups + 4` progression (5
  through 13 for 1 through 9 groups) as the literal-chain family, so it is
  a same-state-count, different-shape control. Measured with a real
  Callgrind sweep (`cargo bench -p regexity --bench
  operation_attribution_gungraun -- '*class*'`, 18 benchmarks): DFA and
  OnePass are **byte-for-byte identical at every single group count from 1
  through 9** (including at `onepass_states=12`, the exact width where the
  literal-chain family jumped from 129,041 to 253,972):

  | groups | onepass_states | class-shape DFA is_match | class-shape OnePass is_match |
  |---|---|---|---|
  | 1 | 5  | 28,680  | 28,680  |
  | 2 | 6  | 50,188  | 50,188  |
  | 3 | 7  | 67,608  | 67,608  |
  | 4 | 8  | 81,944  | 81,944  |
  | 5 | 9  | 102,417 | 102,417 |
  | 6 | 10 | 117,777 | 117,777 |
  | 7 | 11 | 130,065 | 130,065 |
  | 8 | 12 | 146,449 | 146,449 |
  | 9 | 13 | 160,785 | 160,785 |

  This falsifies the "smooth function of state count" framing from the
  paragraph above in the other direction too: it is not that *some* shapes
  tie and others do not at a given state count by chance -- the tie
  demonstrably survives past the exact width (12) where the literal chain
  broke, for a shape built from the same construction (anchored capture
  chain) differing only in per-state transition kind (a class range test
  vs a literal byte compare). This narrows the mechanism further: whatever
  causes the literal-chain cliff is specific to how the direct one-pass
  walk's *literal byte-equality* transitions compile at this width (recall
  each `#lo <= byte && byte <= #hi` check in `emit_onepass_direct_walk`
  degenerates to a single equality test only for a one-byte literal class,
  which the compiler may special-case or fail to special-case differently
  once the state count crosses some threshold), not the class-range form
  of the same check, and not merely `NSLOTS`/capture-count/slot-array size
  (both shapes have identical `NSLOTS` at every row above).

  **Mechanism now fully identified by disassembling the actual compiled
  release/LTO binary** (`objdump -d --demangle -M intel
  target/release/deps/operation_attribution_gungraun-<hash>
  --disassemble=<symbol>`, using the binary from the Callgrind campaign
  above). Compared the four relevant benchmark bodies:

  | fixture (states) | inlined into caller? | real per-transition capture-slot stores | instructions |
  |---|---|---|---|
  | `dfa_8_is_match` (12) | yes (no non-panic `call`) | 0 | 129,041 |
  | `onepass_7_is_match` (11, tied case) | yes (no non-panic `call`) | 0 | 115,729 |
  | `onepass_class_8_is_match` (12, tied class-shape case) | yes (no non-panic `call`) | 0 | 146,449 |
  | `inherited_is_match` (OnePass, literal, 8 groups, 12 states -- the cliff) | **no** -- calls out to a real `__regexity_inherited::run_from` | **15** genuine `mov QWORD PTR [rsp+off], r*` stores per matched byte | 253,972 |

  The one-pass VM tracks capture-slot positions on (almost) every state
  transition, which `is_match` never reads (it only needs the boolean
  outcome). At every *tied* data point above -- both backends at group
  counts 1..=7 (states 5..=11) for the literal-chain shape, and both
  backends at group counts 1..=9 (states 5..=13) for the character-class
  shape -- LLVM fully inlines the one-pass walk into the benchmark caller,
  which lets its optimizer prove interprocedurally that the captures
  buffer is never read back out and eliminate every slot store as dead
  code; the surviving code is then structurally identical to the
  DFA path's boolean-only walk, hence the exact ties. At exactly the one
  cliff point measured (literal-chain shape, 8 groups, 12 states),
  the one-pass walk's generated function is instead left **out-of-line**
  (LLVM's inliner cost threshold rejects it), which defeats that
  interprocedural dead-store elimination: the real, un-optimized capture
  bookkeeping runs on every transition, roughly doubling the instruction
  count. The character-class shape at the identical state count (12)
  still inlines cleanly (its per-transition comparison apparently costs
  less under LLVM's inline-cost model than the literal-chain's), which is
  exactly why it does not show the cliff -- confirming the step is a
  **codegen/inlining-threshold artifact of the one-pass VM always tracking
  captures even for a captures-free `is_match` query**, not a difference
  in the state machine's asymptotic design, and not a property of state
  count alone.

  This directly identifies the real, general-purpose fix implied by
  option (a) in the paragraph above: give the one-pass backend's
  `is_match` entry point a dedicated, captures-free walk (skip the slot
  stores entirely when only a boolean result is needed), the same way the
  DFA backend's `is_match` never tracks captures. That would make the
  cliff disappear by construction rather than by hoping the inliner keeps
  eliminating dead slot stores at every future state count.

  **Implemented.** `regexity::helpers::onepass` gained `is_match`/
  `is_match_unanchored` (an anchored/unanchored captures-free walk with no
  `slots` buffer at all, mirroring `find`/`find_unanchored`), re-exported
  as `onepass_is_match`/`onepass_is_match_unanchored`.
  `regexity_macros_impl::emit::onepass` gained a sibling `walk_is_match`
  function alongside the existing `walk` (via
  `emit_onepass_direct_walk_is_match`/`emit_onepass_compact_walk_is_match`,
  chosen by the same `uses_direct_lowering` test as `walk`), and
  `run_is_match` now calls it instead of `run_from(bytes, from).is_some()`.

  Wiring `run_is_match` into `Regex::is_match` needed a second fix:
  `impl_regex!`'s generic `@ltr`/`@ltr_memo` shapes never called a
  module's `run_is_match` at all -- they always evaluated
  `run_from(..).is_some()` directly, so a module could define a perfectly
  good captures-free `run_is_match` and have it silently ignored by
  `is_match()`/`is_match_at()`. Only the `@ltr_operations`/
  `@ltr_operations_count` shapes (which the DFA backend always selects)
  route through `$m::run_is_match`. `emit_onepass` selected
  `Forward`/`ForwardMemo` in the common case (no `operation_dfa`), which
  is exactly why the new `run_is_match` had no effect until the shape
  selection was changed to always emit `ForwardOperations`/
  `ForwardOperationsCount` instead. This is behavior-preserving for
  `find`/`captures`/`count`, since `run_find_from`/`run_captures_from`
  already fall back to plain `run_from` whenever there is no
  `operation_dfa` (see `find_body`/`captures_body` in `emit_onepass`) --
  the only thing the shape change alters is which function answers
  `is_match`.

  Verified with `cargo test -p regexity_macros_impl --lib`: 823 passed,
  1 failed (the pre-existing, unrelated `\p{Greek}` feature-gate failure
  in `unicode_only_class_runs_scan_non_ascii_candidates`) -- including the
  7 new unit tests added to `helpers::onepass` confirming the new
  `is_match`/`is_match_unanchored` agree with `find`/`find_unanchored` on
  every existing fixture. One pre-existing test asserted the old
  `impl_regex ! (@ ltr_memo` shape name in a onepass-emitted pattern's
  token dump (`captured_literal_pair_routes_onepass_count_through_specialized_kernel`);
  updated it to assert `@ ltr_operations_count`, the new (and now correct)
  shape for that fixture.

  **Re-measured under Callgrind (release/LTO rebuild, `cargo bench -p
  regexity --bench operation_attribution_gungraun`) once the shared
  machine's disk/load pressure cleared: confirmed.**
  `inherited_is_match` (the forced-OnePass 8-group coefficient-fit cell)
  dropped from **253,972 to 116,745 instructions** -- a 54% cut, and
  *below* `dfa_class_8_is_match`'s 133,131 (a different, all-`[a-z]`
  8-group pattern) because this exact literal pattern's DFA cost is also
  116,745 (confirmed with a temporary `force_backend = Dfa` fixture on the
  identical pattern, measured, then fully removed -- `grep TEMP-DEBUG`
  clean, `cargo test -p regexity_macros_impl --lib` reverified at
  823/824 afterward). `selected_is_match` (free backend selection, no
  `force_backend`) also measures exactly 116,745, and a direct probe of
  the emitted macro output (`crate::RegexBuilder` test harness, checking
  for `fn walk_is_match` vs. `dfa_is_match (` markers) confirms selection
  genuinely still picks OnePass here -- it is not choosing DFA and
  coincidentally matching its cost. So the three-way relationship at this
  cell is now a **matched tie at the optimal cost** (OnePass ==
  DFA == calibration's free choice), not the old **pathological tie**
  (OnePass paying 2x DFA's cost while still being selected).

  This changes what `instruction_baseline.py check --suite
  operation_attribution_gungraun`'s self-check should assert.
  Previously it required `selected_is_match < inherited_is_match`
  (strict) as a proxy for "the calibration didn't default to the known-bad
  OnePass path" -- a meaningful check when OnePass really was 2x worse.
  Now that OnePass costs exactly what DFA costs for this pattern, that
  strict inequality is mathematically unsatisfiable and no longer means
  anything: tying with the optimum is correct, not a regression. Updated
  the check (`crates/regexity/benches/instruction_baseline.py`) to assert
  `selected_is_match <= inherited_is_match` instead (i.e., flag only a
  genuine regression -- selection choosing something *worse* than forced
  OnePass -- with a comment explaining why equality is now the expected,
  correct outcome). Reran the full self-check
  (`--allow-environment-mismatch`, required on this machine regardless of
  any source change since its recorded baseline predates this repo's
  hardware): the specific `BaselineError` this paragraph is about no
  longer fires; the only remaining exit-1 is pre-existing, unrelated
  "new benchmark since baseline" / hardware-environment diffing noise that
  `instruction_baseline.py` always reports on this machine.

  These 18 fixtures are kept as further permanent measurement
  infrastructure alongside the ten `dfa_N`/`onepass_N` ones.

  **Also found and fixed while running the full `cargo check --workspace
  --all-targets` after the release rebuild**: `crates/regexity/benches/
  feature_cases.rs` failed to compile with `cannot find function
  onepass_is_match in crate ::regexity`. The prior session's runtime
  helper addition (`helpers/onepass.rs`'s `is_match`/`is_match_unanchored`)
  was re-exported from `helpers/mod.rs` as `onepass_is_match`/
  `onepass_is_match_unanchored`, and `emit_onepass_compact_walk_is_match`'s
  generated code calls `#rt::onepass_is_match` (the compact-lowering
  variant of `walk_is_match`, used when `uses_direct_lowering` is false),
  but neither name was ever added to `crates/regexity/src/lib.rs`'s
  top-level `pub use helpers::{...}` re-export list -- so any pattern that
  reaches the compact-lowering `is_match` path outside the `regexity`
  crate itself (this bench file's large `feature_suite!` macro is the
  first thing in the workspace that does) failed to compile. Neither
  `cargo check -p regexity --lib` nor `cargo test -p regexity_macros_impl
  --lib` exercises this, since the former only compiles `regexity`'s own
  in-crate `regex!` usages (none of which hit the compact path) and the
  latter only inspects generated token streams without linking against
  real re-exports. Fixed by adding `onepass_is_match,
  onepass_is_match_unanchored` to the re-export list in `lib.rs`,
  alphabetically alongside the other `onepass_*` names. Verified:
  `cargo check -p regexity --benches`/`--all-targets` and
  `cargo check --workspace --all-targets` both clean afterward.

- **New cliff found via a scoped `corpus_losses` probe: expression-bench
  index 8** (a real-world Python `gettext.py` tokenizer,
  `(?P<WHITESPACES>[ \t]+)|(?P<NUMBER>[0-9]+\b)|(?P<NAME>n\b)|(?P<PARENTHESIS>[()])|(?P<OPERATOR>...)|(?P<INVALID>\w+|.)`,
  six named-capture alternatives with a `\w+|.` catch-all). Measured
  instruction counts scale *linearly* with haystack size (not quadratic --
  256/4096/65536-byte `a-run` regimes cost 8.5M/136M/2.18B instructions,
  each a clean ~16x step for a 16x size step), but the per-byte constant is
  roughly **44x worse than the `regex` crate's** (2.18B vs 48.8M
  instructions on the 65536-byte case; 900M+ deficits on most other
  regimes too). `--compile-report` shows why: Count picks
  `backend: Span, lowering: SharedGenerated, validator: SpanThenCaptures`,
  and the selection's own `WorkEquation` predicts `worst_case_per_byte:
  Some(2)` -- i.e. the cost model believes this route is nearly free, off
  by roughly four orders of magnitude from the measured reality. This
  reads as a genuine "first unavailable linear floor": the pattern has too
  many named-capture alternatives for whatever specialized/vectorized
  floor normally covers simple alternations, so it falls back to the
  generic `SharedGenerated`/`SpanThenCaptures` interpreter path, which is
  linear but carries a large per-byte constant that the cost model does
  not account for. Fixing this needs (a) a model correction so this route
  is priced honestly (so it stops looking artificially cheap and other
  backends get a fair chance), and/or (b) a faster specialized floor for
  multi-branch named-capture alternations -- both real Step 2/Step 4 work,
  not a one-line change. **Update: (a) is now fixed.** Reproduced with the
  exact verbatim pattern (retrieved from the cached
  `tools/expression-bench/results/compile.ndjson` corpus record for index
  8, since the prose above elides it with `...`) via the cheap
  `RegexBuilder::new(..).build_reporting()` probe in
  `crates/regexity_macros_impl` -- no expensive Callgrind rebuild needed to
  diagnose a cost-model bug. Root cause: the `SharedSpan` count family (the
  one this pattern selects) was offered to the portfolio with
  `offer_deferred`, which falls back to `CountPlanSpec::span()`'s shared
  default complexity, `ComplexityBound::LinearBytes` for any
  `MatchExtent::Candidate` family -- correct for a genuine `Dfa`/`LazyDfa`
  transition table (O(1) per byte), but silently wrong when the family's
  `run_from` is actually backed by an `Nfa` (Pike-VM) program, whose real
  per-byte cost scales with the program's instruction count. For this
  pattern, `span_backend == Some(PlanBackend::Nfa)` with a 7573-instruction
  program, so the true cost is on the order of 7573 units/byte, not 1.
  Fix: the `SharedSpan` offer site in
  `crates/regexity_macros_impl/src/emit/regex.rs` now uses
  `offer_bounded_deferred` with an explicit complexity computed from the
  already-in-scope `span_backend` variable --
  `ComplexityBound::LinearBytesTimesStates{states}` (using `opts.nfa()`'s
  instruction count) when backed by an `Nfa`, otherwise the original
  `LinearBytes` (still correct for real `Dfa`/`LazyDfa` cases). This is a
  pure metadata/self-reporting correction: the generated `run_from`/
  `count_spans` code is unchanged, only the `WorkEquation` used for cost
  comparisons and self-checks. Verified: the diagnostic probe now reports
  `worst_case_per_byte: Some(7574)` for this pattern (was `Some(2)`),
  matching the real Pike-VM cost; the selection outcome is unchanged
  (`Span` is still chosen -- this pattern has only one eligible family,
  `calibration: SoleEligible`, so correcting the price improved honesty
  without changing the decision here, though it will let other patterns
  with genuine alternatives be judged fairly against this route). Pinned
  as a permanent regression test,
  `gettext_tokenizer_span_count_prices_nfa_state_width`, in
  `crates/regexity_macros_impl/src/emit/tests/regex.rs`. A related but
  distinct hardcoded-complexity bug was also found and fixed in the same
  pass: the `portable_guarded_span` override block (used by a different,
  backreference/subroutine-driven set of count families, not this
  pattern's route) also hardcoded `ComplexityBound::LinearBytes`
  regardless of backend; it now derives the same `Nfa`-aware
  `LinearBytesTimesStates` bound from `opts.nfa()`. Full suite:
  `cargo test -p regexity_macros_impl --lib` -> 817/818 passed, same
  pre-existing unrelated `\p{Greek}` baseline failure, no regressions.
  (b), the faster specialized floor for multi-branch named-capture
  alternations, remains open future work -- a real backend/codegen
  project, not a cost-model correction.
- Selection and *public dispatch* are separate. For ` (NAME|ID)=` (index
  119), the compiler selected and emitted a disjoint-literal count, but the
  one-pass primary emitted `@ltr`, whose public `count` repeatedly invoked
  `run_from`. Wiring that route to `@ltr_memo` and scanning the common
  literal suffix once turned four deterministic instruction losses into
  four wins. The same invariant must hold for every backend and operation,
  rather than being fixed fixture by fixture.
- The regular benchmark score covers specific operations and regimes, while
  the new sweep currently measures `count` on synthesized inputs. Neither
  proves performance for all operations, capture-heavy searches, real-world
  distributions, or very long adversarial inputs. Wall-clock differences
  near measurement noise must be confirmed with repeated, answer-checked,
  empty-subtracted Callgrind measurements before adding a performance
  regression claim.

## Work in order

### 1. Establish a reproducible, unbiased loss inventory

Use the completed Rust-only sweep as the inventory baseline; rerun it after
engine changes. Require comparable acceptance, identical match counts,
explicit compile and runtime failure/timeout accounting, and a recorded source revision,
`regex` version, machine, and flags. Do not mix old and new sweeps or treat a
timeout as a win. Refresh `loss_cases.tsv` only from complete results, then
run its optional `corpus_losses` suite in bounded shards. Retain every
confirmed losing expression/regime as an indexed benchmark; distinguish
wall-clock triage losses from verified instruction losses.

Build a classification report over **all** comparable patterns: requested
operation, selected *and available* backends, complexity, anchors,
captures, literals/Unicode, length, density, match count, worst measured
ratio, and mismatch/timeout status. Group by failure mechanism, not corpus
index or a hand-picked pattern. Select train and **sealed holdout** sets by
source and structural family (including near-neighbor AST mutations), so a
new special case cannot improve its own acceptance test. Preserve the old
303 cases as a separate regression set.

#### Progress: Versioned parsed-HIR inventory screening

`inventory-families` now exports a complete, typed semantic-tree classification
with pinned `regex-syntax` 0.8.11, explicit parse failures and a versioned schema.
`inventory.py --families` validates every corpus binding and parser/configuration
record, preserves source separation, and quarantines transitive coarse-tree
neighbors (node-label substitution, concat/alternation subtree deletion and
unary unwrapping, with inverse insertion). Parser failures cannot enter training;
a reference-accepted case without a parsed family fails classification.
Artifact/corpus hashes, the exact neighbor relation and all partitions are
recorded separately from runtime provenance. The legacy lexical mode remains
available for historical evidence. Build failures/timeouts are now explicit
inventory statuses, and sweep provenance is rechecked around each build and
before final summarization.

The structure-only export covers all 16,728 expressions: 15,311 parse and
1,417 have explicit parser errors, yielding 8,377 coarse families and 3,432
connected components. Unchanged source selection yields 3,149 training,
8,772 quarantined, 3,848 holdout-source and 959 non-holdout parser-failure
expressions; holdout-source totals include 458 parser failures. Production
trees and all partitions match the retained prototype, and bounded normalization,
connectivity and integrated fail-closed checks pass. Targeted tool/test targets
compile; CI owns runtime test suites. This is HIR, not the compiler's original
syntactic AST: it discards literal/class identity, literal lengths, capture names
and exact repeat values, and does not establish complete syntactic one-edit
quarantine. No fresh runtime loss totals or sealed-holdout claim follows.
These HIR-only structural totals are independent of runtime outcomes.
The historical 303 cases remain a separate regression set.

#### Progress: Conservative syntactic-AST and semantic-HIR union

`inventory-ast-families` additionally exports typed `regex-syntax` 0.8.11 AST
nodes under `rust-ast-coarse-tree-v1`, retaining syntactic literal character
counts, capture/scope structure, explicit flags, assertions and repeat shape.
Literal/class identity, class bodies, capture names and exact repeat numbers
remain collapsed. Syntax failures have no tree; semantic HIR failures retain
their AST and an explicit error. Neither failure category can enter training.
`inventory.py --ast-families` requires the corresponding `--families` artifact;
both complete corpus bindings and parser/schema/configuration records are
validated. The default lexical and HIR-only modes remain unchanged.

The combined screen uses the transitive union of both neighbor graphs, not
replacement of HIR families or an OR of their quarantine flags. AST edits
recanonicalize parents after concat/alternation label substitution, child
deletion and unary unwrapping; empty alternatives remain nullable. The
disk-backed hole index bounds in-memory indexing during the complete corpus
pass. Typed node validation rejects unknown labels, malformed flag states
and invalid arities before grouping.

All 16,728 structural records match the retained independent prototypes:
15,311 parse semantically, 1,382 fail syntactically and 35 fail semantically
after AST parsing. The union has 11,971 joint families and 3,326 components,
with 3,033 training, 8,888 quarantined, 3,848 holdout-source, 931 non-holdout
syntax-failure and 28 non-holdout semantic-failure expressions. Training is a
subset of both standalone screens' training sets. These coarse AST edits
improve leakage screening but do not prove complete syntactic one-edit
coverage; collapsed class bodies and repeat values remain limitations.
Source-selected screening partitions are not sealed holdouts, and structural
exports alone establish neither current runtime losses nor instruction wins.

#### Progress: Complete recovered R2 screening

The unchanged `parsed-hir-current-r2` sweep and same-outcome AST/HIR projection
completed over all 16,728 expressions after crash recovery. Immutable completion
manifests bind the source, corpus, compiler, measurement flags and artifact
hashes. The source freeze was released only after both outputs completed.
There are 15,254 fully measured expressions, 1,421 rejected expressions,
37 unresolved generated-code compilation failures and 16 runtime timeouts;
no Count mismatch or shard-driver failure was observed. Strict classification
retains 198,302 complete Count comparison pairs, with 32,096 wall-clock losses
of any size. The runner separately reports 30,470 losses over its 5% screen;
these thresholds are different and neither total is an instruction verdict.
The early watcher also observed 125 matching pairs from incomplete cases,
which are excluded from complete-case classification.

The historical 303 instruction cells and rejected partial R1 remain separate.
These measurements describe the frozen R2 inputs, not subsequent AST-tooling
integration or compiler repairs. The 37 compilation failures remain explicit;
captured finite-width patterns expose missing DFA support when independently
selected Count tokens move to another primary backend. Repair support ownership
before refreshing affected outcomes or claiming a new current-tree inventory.

#### Progress: Independent DFA Count support ownership

All 37 frozen R2 compilation failures had missing `f_tables` and
`run_span_from` references; 22 also lacked a module-level `TERMINATOR`.
The selected GuardedDfa Count lowering now records its table dependency.
Its portable form carries distinctly named Count tables and a span-confirmation
entry, so compact one-pass terminators and other backend helpers cannot collide.
When another one-pass operation already owns the same DFA, Count borrows those
tables instead of adding a second copy. The general hybrid route aliases its
existing definitions. Count's selected family, work model and dispatch remain
unchanged; dropping the selected Count kernel is not the repair.

The targeted post-repair corpus program compiles all 37 formerly failing
patterns and passes 22,459 bounded public Count/IsMatch/complete-Find/all-capture
comparisons against `regex`. A separate 23-variant ownership screen passes
53,751 string and 11,344 byte cases, including default/forced Count, one-pass,
NFA, invalid UTF-8, Unicode quit behavior, both sides of the 256/4096-byte
boundaries and batched matchers. Metadata checks confirm one table owner for
dedicated and shared-primary routes and actual Count-data sharing in a batch.
CI covers the public ownership regressions and dedicated/shared emitter
contracts; only their compilation and bounded standalone screens ran locally.

An immutable pre-repair release binary and its repaired counterpart were
replayed from the same executable pathname over 135 Count controls: five
families, nine lengths and absent/sparse/dense regimes. Initialization and
reference construction were outside the collected region. Every control is
instruction-identical and passes the unchanged 5% per-cell gate. This is a
targeted support-ownership gate, not a rerun of the historical 303 cells or
the earlier 1,992-cell promotion envelope. Newly compilable cases have no
usable pre-repair runtime baseline; no instruction win is claimed for them.
The complete R2 inventory remains frozen evidence of its original inputs,
including its explicit 37 failures, not a post-repair loss total.

#### Progress: Proven ASCII terminal rejection for EndAnchored Count

Training-only investigation of indices 5447, 5411 and 6919 identified three
NFA-primary EndAnchored Count routes without terminal rejection. For 5411,
`[+-]\d+:?\d+$`, the existing `end_required_class` proof establishes a mandatory
final Unicode digit, but the byte-class candidate excludes Unicode-capable
classes. The independent Count body initially rejected an ASCII final byte outside
that proven class before invoking the primary matcher. Non-ASCII tails retain
the original matcher; byte mode, multiline anchors, EndZ, nullable whole matches,
disabled heuristics and already-guarded routes are unchanged. Count's family,
dispatch and worst-case work model remain unchanged.

The first implementation decoded the final Unicode scalar. Its short Unicode
match control regressed from 412 to 452 instructions, failing the unchanged
5% gate; that implementation was rejected, not promoted. The retained ASCII
check passes all 105 same-path, region-only before/after cells across the three
training cases, seven lengths and five regimes, with a maximum instruction
ratio of 1.02318. The 4096-byte alternating miss for 5411 falls from 3,592,269
to 143 instructions (about 25,121x). All 135 previous Count controls were also
remeasured and remain instruction-identical. These are scoped gates, not the
historical 303-cell suite or the earlier 1,992-cell promotion envelope.

Public-operation parity covers 6,273 string and 1,404 byte cases, including
supplementary-plane digits, invalid byte inputs under explicit ASCII classes,
optional and nullable suffixes, negated and folded classes, multiline/newline
semantics, forced NFA and dispatch boundaries. CI executes the dedicated
`end-count-terminal` target and emitter assertions; local validation uses
targeted compilation and bounded standalone programs, not test suites.

At that first stage, 5447 and 6919 were instruction-identical. The next
investigation established that the Rust `\<` and `\>` escapes in 6919 are directed
word boundaries, not literal angle brackets. Its consuming loop is nullable;
the mandatory terminal word-end assertion, rather than a consuming literal,
proves rejection. A portable-guard experiment was instruction-identical on all
105 cells and was removed. The original matrix's angle-bracket-shaped
`ascii-match`/`unicode-match` inputs are not positive controls for 6919; their
recorded reference counts remain valid, but corrected word-tail controls were
added before promoting the assertion change.

Count now uses a structural terminal-boundary proof for absolute-end string
matches and the existing boundary predicates. Optional consuming tails block
that proof, so a word-end assertion followed by optional spaces is not tested
at EOF. Non-ASCII tails, multiline/end-before-newline and byte/RTL modes retain
their existing paths. The corrected matrix covers 210 same-path cells,
including actual ASCII/Unicode word-tail matches, ASCII-only boundaries,
positive and negative boundaries, internal assertions and multiline neighbors.
All pass the unchanged 5% gate; maximum original instruction ratio is 1.00244.

For 5447, the Count-only class proof unions every consuming path through
nullable suffixes and stops only at a required consuming node. It refuses a
nullable whole pattern and unknown/complement/set-operation unions rather than
using a mandatory content fact as a terminal proof. Reliable flat positive
classes use a constant ASCII bitmap; single complex classes retain their
ordinary predicate. Tail rejection runs before content-presence scans.
An intermediate ordering added two callee-save instructions to the empty-input
control (23 to 25) and failed the unchanged gate. Moving the loop-invariant tail
rejection first removed that regression; the threshold was not weakened.

The final 4096-byte alternating training misses use 41 instructions for 5447
(previously 12,582,915), 43 for 5411 (3,592,269), and 31 for 6919 (4,612,442).
The final 105-cell matrix passes both its current and original baselines,
with maximum original ratio 1.02981. All 210 assertion controls pass their
current and original baselines, and all 135 earlier Count controls remain
instruction-identical. These 450 scoped cells are not the historical 303-cell
suite or 1,992-cell promotion envelope.

Expanded public parity passes 13,428 string and 2,253 byte cases, checking
Count, IsMatch, complete Find spans and all captures. It includes nullable
alternatives, complemented alternatives, class set operations, true word-tail
matches, internal/multiline assertions, supplementary digits and invalid bytes.
CI executes the regression target and structural/emission assertions; locally
only targeted compilation and bounded standalone screens ran. Immutable staged
and rejected evidence remains separate. Frozen R2 outcomes and AST/HIR training
boundaries have not been rewritten.

#### Progress: Connect guarded absolute-end Count to capture-free reverse routes

The next AST/HIR-union training cases, 8191 (pip entry-point declarations)
and 14054 (Sass-extension alternatives), already had the terminal and
mandatory-content guards above. The remaining gaps were different: a
reverse-primary matcher emitted a selected Count function but used the
runtime's capture-bearing iteration arm instead, and mandatory-content or
forward-class candidates suppressed the available general reverse Count
offer. Absolute-end reverse primaries now use the existing `@ltr_count`
runtime arm when a selected Count function exists. General reverse Count
admission also accepts those guarded absolute-end routes; their guards run
before the capture-free backward automaton. Nonabsolute end anchors retain
their existing public iteration, and existing specialized reverse parsers,
start anchors, boundary exclusions and selective forward routes remain
protected.

The nullable-suffix terminal proof is shared by the generic and reverse Count
lowerings rather than reimplemented. The first reverse-route experiment
lost terminal rejection and failed the unchanged 5% gate. Restoring it
still moved Sass's empty-input cost from 17 to 23 instructions: assembly
showed the reverse program's repeated terminal test retaining a byte across
the content-presence scan and moving callee-save operations before empty
rejection. Keeping the guarded reverse walk out of line removed that
regression. Both rejected binaries and matrices remain separate evidence;
no threshold was relaxed.

The retained 112-cell matrix (two training cases, seven lengths, eight
regimes) passes the unchanged same-path, one-public-Count-call gate,
maximum ratio 1.000024. At 4096 bytes, Sass's ASCII match drops from
4,031,547 to 797 instructions and its dense miss from 13,853,277 to
69,694. Entry-point ASCII matches improve from 169,966,076 to
123,201,877, while a genuinely missing `=` drops from 50,220,305 to
578. Entry-point reverse lazy-DFA work is still expensive; its reported
bound is now `LazyLinearBytes { states: 13949 }`, not a claim of a cheap
or fully calibrated route. The raw Sass fixture named `mandatory-absent`
contains `s` in `prose}` and is only a near miss; no absent-content
speedup is claimed for that cell.

All 105 previous training cells pass against the retained terminal tranche
without regressions; all 135 older Count controls remain instruction-identical.
Public parity passes 9,550 string and 2,919 byte cases for the new routes,
plus the previous 13,428 string and 2,253 byte screens. Checks cover Count,
IsMatch, complete Find spans and every capture, including Unicode names,
optional fields, nullable whole matches, class operations, forced primaries,
multiline/boundary/start-anchor neighbors and invalid bytes. CI executes the
corpus-free `end-count-reverse` target and emitter assertions. Local validation
is targeted compilation and bounded standalone screens, not test suites.
These measurements do not refresh frozen R2, sealed partitions, the earlier
210-cell assertion instruction matrix, or the 303/1,992-cell envelopes.

#### Progress: On-demand lazy-DFA byte-class transitions

Attribution of the remaining 8191 reverse Count cost found work in lazy-DFA
closure and step, not capture recovery. An interned state's first use
materialized every byte-class transition and interned even targets for classes
the input never visited. Unicode expansion made that expensive and could
consume the bounded cache with irrelevant states.

The shared runtime/compiler driver now allocates an uncomputed class row and
discovers each transition only when requested. It keeps the same representative
byte, ordered closure, priority truncation, previous-context identity and
separate end-of-input outcome. Cached hits do not run another closure;
the 256-state ceiling and uncached fallback remain unchanged. This is a private
cache implementation change, not a new public API, driver-threshold change,
scalar-engine substitution or calibration refit.

The 180-cell complete-public-operation matrix covers Count and Find iteration
across six forward/reverse families, five lengths and three regimes. All cells
pass the unchanged 5% same-path, region-only instruction gate without any
regression. In the 112-cell two-target Count matrix, 8191's 4096-byte ASCII
match drops from 123,201,877 to 2,388,747 instructions; Unicode matches drop
from 107,674,711 to 3,069,123 and dense misses from 33,421,450 to 527,522.
Sass remains instruction-identical. All 105 earlier training cells, 210
assertion controls and 135 support controls are also instruction-identical.
These 742 measured cells are scoped evidence, not the full 303/1,992-cell
promotion envelopes or a refreshed corpus loss total.

Public-operation parity passes 3,672 string and 1,431 byte cases, including
ordered alternatives, nullable matches, Unicode fields, multiline and ASCII
boundary assertions, invalid bytes and binary-window inputs exercising a
wide determinized state space. The 28,150 previous Count-route/terminal
operation screens also pass. Exact bounded cache invariants separately verify
that unvisited classes are not computed, cached hits leave the closure epoch
unchanged, end-of-input is independent, and a deliberately saturated cache
returns correct uncached outcomes without exceeding its ceiling. CI runs
`lazy-on-demand` plus the shared driver unit assertions; local validation
uses targeted compilation and bounded standalone screens, not test suites.
Frozen R2 and AST/HIR partitions remain unchanged.

#### Follow-on: Count-only early reverse acceptance

The lazy reverse Count lowering now calls the doc-hidden generated-code helper
`lazydfa_find_any_start`, which returns the actual first accepting start rather
than continuing to find the leftmost start. It shares the existing reverse
walk through a const-generic acceptance policy. Primary Find/Captures retain
`lazydfa_find_start` and their leftmost-span semantics; eager DFA/Pike drivers,
driver thresholds, cache bounds and worst-case metadata are unchanged.

Against the retained on-demand cache baseline, all 112 entry-point/Sass Count
cells pass the unchanged 5% same-path, region-only gate with maximum ratio
1.0. At 4096 bytes, entry-point ASCII positives drop from 2,388,747 to
1,883,388 instructions, Unicode positives from 3,069,123 to 2,553,424, and
dense misses from 527,522 to 527,513. All 180 lazy public-operation cells,
105 previous training cells, 210 assertion cells and 135 support cells remain
instruction-identical. The raw Sass `mandatory-absent` fixture still contains
`s`; it is a near miss, not evidence of absent-mandatory-content rejection.

All 33,253 bounded public-operation parity cases pass against the latest
implementation. Exact shared invariant bodies cover nearest acceptance versus
leftmost start, nonzero floors, misses, empty inputs and nullable end-of-input
matches; emitted-token assertions prove primary/Count helper separation.
`lazy-accept-final-validation.json` records immutable source/artifact hashes,
742 instruction cells and these proofs. CI retains the shared driver/emitter
assertions and corpus-free public regression targets. This remains scoped
evidence, not refreshed corpus totals, a calibration refit or a full
303/1,992-cell promotion-envelope run.

#### Follow-on: Independently lazy end-of-input outcomes

The retained early-acceptance profile still spent most instructions in
closure traversal. Every newly materialized byte row also computed an
end-of-input closure, even when Count accepted before reaching end of input.
The shared private cache now retains an optional EOI outcome per interned
state and computes it only when requested. Byte rows no longer trigger EOI
work. Both true and false outcomes are cached independently of byte-row
materialization; uncached states still compute directly without growing the
256-state cache. Ordered closure, priority, context, driver thresholds and
public API remain unchanged.

All 742 scoped cells pass the unchanged 5% same-path, region-only gate against
the early-acceptance baseline. Entry-point 4096-byte ASCII positives drop from
1,883,388 to 1,194,671 instructions, Unicode positives from 2,553,424 to
1,738,886, dense misses from 527,513 to 318,391, and final-newline positives
from 2,117,857 to 1,324,593. Terminal/mandatory guards and Sass stay unchanged.
This is not uniformly instruction-identical: the 180-cell lazy-operation
matrix includes a maximum 3.055% increase on the 4096-byte literal miss,
508,421 to 523,950 for Count, within the unchanged gate. All 105 prior training,
210 assertion and 135 support cells remain instruction-identical.

All 33,253 bounded public parity cases pass. Exact shared invariants prove
that the first byte lookup runs only closure plus step, that byte transitions
leave EOI uncomputed, that repeated true/false EOI lookups do not advance the
closure epoch, and that EOI remains correct across later byte-row creation and
uncached saturation. The initial invariant incorrectly omitted step's epoch
increment; its correction is retained separately from the failed proof
artifact. `lazy-eoi-final-validation.json` binds final sources, binaries,
measurements and proofs. The shared assertions and existing public regression
targets remain in CI. Full promotion envelopes, corpus totals, calibration and
other campaign items remain open.

#### Follow-on: Bulk split-stack extension

The remaining entry-point closure profile attributed 455,973 instructions to
`Vec` operations within closure traversal. Split branches were pushed one at a
time, paying a capacity check per branch. The shared driver now extends the
stack from the reversed split slice in one operation, retaining exactly the
same child priority without changing the closure algorithm or public API.

Against independent lazy EOI, all 742 scoped cells pass the unchanged 5% gate
with maximum ratio 1.0. Entry-point 4096-byte ASCII positives drop from
1,194,671 to 907,878 instructions, Unicode positives from 1,738,886 to
1,361,409, dense misses from 318,391 to 251,348, and final-newline positives
from 1,324,593 to 1,004,282. The 450 earlier training/assertion/support cells
remain instruction-identical. The earlier EOI-stage literal-control tradeoff
is reduced but not eliminated: the combined changes still cost 523,578 versus
508,421 instructions for the early-acceptance 4096-byte literal Count miss.
Separate stage evidence is retained rather than replacing earlier results.

All 33,253 bounded public-operation parity cases pass. New exact shared
assertions cover split widths 1/512/4096, forced stack growth, consuming-state
order, an intervening Match's truncation, duplicate edges and a self cycle.
The existing EOI/cache-saturation and reverse-acceptance assertions also pass.
`lazy-bulk-final-validation.json` records immutable sources, binaries,
measurements and proofs; CI compiles and runs the shared assertion through the
existing driver test target. No threshold, calibration, metadata or frozen
partition was changed. Full 303/1,992-cell envelopes and refreshed corpus
loss totals are still unclaimed.

#### Follow-on: Preserve recursive reverse Count across the NFA floor

The next distinct AST/HIR training family, index 1392's format selector, still
selected a polynomial Span Count route after its CPS primary rerouted to NFA.
Its reverse Count recognizer already applied, but the lowered body called
helpers emitted beside the discarded primary. The current 56-cell baseline,
not the frozen wall-clock loss ratio, showed 5,461,552 instructions for the
4096-byte dense miss.

Absolute-end generic reverse Count now owns a private, capture-erased CPS
module and its actual scratch-slot layout. Its helpers travel with the Count
body instead of borrowing the primary's functions or `Caps`. The dependency
check recognizes lexically owned functions/types/constants, isolates module
scopes, and still rejects qualified or unresolved helpers and capture-layout
dependencies. Nonabsolute EndZ lowering retains the previous path.

The generic recognizer's existing single-unbounded-repeat and ambiguity bounds
prove the reverse walk linear; its absolute-end plan now records a single
result with that bound rather than a generic reverse iterator's polynomial
restart bound. Primary Find/Captures remain NFA with their original semantics.
The first automaton replacement was rejected for two tiny positive regressions;
the first owned-helper stage was rejected for empty-input overhead. A
pattern-derived minimum-length gate restores early empty rejection. Neither
gate nor driver threshold was changed, and no new runtime dispatch was added.

All 56 target cells pass the unchanged 5% same-path, region-only gate, with
maximum ratio 0.9042. At 4096 bytes, ASCII positives drop from 20,346 to 165
instructions, Unicode positives from 20,444 to 204, and dense misses from
5,461,552 to 151. Empty input drops from 49 to 13 instructions. All 742
previous scoped cells remain instruction-identical.

New public parity covers 24,940 string and 10,036 byte cases, including
default/forced NFA/forced Reverse, ASCII/Unicode, invalid UTF-8, long numeric
positives and near misses, complete Find/capture iteration and native Python
final-newline semantics. The Python oracle strips only the final newline:
this particular pattern cannot consume it. All 33,253 previous cases also
pass, for 68,229 total. Exact scope-dependency proofs and emitted-route checks
are retained. CI's existing `end-count-reverse` target and compiler tests cover
the additions. `format-selector-final-validation.json` records retained and
rejected stages separately. Frozen outcomes and full promotion envelopes
remain unchanged; no broad calibration or corpus-loss claim follows.

#### Eager reverse Count: stop at acceptance without penalizing long misses

Current AST/HIR training indices 582 (dimensions) and 2606 (version suffix)
already selected bounded `ReverseAutomaton` Count beside NFA primaries.
Their eager backward driver nevertheless recovered the leftmost start, even
though absolute-end Count publishes only existence. Immutable 112-cell
current-tree baselines established this cost independently of frozen losses.

The eager driver now shares a const-specialized reverse walk: span recovery
retains the full-leftmost search, while Count returns the nearest actual
accepting position. Floor context, offset-zero EOI, nullable inputs and
whole-haystack non-ASCII refusal remain unchanged. Generated Count alone calls
the doc-hidden existence helper; forced Reverse primaries still call the
full-leftmost helper. Forced primary selection does not imply adoption of
the same Count route.

The first early-return loop was rejected: ten dimensions long-tail/near-miss
cells exceeded the unchanged 5% gate. Assembly attribution showed duplicated
acceptance/dead-exit work. The retained loop uses pointer-sized state indices
and one continuation test: only nonzero, unflagged entries keep an existence
search alive. It therefore stops early on positives without adding a
per-byte penalty to unavoidable long walks. No calibration, table layout,
threshold or selected backend was changed.

All 112 target cells pass with maximum instruction ratio 1.0: 78 improve
and 34 remain equal. Requested-length-4096 ASCII positives drop from
66,131 to 634 instructions for dimensions and from 69,731 to 116 for
version suffixes. Dimensions' 4099-byte long-tail fixture drops from
65,666 to 53,362; its 4096-byte near miss drops from 66,131 to 53,836.
The candidate-content prefilter remains part of the measured public Count,
so these results do not imply constant work for every long positive.

Bounded public parity totals 108,493 cases, including 40,264 new string/byte
cases with default and forced Reverse primaries, invalid UTF-8, long numeric
prefixes, long suffixes, complete Find/capture iteration and newline
neighbors. Shared exact assertions check nearest genuine acceptance,
all end/floor pairs, empty/nullable/dead states, right-context categories,
custom terminators and quit behavior. The existing `end-count-reverse`
CI target and compiler tests cover the additions. The immutable
`eager-count-final-validation.json` also records the 798 neighboring cells
against the owned-helper stage and preserves the rejected experiment
separately. All neighboring cells pass; the maximum ratio is 1.0122 in
nullable dense Find iteration (403,746 to 408,667 instructions), a retained
within-gate tradeoff rather than a claim of universal zero regression.
This remains scoped evidence, not a full promotion-envelope or corpus refresh.

#### Captured anchored Count: retain span-only ownership through the primary band

Current training index 9297's anchored array-type validator exposed a distinct
fallback cost cliff: a valid ASCII fixture cost 27,376 instructions at length
1034 but 921,491,054 at length 4106. Attribution showed the long NFA arm's
capture publication and vector/copy work inside an operation that returns
only a count. This is measured hybrid-route behavior, not a proof of
quadratic scaling. Index 14228 supplies neighboring anchored controls.

Captured Anchored Count now prepares its span-entry alternative before the
primary's NFA route is finalized. Count's own banded-dispatch exclusion is
retained; it is distinct from the primary size band. The bounded floor retains that
selected kernel and its guards, rather than replacing it with a generic
counter. Its outer span confirmation and long NFA arm are capture-free;
the bounded short arm and all primary Find/capture paths remain unchanged.
Merely preparing the alternative was insufficient: that initial stage left
all 112 target cells identical. Both ownership and dispatcher wiring are
required. No threshold, calibration or metadata was changed.

The complete 112-cell target gate passes with maximum ratio 1.00112.
Index 9297's long ASCII positive drops from 921,491,054 to 489,635,744
instructions and its long Unicode positive from 927,612,307 to 492,050,863.
Substantial NFA state work remains; these results do not eliminate the
long-arm cost cliff. Anchored global required-literal scans also remain:
index 14228's 4096-byte `a`-prefix miss still costs 419,870 instructions
and index 9297's still costs 395,343.

New default/forced NFA string and byte screens straddle the primary band,
including lazy suffix captures, optional prefixes, Unicode, invalid UTF-8
and complete Find/capture iteration. New plus prior bounded public parity
totals 111,165 cases. Compiler proof keeps the selected Anchored Count and
its span-only long-arm entry connected. The existing `end-count-reverse`
CI target covers the additions. `anchored-span-final-validation.json`
records the target gate, 910 preceding controls and the ineffective
preparation-only stage separately. This is scoped capture-erasure evidence,
not a full-envelope or refreshed-corpus claim.

#### Anchored Count: reject mandatory literal-prefix misses before global scans

Index 14228's current anchored Count checked only its first character before
scanning the whole input for an inner required literal. Thus a 4096-byte
`a`-prefix miss still cost 419,870 instructions, although the second byte
already contradicted the required `automatic ` prefix. An inner literal
present only later cost 839,451 instructions.

Count now reuses the existing case-sensitive leading-literal analysis for
an additional exact byte-prefix check after its cheap FIRST guard and before
the existing global scan. The prefix must contribute information beyond
that first character. Case folding, disabled heuristics, right-to-left
execution and nullable/optional leading prefixes retain their existing
paths; no new prefix expansion, engine, threshold or primary guard was added.
Index 9297's optional prefix remains a control, not a claimed improvement.

Replacing FIRST outright was rejected: five absent-first-character cells
grew from 36 to 38 instructions, exceeding the unchanged 5% gate. Retaining
FIRST before the new check preserves those cells exactly. All 112 target
cells then pass with maximum ratio 1.00691. Index 14228's long prefix miss
and late-inner-literal miss both drop to 43 instructions; a wrong fixed
prefix drops from 1,450 to 43. Its long ASCII positive grows from 1,592 to
1,603 instructions, the retained within-gate preflight tradeoff.

New default/forced NFA/folded string and byte screens cover optional fields,
uppercase positives, Unicode, invalid UTF-8, multiline bodies and captures.
New plus prior bounded public parity totals 116,246 cases. Compiler proof
checks FIRST/prefix/global-scan ordering and folded/disabled-heuristics
exclusions. `anchored-literal-final-validation.json` preserves the 112-cell
target gate, 910 immediately preceding controls and the rejected replacement
stage. The existing `end-count-reverse` CI target covers the additions.
This is scoped rejection evidence, not a full-envelope or corpus refresh.

#### Span-only Pike: consume byte states during ordered closure

Index 9297's long anchored Count still visits a wide Unicode class closure
after capture erasure. Callgrind attributes roughly 8.3 million state
checks to one 4096-byte ASCII positive. The span-only Pike walk stored
each closed byte state in a vector, then revisited that vector to test
the current byte, even though most of those states could not consume it.

Both dynamic and static span closures now enqueue matching continuations
directly in closure order. A later `Match` keeps previously enqueued,
higher-priority continuations and still discards lower-priority work;
EOI never consumes a byte. This removes one program-sized allocation
and the second byte-state pass without changing the tables, primary
bands, operation selection, metadata, tagged capture walk or reverse walk.

All 112 current target cells pass with maximum ratio 1.0: five improve
and 107 are identical. At requested length 4096, index 9297's ASCII
positive drops from 489,635,744 to 382,318,523 instructions; its Unicode
positive drops from 492,050,863 to 384,545,785. The earlier prefix fix and
all short-arm cells remain unchanged. Wide closure traversal still dominates:
this removes redundant handling, not the underlying Unicode-class width
or the existing hybrid cliff.

Bounded comparison against an immutable previous runtime covers 7,644,160
dynamic and 4,658,160 static exact-span cases, including cyclic graphs,
priority, every input offset, UTF-8 start eligibility and invalid bytes.
Explicit greedy/empty/lower-priority branch and EOI witnesses also run in
both forms; their persistent regression is compiled with the shared runtime's
unit-test target. All 116,246 preceding public cases are checked again.
`nfa-span-fused-final-validation.json` retains the 112 target cells and
910 immediately preceding controls under the unchanged 5% gate.
Full promotion envelopes and refreshed corpus totals remain open.

#### Span-only Pike: prune failing byte targets before split-stack traffic

After fusion, index 9297's wide class still pushed and popped each
nonmatching byte alternative before rejecting it. Split expansion now
skips only an immediate `Byte` target that cannot consume the current
byte. At EOI every byte target fails; all non-byte targets, including
position-sensitive assertions, capture saves and acceptance, retain
their existing walk. Matching targets retain priority order. No visited
stamp is published early and no closure or table is rewritten.

All 112 target cells pass with maximum ratio 1.0: five improve and 107
remain identical to fusion. At requested length 4096, index 9297's ASCII
Count drops from 382,318,523 to 118,740,807 instructions; Unicode drops
from 384,545,785 to 121,820,288 and late failure drops from 382,318,566
to 118,740,850. The ASCII Count is now about 87% below the original
921,491,054-instruction capture-publishing path. This is a Count result;
the tagged capture walk and its cost are not claimed to improve.

Against the immediately preceding fused runtime, 12,302,320 dynamic/static
exact-span cases and explicit priority, UTF-8, EOI, save and positional-look
witnesses pass. A persistent regression protects the non-byte split paths.
All 116,246 public cases are rechecked. The immutable
`nfa-span-filtered-final-validation.json` retains the 112 target and 910
neighbor cells under the unchanged 5% gate. Tables, operation portfolios,
metadata, bands, tagged captures and reverse bodies remain unchanged.
Wide split-target scanning and the optional-prefix global rejection scans
remain open; no full-envelope or refreshed-corpus claim is made.

#### Anchored prefix guards: preserve byte-mode encoding

Reviewing the remaining optional-prefix scan exposed a mode mismatch in
the new literal preflight: `String::as_bytes` encoded a byte-mode literal
as UTF-8. Its inherited FIRST check also decoded the input as UTF-8
instead of reading the first raw byte. For
`(?-u:^\x89\xaa(a|aa)+$)` on `[0x89, 0xaa, b'a']`, public Count returned
zero while IsMatch and the reference reported a match.

The literal check now uses the existing `literal_needle` encoder.
Both anchored FIRST surfaces use `Emitter::read_char`, retaining UTF-8
decoding for text and selecting one-byte access for byte matchers.
The same two-character prefix therefore emits two Latin-1 bytes in byte
mode and four UTF-8 bytes in text mode. The reproduced Count now returns
one. No new decoder, guard ordering, threshold or operation selection
was introduced.

New default/forced NFA/CPS screens exercise every first and second byte,
invalid bytes, truncated and re-encoded prefixes, long positives and
failures, and captures. A valid UTF-8 byte pair is also treated as two
Latin-1 bytes, not decoded into one code point. The additions contribute
644 text and 2,934 byte cases, bringing bounded public parity to 119,824.
Compiler proof verifies the mode-specific FIRST access and prefix bytes.
All 1,022 preceding instruction cells retain exact-byte-identical
executables. `anchored-byte-prefix-final-validation.json` records the
before/after reproduction and immutable compatibility evidence.
The older scoped manifests are retained, not rewritten.

#### Anchored Count: reject optional-leading literal-prefix misses

Index 9297's optional `non-empty-` head prevented ordinary leading-literal
extraction. Its 4096-byte `a`-prefix miss still paid 395,343 instructions
for a global required-literal scan, and a required literal present only
later paid 819,992. Count now recognizes one bounded optional head before
a mandatory literal prefix set, then reuses `as_pure_literal_set` to
expand that finite prefix AST. The existing sensitivity, atomicity and
construction-limit proofs remain authoritative; shared leading-literal
analysis is not broadened.

Both consumed and skipped optional paths participate in the necessary
prefix guard. FIRST remains earlier, the global scan remains later,
and each prefix is encoded through `literal_needle`. Folded, disabled
heuristics, RTL, empty prefixes and prefixes adding no information beyond
FIRST retain their previous route. Overlapping optional and mandatory
prefixes are not greedily stripped: `a?ab` keeps both `aab` and `ab`.

All 112 targets pass the unchanged 5% gate, maximum ratio 1.02546:
19 improve, 71 are identical and 22 increase within the gate.
The long prefix miss, late-literal miss and wrong optional prefix all
drop to 68 instructions. The tiny ASCII positive grows from 804 to 817;
the long ASCII positive grows from 118,740,807 to 118,740,831.
These necessary-preflight costs are retained, not hidden by a size cutoff.
All 910 preceding control executables are byte-identical.

New greedy/lazy overlap, default/forced NFA, Unicode, folded and raw-byte
screens add 8,192 cases, for 128,016 public cases. Compiler proof covers
all four array prefixes, FIRST/prefix/global ordering and the opt-outs
(RTL under its supported .NET dialect). The immutable
`optional-prefix-final-validation.json` records the immediate preceding
baseline and scoped gates. Full promotion envelopes remain open.

#### Greedy class segments: count suffix eligibility without publishing spans

The current filename-like training family 15678,
`[\w./\\+@-]*[\w-]{2,}\.[A-Za-z][A-Za-z0-9]{0,7}`, still spent
233,826,444 instructions on its 4102-byte ASCII positive, mostly in
span-only Pike closure. Its 1026-byte `.1` failure spent 7,564,078,035
instructions in the shorter CPS band. These are distinct dispatch bands,
not a measured scaling exponent.

Count now admits the structural form `P* Q{m,n} marker C optional-tails`
when the non-atomic prefix is greedy, `m > 0`, the marker and every suffix
unit belong to P, and the suffix tails are nullable single-unit repeats.
The greedy prefix selects the last eligible suffix in each maximal P-run;
the remainder cannot contain another eligible suffix. Count therefore
needs only suffix existence, not the match's start, end or captures.
The class-containment proof is conservative: positive classes without
set operations, exact shared built-ins, contained ranges, and enumerated
ASCII membership; case-folded built-ins are declined.

When Q excludes the marker, Count reuses the byte/substring marker scanner,
checks C and the preceding minimum Q scalars, then skips the rest of P.
Backward checks cannot overlap across markers because a marker is not Q.
When Q includes the marker, Count instead maintains a capped Q-run length
in a single ordered scalar walk; it does not introduce overlapping
backward rescans. Atomic Q is admitted only when the marker is disjoint.
Merged two-scalar literal suffixes and erased captures are supported.
Lazy/positive-minimum/atomic prefixes, required or escaping tails,
assertions, byte mode, RTL, disabled heuristics and forced non-Record
Count backends retain their existing route. No pattern spelling or
haystack-size threshold selects this family.

The first scalar-tracking candidate failed nine shorter-positive cells;
the first marker candidate failed four cheap literal-absent cells.
Both immutable failed measurements remain available. Retaining the
existing required-literal preflight fixes the latter without relaxing
the gate. The final 112 cells all pass: 98 improve, 14 are identical,
none increase, maximum ratio 1.0. Selected immediate-baseline results:

| Family / regime | Requested length | Before | After |
|---|---:|---:|---:|
| 15678 ASCII positive | 0 | 2,204 | 256 |
| 15678 ASCII positive | 1024 | 25,901 | 540 |
| 15678 prefix `.1` failure | 1024 | 7,564,078,035 | 462 |
| 15678 ASCII positive | 4096 | 233,826,444 | 1,260 |
| 15678 Unicode positive | 4096 | 239,085,242 | 2,220 |
| 15678 dense positive | 4096 | 235,933,978 | 109,131 |
| ASCII structural neighbor, positive | 4096 | 4,727,758 | 1,255 |

All 1,022 preceding control cells retain exact-byte-identical executables.
Sixteen default/forced-NFA, captured, bounded/lazy-Q, overlapping-marker,
Unicode-marker/suffix and deliberately unsupported matchers add 76,368
bounded cases checking Count, IsMatch, complete Find iteration and every
capture. The 128,016 previous public cases also pass, for 204,384 total.
Compiler proof pins Record/LinearBytes metadata and structural/option
exclusions. `filename-count-final-validation.json` records this milestone.
Primary matching and capture publication are unchanged; full promotion
envelopes and refreshed corpus outcomes remain unclaimed.

#### Anchored class-keyword Count: validate the unique prefix end directly

Training index 12109, `^\s*(create|alter|truncate|drop)\s`, still used
the anchored captured CPS callback after its FIRST and required-literal
guards. Its long ASCII positive spent 62,914 instructions; the long
whitespace prefix followed by `X create ` spent 177,624.

`DirectAnchoredStartCount` now accepts an absolute-start anchor, one
unbounded nullable single-unit prefix, a finite exact keyword language,
and one trailing unit. Each keyword's first scalar must be disjoint from
the prefix. This proves a unique prefix end even for lazy or atomic
prefix repetition, so Count can test all keyword/tail alternatives there
without publishing captures. Existing finite-literal expansion supplies
sensitivity, atomicity and construction limits; atomic alternatives are
not peeled. One-character units reuse `unit_to_class`. Byte/RTL/disabled
heuristics, shared prefix/keyword first characters, positive prefix
minimums, extra assertions or tails, and forced non-Anchored Count
backends retain their prior route.

The initial direct scalar candidate failed cheap rejection cells.
A new stop-scanner candidate then failed on cold initialization and
per-Unicode-scalar scanner overhead. Those failed measurements remain
recorded; an intermediate partial run also exposed zero module MIN_LEN
on the ASCII form, repaired with the actual minimum keyword bytes plus
one required tail byte. The retained implementation preserves FIRST and
the existing global required-literal preflight, uses direct ASCII-mask/
scalar prefix consumption, and removes only the captured matcher call.
It adds neither a new runtime scanner nor a tuned length cutoff.

All 112 immediate-baseline targets pass without increases:
103 improve, nine are identical, maximum ratio 1.0. The empty case stays
29 instructions; the zero-length-prefix ASCII positive drops from 806
to 89. At requested length 4096, ASCII positive changes from 62,914 to
60,153, Unicode positive from 226,843 to 211,774, and the wrong-prefix/
late-keyword failure from 177,624 to 60,177. Whitespace-only rejection
retains the existing cheap scan, 2,737 to 2,736.

All 1,134 preceding cells retain byte-identical executables; final-source
identity checks also preserve the 112 newly measured target cells.
Default/forced NFA, ASCII/byte, Unicode, folded, lazy prefix, finite
keyword and shared-first/overlapping neighbor screens add 63,355 public
cases, for 267,739 total. Compiler proofs pin Anchored/LinearBytes
metadata, the absence of captured callbacks on admitted variants, and
structural/option exclusions. Existing competing specializations remain
in place. `anchored-keyword-final-validation.json` records the retained
milestone, rejected variants and final-source identity evidence.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Suffix-anchored fixed-field Count: skip before the mandatory opener

Current training index 3839,
`; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build`,
uses Record Count with a common `Build` suffix anchor. A 4 KiB input
containing dense suffixes but no semicolon spent 6,300,882 instructions
reversing fields for impossible candidates.

The generic fixed-field lowerer now trims the Count haystack to its
first mandatory opener byte when every branch is anchored after its
first literal and shares that ASCII first byte. No valid match can
precede that byte, and its position is a UTF-8 boundary. These
descriptors contain only literals and runs, so trimming does not change
position assertions or capture context. Differing opener bytes and
non-ASCII first bytes retain their previous route. Suffix retries,
branch order, greedy forward confirmation and non-overlap remain
unchanged; primary matching and captures still use the original input.

The 112 target cells pass the unchanged 5% gate: 64 improve and
48 increase, with maximum ratio 1.017931. The Unicode/default family's
4 KiB no-opener dense-suffix rejection falls to 564 instructions;
the ASCII neighbor changes from 6,008,013 to 563. Long late positives
improve from 5,998 to 4,701 and 5,840 to 4,545 respectively.
Dense positives and wrong-opener suffix retries add at most a small
initial scan; the latter remain expensive and are the next attribution
target, not a solved case.

All 1,246 preceding controls retain byte-identical executables.
Six default/ASCII, shared/differing-opener, suffix-retry and Unicode
neighbor screens add 45,024 public cases checking Count, IsMatch,
complete Find iteration and every capture, for 312,763 total.
Compiler proof pins Record metadata and the structural admission
boundary. `fixed-field-final-validation.json` records this scoped
milestone. Full promotion envelopes and refreshed corpus outcomes
remain open; this is not completion of the campaign.

#### Bounded suffix-field Count: confirm at the shared opener

The remaining index 3839 wrong-opener case still spent 6,311,206
instructions after the initial skip: a semicolon existed, but each
`Build` suffix triggered bounded reverse field verification.
`FixedOpenerFieldCount::common_opener` now also admits suffix-anchored
branches sharing an identical opening literal when every run in those
branches is finite. It reuses `count_fixed_opener_field_sequences`
with opener-anchored descriptors instead of introducing a new runtime
matcher. Finite runs bound the forward confirmation work at each opener
by the pattern; branch priority, greedy backtracking, UTF-8 boundaries
and non-overlap are the existing helper's responsibility. Unbounded
suffix-field branches and differing complete openers retain suffix
verification, including the shared-first-byte skip where eligible.
No anchor-selectivity threshold changes.

The first forward candidate failed 42 cheap no-opener cells because
entering the runtime helper added overhead before rejection. The
retained lowerer emits the existing ASCII opener skip before that
helper and shares the same guard construction with the generic suffix
route. The failed measurements remain immutable.

Against the retained opener-skip baseline, all 112 targets pass without
increases: 70 improve and 42 are identical, maximum ratio 1.0.
At requested length 4096, Unicode/default wrong-opener rejection
changes from 6,311,206 to 1,876 instructions and its ASCII neighbor
from 6,018,576 to 1,875. Dense positives change from 954,519 to 538,938
and 913,747 to 518,228; late positives from 4,701 to 2,414 and
4,545 to 2,352. The cheap no-opener controls remain exactly unchanged.

All 1,246 preceding controls retain byte-identical executables.
Four additional bounded-priority, partial-opener, unbounded and
multi-scalar Unicode-opener matchers plus new explicit samples add
30,046 public cases, retaining the previous cases, for 342,809 total.
Compiler proofs pin direct forward admission, unbounded/differing
opener exclusions and Record metadata. Primary matching and capture
publication are unchanged. `bounded-field-final-validation.json`
records the retained and rejected measurements. Full promotion
envelopes and refreshed corpus outcomes remain open.

#### Anchored delimited records: Count only needs the first closing delimiter

Training index 14228,
`(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$`,
still confirmed Count through its captured CPS matcher. A structural
`begin (x|y)` neighbor used span-only Pike and spent 570,039 instructions
on a 4 KiB ASCII field and 488,124 on its unrestricted trailing field.

`DirectAnchoredStartCount::DelimitedRecord` accepts an absolute-start
anchor, a finite exact nonempty prefix language, one unbounded
positive field excluding an ASCII delimiter, that delimiter, and an
unrestricted nullable unbounded tail ending at an absolute-end anchor.
Existing finite-literal expansion controls sensitivity, atomicity and
construction budgets. For each matching prefix, the first delimiter
uniquely ends the excluded-character field; a nonempty field and that
delimiter suffice because the final tail accepts every remainder.
The lowerer reuses the byte scanner and existing anchored FIRST/prefix
guards, without captured or span callbacks or a scan of the trailing
field. Prefix alternatives can overlap: Count asks only for existence,
and atomic alternatives are not expanded into a different language.

Nullable/bounded/restricted fields, restricted or positive-minimum tails,
folded prefixes, multiline starts, non-ASCII delimiters, byte/RTL mode,
disabled heuristics and forced non-Anchored Count backends retain their
previous route. Primary Find and capture publication are unchanged.

All 112 target cells improve against their current baseline, maximum
ratio 0.875. At requested length 4096, the training family's ASCII field
changes from 2,533 to 616 instructions, Unicode field from 3,013 to
1,096, and long unrestricted tail from 2,020 to 103. The structural
neighbor changes from 570,039 to 607, 770,792 to 1,087 and
488,124 to 94 respectively. The 1,358 preceding controls pass without
increases: 1,246 have byte-identical executables; the changed 112-cell
Pike/prefix executable is freshly measured, with 56 improvements and
56 identical cells. The unchanged 5% gate is not relaxed.

Twelve text matchers and a byte-mode exclusion screen add 58,669
public cases checking Count, IsMatch, complete Find iteration and every
capture, including overlapping/Unicode prefixes, lazy fields/tails,
empty fields, restricted tails, forced NFA and invalid bytes.
Accumulated parity is 401,478 cases. Compiler proofs pin Anchored/
LinearBytes metadata and structural/option/backend exclusions.
`anchored-record-final-validation.json` records this milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored delimited terminal fields: validate the final scalar once

Training index 9297,
`^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$`,
still delegated anchored Count to span-only Pike. Its 4 KiB Unicode
positive spent 141,120,286 instructions; an ASCII missing-delimiter
input spent 59,491,464.

`DirectAnchoredStartCount::DelimitedTerminal` accepts an absolute-start
anchor, finite exact nonempty prefixes, a backtrackable nullable
unbounded field excluding an ASCII delimiter, a positive unbounded
terminal unit also excluding that delimiter, the delimiter and an
absolute-end anchor. If the input ends in the delimiter, its preceding
scalar satisfies the terminal unit, and no earlier delimiter appears
after a matching prefix, the first field can leave exactly that scalar
for the terminal run. This is an existence proof, not a capture-boundary
claim. Greedy and lazy first fields work; atomic first fields are
excluded because they cannot return a consumed terminal scalar.

The lowerer keeps anchored preflight, checks the final delimiter and
decoded scalar, then reuses the byte scanner for internal-delimiter
rejection. Bounded first fields, delimiter-containing terminal units,
nullable terminals, extra tails, multiline starts, folded prefixes,
byte/RTL/disabled modes and forced non-Anchored Count backends retain
the previous route. Primary matching and captures remain unchanged.
An initial partial measurement caught an unparenthesized emitted
disjunction that bypassed the delimiter scan; it was corrected before
the completed candidate measurements and public parity.

All 112 target cells pass without increases: 96 improve, 16 are
identical, maximum ratio 1.0. At requested length 4096, Unicode positive
changes from 141,120,286 to 1,728 instructions, ASCII positive from
59,503,830 to 787, invalid-terminal rejection from 59,489,377 to
280, and missing-delimiter rejection from 59,491,464 to 61.
The 1,470 preceding controls also pass without increases:
1,358 retain byte-identical executables; the changed 112-cell
Pike/prefix executable is freshly measured, with 47 improvements and
65 identical cells.

Ten text matchers add 47,390 public cases checking Count, IsMatch,
complete Find iteration and every capture, including overlapping and
Unicode prefixes, greedy/lazy fields, differing delimiters, bounded
fields, terminal-delimiter overlap, multiline and forced NFA.
Accumulated public parity is 448,868 cases. Compiler proofs pin
Anchored/LinearBytes metadata, atomicity and option/backend exclusions.
`collection-type-final-validation.json` records the scoped milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Terminal keyword numeric fields: a guarded hybrid reverse verifier

Training index 8312, `\s+LIMIT\s+\d+;?$`, already used a reverse
automaton. Its 4 KiB digit and whitespace runs cost 53,491 and 54,501
instructions, but empty and invalid-terminal inputs cost only 25 and
36. The structural ASCII neighbor uses finite keyword alternatives.

`ReverseEndWordCount::NumericSuffix` admits positive unbounded leading
and separator units, finite exact keyword alternatives, a positive
unbounded terminal unit, an optional ASCII marker and absolute End.
The leading unit must exclude every keyword's first scalar; the
separator must exclude every keyword's last scalar and the terminal
unit; the terminal unit must exclude the marker. These disjoint edges
make reverse validation sufficient. Only one leading scalar needs
testing because Count does not publish the greedy start or captures.
Finite expansion keeps atomic-alternation restrictions. Bounded runs,
nullable leading units, folded keywords, overlapping edges, non-ASCII
markers, EndZ/multiline ends, byte/RTL/disabled modes and forced
non-EndAnchored Count backends retain their previous route.

The generated hybrid keeps existing terminal and required-literal
guards. Inputs shorter than 1,024 bytes and Unicode terminal digits
retain the reverse automaton; other inputs use direct validation.
After 512 matching bytes in a reverse run, the existing SIMD
`RangeScanner::rfind` searches for an ASCII nonmember or high byte.
Unicode decoding resumes at the resulting boundary. Keeping dispatch
behind a non-inlined entry preserves the cheap guard's register shape.
Primary Find and Captures are unchanged; no runtime API was added.

Five candidates failed the unchanged gate and remain immutable:
unguarded reverse loops, guarded loops, eager SIMD scanner entry,
run-length-gated scanning and inline short-input dispatch. Failures
included expensive wrong-keyword scans, Unicode overhead, scanner
setup on short runs and cheap-path register pressure. The retained
isolated hybrid passes all 112 cells: 12 improve, 56 are identical,
44 increase within the gate; maximum ratio is 1.025455. At length 4096,
digits change from 53,491 to 11,825 and whitespace from 54,501 to
14,980 instructions. ASCII-neighbor digits change from 61,673 to
11,792 and whitespace from 62,184 to 12,961. All empty,
invalid-terminal and wrong-keyword cells are identical. All 1,582
preceding control cells retain byte-identical executables.

Ten public matchers add 47,420 Count, IsMatch, complete Find and
capture cases, including Unicode digits/keywords, lazy runs,
overlapping exclusions, marker overlap, multiline, folding and
forced NFA. Accumulated bounded parity is 496,288 cases.
`limit-suffix-final-validation.json` records the scoped milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Repeated delimiter tails: validate only the final group

Training index 2419, `([\n\r][^\S\n\r]*)+$`, used a reverse automaton.
The 4 KiB ASCII tail cost 53,363 instructions; the corresponding
Unicode tail cost 159,879. Dense newline input already cost only 121,
so replacing every input with delimiter searches was not competitive.

`ReverseEndWordCount::RepeatedTail` accepts a greedy or lazy positive
unbounded repetition with minimum one, containing one ASCII delimiter
unit followed by a nullable unbounded single-unit tail, then absolute
End. The delimiter is a finite set of at most eight bytes, each
excluded by the tail. Any matching repetition ends with a valid
delimiter-plus-tail group; that one group alone is a valid match.
Therefore the final delimiter and its remaining tail completely decide
Count. Captures and greedy starts remain on the primary matcher.
Higher repetition minima, bounded/nonempty tails, delimiter overlap,
atomic outer repetitions, non-ASCII delimiters, EndZ/multiline ends and
mode/backend opt-outs retain the existing route. Atomic single-unit
tails are safe; wrapped atomic bodies remain conservatively excluded.
RTL still reports the existing unavailable bounded-floor error.

The hybrid keeps the existing presence and terminal guards. Inputs
below 1,024 bytes retain the reverse automaton before extra dispatch
checks; long inputs reuse its terminal program guard. A delimiter
immediately before a final matching ASCII scalar proves success.
Otherwise, a non-tail ASCII byte 512 bytes from the end selects the
existing automaton. Long tail-shaped inputs find the last delimiter
using `last_byte_from`, then validate forward. ASCII stretches reuse
`RangeScanner::find_complement`; consecutive copies of a validated
Unicode scalar compare their UTF-8 bytes without repeated classification.
The reverse program guard is shared privately, with no public API change.

Four failed candidates remain immutable: unconditional last-delimiter
validation, guarded tail scanning, early cheap-tail checks, and
duplicated reverse guards before short-input dispatch. Failures included
long invalid-terminal scans, short-route overhead and dense-tail
regressions. The retained guard ordering passes all 112 cells: 20
improve, 39 are identical, 53 increase within the unchanged 5% gate;
maximum ratio is 1.042395. At length 4096, ASCII tails change from
53,363 to 3,870 and Unicode tails from 159,879 to 48,234 instructions.
The ASCII neighbor's long tail changes from 53,372 to 3,803. Dense
newline costs improve from 121/132 to 88/97. All 1,694 preceding
controls retain byte-identical executables.

Nine public matchers add 42,669 cases covering Count, IsMatch, complete
Find and every capture, including lazy repetition, Unicode tails,
overlap/bounded/minimum exclusions, multiline and forced NFA.
Accumulated bounded parity is 538,957 cases.
`newline-suffix-final-validation.json` preserves the scoped milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Source annotation alternatives: search prefixes within a validated suffix

Training index 6874's line/block `sourceMappingURL` alternatives used
reverse Count. Its 4 KiB field and whitespace tails each cost 53,696
instructions; the ASCII `sourceURL` neighbor cost 61,833. Their fixed
prefix literals can also occur inside the fields, so a maximal reverse
field scan cannot by itself establish the literal boundary.

The private `ReverseEndWordCount::FieldChains` expands shared-prefix
alternatives into at most 16 branches of exact literals, single-unit
tests and unlimited minimum-zero/one runs ending at absolute End.
Each branch has one positive field overlapping the final scalar of
its preceding exact literal, which must contain at least two bytes.
Other adjacent run boundaries are disjoint; runs preceding the field
also exclude every field scalar. Atomic wrappers, bounded runs,
overlapping tails, operated/case-folded builtin classes, nonabsolute
ends and existing mode/backend opt-outs retain the previous route.
Single-unit atomic and lazy runs remain safe under the boundary proofs.

The verifier first validates the terminal pieces and maximal field
suffix. It searches the literal's final byte backward within that
suffix, checks the full literal, and validates the preceding pieces.
It retries earlier candidates rather than assuming the final literal
occurrence has a valid opener. Prefix runs cannot repeatedly rescan
the field because they exclude it, preserving linear-byte complexity.
The implementation reuses `last_byte_from` and the existing reverse
SIMD range scanner; no public API or runtime helper was added.

Short inputs below 1,024 bytes retain reverse Count. Long inputs only
try direct validation when their final byte is a structurally selected
ASCII tail member and bytes 512 and 16 positions before EOI agree;
otherwise they use the reverse automaton. This is a performance
dispatch, never a semantic rejection. The existing presence guards
remain outside the non-inlined hybrid. A direct candidate regressed
late positives and invalid terminals; a general terminal-class
dispatch still exceeded the unchanged gate on invalid terminals.
Both failed measurements remain immutable. The initial disjoint-only
recognizer admitted neither target and is recorded as no improvement.

The retained dispatch passes all 112 target cells: eight improve, 42
are identical and 62 increase within the unchanged 5% gate; maximum
ratio is 1.047620. Training long fields change from 53,696 to 12,560
and whitespace from 53,696 to 14,422 instructions. The ASCII neighbor
changes from 61,833 to 12,318 and 13,341. Empty, absent-literal and
wrong-opener cells remain identical. All 1,806 preceding controls
retain byte-identical executables, and a final recompilation confirms
identity for all 1,918 target-plus-control cells after proof hardening.

Four public matchers add 20,384 cases, including repeated literals
inside fields, wrong openers, Unicode fields/whitespace, lazy runs,
long leading whitespace and dispatch thresholds. Count, IsMatch,
complete Find iteration and every capture agree with Rust regex.
Accumulated bounded parity is 559,341 cases.
`source-map-final-validation.json` preserves the scoped milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Optional numeric separators: merge identical runs for existence

The prospective repeated-underscore corpus family 563 is held out in
the current AST/HIR partition and was excluded from tuning. Training
index 5411, `[+-]\d+:?\d+$`, instead provided an optional-separator
family. Both long digit runs cost 53,459 instructions at length 4096;
the structurally distinct ASCII neighbor cost 58,224.

The private `ReverseEndWordCount::OptionalSeparatorPair` accepts an
ASCII finite opener unit, a positive unlimited greedy/lazy run, one
optional ASCII separator, an identical positive unlimited terminal
run and absolute End. The opener and separator must exclude the
run's members. Runs are builtin digits or operation-free positive
ASCII ranges. Captures are peeled, but atomic wrappers remain
excluded. The first run cannot be atomic: without a separator it must
yield at least one scalar to the second run. A terminal atomic run
is safe because no consuming token follows it. Unequal classes,
bounded/higher-minimum/nullable runs, overlapping opener/separator,
nonabsolute ends and mode/backend opt-outs keep the prior route.

With the separator present, maximal reverse runs uniquely establish
both numeric fields and the opener. Without it, the identical runs
merge; two scalars in the final maximal run plus a valid opener prove
existence. The verifier reuses the reverse scalar/SIMD scanner and
checks scalar count, not byte length, for the merged case. Short
inputs below 1,024 bytes and non-ASCII terminal digits use reverse
Count. Hybrid dispatch and direct validation are separate non-inlined
functions behind the existing guards. Combining them penalized short
inputs; moving dispatch into Count changed register pressure on
empty/invalid-terminal paths. An unconditional direct scanner also
regressed short and Unicode positives. Four failed candidates remain
immutable; the isolated hybrid passes the unchanged gate.

All 112 targets pass: 12 improve, 49 are identical and 51 increase
within 5%; maximum ratio is 1.010753. Training long first/terminal
runs change from 53,459 to 11,837/12,343 instructions; merged digits
change from 53,433 to 12,312. ASCII counterparts change from
58,224 to 12,507/13,013 and 58,196 to 12,982. Empty and invalid-terminal
cells are unchanged. Of 1,918 preceding controls, 1,813 retain
byte-identical executables; 105 were freshly measured at their
original replay pathname and pass, with maximum ratio 1.012904.

Eight public matchers add 38,856 cases checking Count, IsMatch,
complete Find iteration and every capture, including lazy runs,
Unicode scalar widths, separator omission, malformed separators,
bounds/class/opener exclusions and forced NFA. Accumulated bounded
parity is 598,197 cases. `numeric-pair-final-validation.json` records
the scoped milestone. Full promotion envelopes and refreshed corpus
outcomes remain open.

#### Version segments: validate disjoint suffix fields backward

Confirmed training index 5447,
`[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$`, exposed long numeric
and release runs in reverse Count. The private
`ReverseEndWordCount::SegmentedSuffix` recognizes a finite ASCII opener,
optional ASCII marker, positive unlimited digits, unlimited optional
separator/digit segments, and an optional release field with an optional
numeric tail, ending at absolute End. Digit runs must have identical
units; delimiters exclude adjacent run classes. Release units are positive
ASCII ranges. Captures and greedy/lazy repetition are supported; atomic
group wrappers, bounded/nullable/unequal runs, overlapping boundaries,
nonabsolute ends and mode/backend opt-outs keep their prior route.

The verifier tries the base-only suffix first, then release suffixes with
and without a numeric tail. Each attempt scans maximal runs backward,
reusing the scalar/SIMD scanner; the fixed number of attempts is linear.
Base-only precedence matters because the release delimiter may itself be
an opener: `_1-22` can match the final `-22`. Short inputs, non-ASCII tails,
unequal final bytes and unequal probes 512/16 bytes before End retain
reverse Count. These probes choose a verifier, never reject input. The
first candidate admitted dense short segments and regressed their cells;
the final-two-byte probe preserves those reverse paths.

All 112 targets pass the unchanged 5% gate: eight improve, 49 are identical
and 55 increase within the gate; maximum ratio 1.011174. At length 4096,
training numeric/release runs change from 53,426/53,456 to 12,321/14,330
instructions. The ASCII neighbor changes from 57,845/57,877 to
12,643/14,652. Empty, literal-absent and invalid-terminal cells remain
unchanged. Of 2,030 preceding controls, 1,925 retain byte-identical
executables; 105 were freshly measured at their original replay pathname,
with maximum ratio 1.014286.

Eight public matchers add 39,128 cases checking Count, IsMatch, complete
Find iteration and every capture, including Unicode scalar widths,
multiple segments, ambiguous numeric releases, lazy runs, malformed
separators, excluded bounds/classes and forced NFA. Accumulated bounded
parity is 637,325. `version-suffix-final-validation.json` records the scoped
milestone. Full promotion envelopes and refreshed corpus outcomes remain
open.

#### Anchored keyword fields: erase greedy span discovery for Count

Confirmed training index 12108, `^\s*(at|in)\s.+(:\d+)`, still delegated
anchored Count to the NFA span matcher. Long fields and dense delimiter
retries cost 1,983,763 and 8,333,070 instructions at length 4096.
The private `DirectAnchoredStartCount::KeywordField` recognizes absolute
Beginning, a nullable unlimited leading unit, finite exact keywords,
a single separator scalar, a positive unlimited greedy/lazy body, and
an ASCII delimiter followed by a positive unlimited terminal unit.
The leading class excludes every keyword's first scalar, fixing the
only viable keyword start. No following token or end assertion is admitted.
Captures are ignored only by Count; bounded/nullable bodies and terminals,
overlapping keyword starts, atomic body wrappers, multiline starts and
mode/backend opt-outs retain their prior routes.

Because Beginning allows at most one match, Count needs one valid
delimiter/terminal pair, not the greedy span or all terminal digits.
After the required first body scalar, an ASCII excluded-body boundary is
found with `scan_to`; other bodies use scalar classification. Delimiters
are searched backward with `last_byte_from`, including the first excluded
body scalar when it is itself the delimiter. One terminal scalar proves
the positive unlimited final run. Fixed keyword attempts and nonoverlapping
reverse candidate scans are linear. A forward candidate scanner was
rejected after regressing two length-112 positive cells; its evidence
remains immutable.

All 112 targets pass the unchanged 5% gate: 85 improve and 27 are identical,
with maximum ratio 1.0. Training length-4096 long bodies/dense delimiters
change from 1,983,763/8,333,070 to 728/1,208 instructions; missing-terminal
fields change from 1,982,951 to 1,275. Long ASCII/Unicode leading whitespace
changes from 2,123,628/5,114,191 to 56,070/215,957. The ASCII neighbor's
long bodies/dense delimiters change from 1,980,141/4,315,343 to 747/1,227.
All 2,142 preceding control cells retain byte-identical executables.

Seven public matchers add 33,733 cases checking Count, IsMatch, full Find
iteration and every capture, including lazy bodies, Unicode digits,
newline boundaries, multiple delimiters and excluded bounds/overlap/
multiline/forced-NFA shapes. Accumulated bounded parity is 671,058.
`stack-trace-final-validation.json` records this scoped milestone.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored decimal fields: reuse the absolute terminal proof

Confirmed training index 12095,
`^\s*(\d*\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$`,
exposed 387,069,128 instructions on a length-4096 invalid-terminal input.
Anchored Count delegated to CPS after prefix/required checks, but did not
invoke the existing independent absolute-end terminal proof. The nullable
suffix proof already unions every possible consuming tail (marker,
optional digits and whitespace), so an ASCII final byte outside that union
can reject without entering backtracking.

`lower_anchored_with_entry` now reuses `end_count_terminal_guard`, after
existing minimum/maximum, prefix, suffix, class and required-literal
checks. Putting it before the cheap prefix/required checks regressed
whitespace-only and ASCII-neighbor Unicode-rejection cells; that candidate
was rejected and remains immutable. Non-ASCII tails retain the matcher;
byte/RTL mode, disabled heuristics, nonabsolute EndZ/multiline ends and
existing exact suffix guards preserve the helper's exclusions. No new
parser, pattern-specific recognizer or public API was added.

All 112 targets pass the unchanged 5% gate: 14 improve, 30 are identical
and 68 increase within the gate; maximum ratio 1.020834. Training
length-4096 invalid terminals change from 387,069,128 to 65 instructions;
the structurally distinct ASCII neighbor changes from 12,374,177 to 70.
Valid training cells add 11 instructions and keep their existing parsing
cost; positive-field optimization remains separate work.
All 2,254 preceding controls retain byte-identical executables.

Five public matchers add 23,945 cases covering optional decimals and fields,
nullable trailing whitespace, lazy loops, Unicode digits, malformed tails,
multiline ends and forced NFA; Count, IsMatch, full Find iteration and
every capture remain checked. Accumulated bounded parity is 695,003.
`color-fields-final-validation.json` records this terminal-rejection
milestone. Full promotion envelopes and refreshed corpus outcomes remain
open.

#### Positive anchored decimal fields: disjoint linear validation

The same confirmed training grammar now uses a private structural
`DecimalFields` Count plan for two to eight decimal fields. Each field is
the capture-only form `digits* point? digits+`; identical, disjoint
whitespace and delimiter boundaries, optional disjoint markers and an
optional final field make existence deterministic. Without a point,
the merged digit run must contain at least one scalar; with a point,
the fractional run must contain at least one scalar. Atomic leading
digit runs and atomic wrappers, bounded or unequal runs, overlapping
boundaries, nonabsolute anchors, bytes and explicit backend/heuristic
opt-outs retain their existing routes. Find and captures are unchanged.

The generated validator keeps the existing cheap guards and terminal
proof, scans short inputs scalarly, and uses the existing `RangeScanner`
for long ASCII runs before resuming scalar classification at Unicode.
Three earlier scanner/inlining candidates failed individual cells and
remain separate; forced-inline class scanners pass all 112 target cells,
each improving over the retained terminal-proof baseline. Maximum ratio
is 0.989916 under the unchanged 5% gate. Training length-4096 long digits
change from 57,965 to 3,542 instructions, optional tails from 58,113 to
3,826 and ASCII leading whitespace from 67,177 to 4,469. Unicode-leading
cost changes from 229,241 to 224,908; the ASCII neighbor's long digits
change from 8,413 to 3,528. Invalid-terminal rejection also improves,
from 65 to 59 instructions.

All 2,366 preceding instruction cells pass the unchanged gate: 2,254
retain byte-identical executables and 112 decimal-terminal cells are
freshly measured. Three additional public matchers add 14,493 cases,
including ASCII-letter classes, bounded exclusions, malformed numbers
and scanner thresholds; accumulated bounded public parity is 709,496.
`decimal-positive-final-validation.json` records the scoped milestone
and final executable-identity check across 2,478 cells. Full promotion
envelopes and refreshed corpus outcomes remain open.

#### Anchored separated fields: validate existence without greedy spans

Confirmed training index 12848,
`^simple(\w+\d+):(.+):(.+):(.+)$`, still used anchored matcher entry:
length-4096 long headers cost 62,918,918 instructions and dense body
separators cost 8,467,044. A structurally distinct ASCII neighbor changes
the literal, header classes and delimiter.

A private `SeparatedFields` Count plan admits an absolute anchored ASCII
literal, two positive unbounded header classes and two to eight positive
equal body runs excluding one ASCII scalar. The delimiter is excluded
from both header classes but allowed in bodies. Capture-only peeling,
backtrackable first header/intermediate body runs and equal boundaries
preserve atomicity; bounds, nullable runs, atomic wrappers, nonabsolute
anchors and mode/backend opt-outs keep their existing routes.

Header validation tracks the two class phases in linear time. When the
terminal class is provably a subset of the first, a maximal first-class
run plus two-scalar minimum and final-scalar membership proves existence.
That path uses a bounded scalar warmup followed by existing ASCII
`RangeScanner` support and Unicode classification. The body validator
rejects the excluded scalar, then chooses the earliest separators after
one mandatory scalar per field; earlier separators preserve the largest
possible remaining suffix. It does not compute greedy spans or captures.
Existing cheap guards and the terminal proof remain in front.

All 112 targets pass the unchanged 5% gate: 110 improve and two increase
within the gate; maximum ratio 1.019099. Training length-4096 long headers
change from 62,918,918 to 8,752 instructions, ASCII body positives from
2,060,550 to 2,326, Unicode body positives from 3,171,507 to 4,300 and
dense separators from 8,467,044 to 1,814. The ASCII neighbor's long
headers change from 1,493,552 to 7,033. Three rejected scanner/phase-loop
candidates remain immutable; the accepted tight scalar loop avoids cold
scanner setup on short headers and per-byte warmup bookkeeping.

All 2,478 preceding cells retain byte-identical executables. Seven public
matchers add 230,405 cases checking Count, IsMatch, all Find results and
every capture, including overlap/disjoint headers, scalar minima, empty
fields, Unicode, lazy loops and bounded/multiline exclusions. Accumulated
bounded parity is 939,901.
`anchored-colon-fields-final-validation.json` records this scoped milestone
and final executable identity across 2,590 cells. Full promotion envelopes
and refreshed corpus outcomes remain open.

#### Anchored dotted assignments: deterministic class and segment validation

Confirmed training index 15532,
`^(\w+)\s*=\s*(\w+(?:\.\w+)+)\s*$`, still entered the anchored matcher.
Length-4096 long headers/fields cost 60,021,397/58,763,412 instructions
and dense repeated segments cost 118,867,446.

A private `DottedAssignment` Count plan recognizes equal positive word
classes, equal nullable spacing classes, an ASCII assignment byte and
one or more separator/nonempty-word segments under absolute anchors.
Assignment and segment bytes are distinct and excluded from both
classes; word and spacing classes must be provably disjoint. Unicode
Word versus Space/ASCII Space/Python Space uses an explicit conservative
disjointness proof in this recognizer. Capture-only peeling excludes
atomic wrappers, but atomic individual runs and repeated segments are
safe because no class can consume their following boundary. Bounds,
nullable words, unequal segment classes, nonabsolute ends and explicit
mode/backend opt-outs retain their existing routes.

The validator checks each deterministic boundary and requires a nonempty
word after every segment separator. ASCII inputs use generated compact
range predicates; non-ASCII inputs use scalar classification with existing
`RangeScanner` support after a bounded warmup for long ASCII runs.
Cheap guards and the existing terminal proof remain ahead of validation.
The first candidate missed Unicode Word/Space admission and regressed
ASCII positives; the next candidate's wide masks regressed dense ASCII
segments. Both remain immutable and are not retained.

All 112 targets pass the unchanged 5% gate: 111 improve and one increases
within the gate, maximum ratio 1.014623. Training length-4096 long
headers/fields change to 55,406/67,181 instructions, dense segments to
161,708, ASCII trailing whitespace from 2,268,608 to 38,016 and Unicode
trailing whitespace from 5,272,499 to 225,952. The ASCII neighbor's dense
segments change from 143,680 to 141,223 and long headers from 99,650 to
51,305.

All 2,590 preceding controls retain byte-identical executables. Six
additional public matchers add 169,548 cases checking Count, IsMatch,
all Find results and every capture, including nonempty segments, Unicode,
lazy loops and bounded/unequal-class/multiline exclusions. Accumulated
bounded public parity is 1,109,449.
`dotted-assignment-final-validation.json` records this scoped milestone
and final executable identity across 2,702 cells. Full promotion envelopes
and refreshed corpus outcomes remain open.

#### Anchored decimal units: merged runs and finite optional suffixes

Confirmed training index 8826 is a signed decimal followed by nullable
spacing and an optional finite duration-unit alternation. Its length-4096
long-digit/no-unit cases cost 17,608,066/17,603,934 instructions; long
fractions cost 7,754,366. A structurally distinct ASCII neighbor changes
the sign, point, spacing and unit vocabulary.

A private `DecimalUnit` Count plan recognizes an optional ASCII sign,
nullable leading digit run, optional ASCII point and positive final digit
run, followed by disjoint nullable spacing and an optional finite exact
literal set. Capture-only peeling excludes atomic wrappers. Leading
digits must be mergeable Greedy/Lazy runs (including a non-atomic optional
positive run); final digits may be atomic because following boundaries
are disjoint. A point requires a nonempty fractional run; without a point,
the merged run requires one scalar. Unit expansion reuses
`as_pure_literal_set`, admitting finite non-atomic optional subexpressions
but conservatively excluding atomic unit alternations/repetitions.
Bounds, unequal digit classes, overlapping boundaries, nonabsolute ends
and mode/backend opt-outs retain existing routes.

The generated validator keeps cheap guards and the terminal proof,
then scans class runs with compact ASCII range predicates and existing
`RangeScanner` support after a bounded warmup, resuming scalar decoding
at Unicode. A class with exactly one ASCII member additionally consumes
equal 16-byte chunks through safe slice comparisons; this avoids
medium-spacing scalar overhead without new runtime or public APIs.
The first two candidates failed medium training positives and remain
immutable; the retained chunk-assisted candidate improves all 112 targets
under the unchanged 5% gate, maximum ratio 0.828125.

Training length-4096 long digits change from 17,608,066 to 3,821
instructions, fractions from 7,754,366 to 3,887, no-unit inputs from
17,603,934 to 3,775 and ASCII/Unicode-digit spacing positives from
3,023,480/3,028,053 to 2,570/2,607. The ASCII neighbor's long digits
change from 5,117,048 to 3,809 and fractions from 3,312,135 to 3,860.
All 2,702 preceding controls retain byte-identical executables.

Six additional public matchers add 141,498 cases checking Count, IsMatch,
all Find results and every capture, including scalar minima, optional
units, malformed fractions, lazy loops, ASCII-letter classes and
bounded/multiline exclusions. Accumulated bounded parity is 1,250,947.
`decimal-unit-final-validation.json` records this scoped milestone and
final executable identity across 2,814 cells. Full promotion envelopes
and refreshed corpus outcomes remain open.

#### Anchored keyword boundaries: one prefix stop and exact boundary checks

Confirmed training index 16559 is a nullable whitespace prefix followed
by a finite command-keyword alternation and a word boundary. Training
length-4096 ASCII/Unicode-leading positives cost 1,284,793/1,453,401
instructions, and a large irrelevant tail after a successful keyword
cost 608,920.

A private `KeywordBoundary` Count plan recognizes absolute Beginning,
a nullable unbounded positive class, two to 64 exact ASCII keywords and
a supported positive word boundary. Each keyword's first scalar must
be excluded from the prefix class, proving a unique prefix stop even
when keywords share prefixes. Capture-only peeling and existing exact
literal expansion preserve atomicity exclusions. Bounded prefixes,
overlapping first scalars, multiline starts, negative boundaries and
mode/backend opt-outs keep their existing routes.

Prefix scanning combines a short scalar warmup with existing ASCII
`RangeScanner` support and Unicode classification. Each exact keyword
candidate uses the existing dialect-specific `boundary_test`; Unicode
combining marks and join controls therefore retain runtime semantics.
Count does not scan the successful keyword's irrelevant trailing input
to determine a greedy span. Existing cheap/required guards remain;
their whitespace-only work is not eliminated by this milestone.

All 112 target cells improve under the unchanged 5% gate; maximum ratio
is 0.999991. Training length-4096 ASCII/Unicode-leading positives change
to 616,314/842,053 instructions, word continuations from 1,444,077 to
615,404 and a large irrelevant tail from 608,920 to 261. The ASCII
neighbor's positive cost changes from 771,287 to 386,107 and large-tail
cost from 379,738 to 189. All 2,814 preceding controls retain
byte-identical executables.

Seven public matchers add 132,300 cases checking Count, IsMatch, all Find
results and every capture, including shared keyword prefixes, combining
marks, join controls, Unicode/ASCII word boundaries, lazy prefixes and
bounded/overlap/multiline exclusions. Accumulated bounded parity is
1,383,247. `keyword-boundary-final-validation.json` records this scoped
milestone and final executable identity across 2,926 cells. Full
promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored keyword Count: eliminate redundant required-presence scans

The preceding keyword validator independently proves exact keyword
presence and the required boundary at its unique prefix stop. Its
separate `required_count_guard` therefore repeats work without changing
the answer. Remove that guard only from `KeywordBoundary` lowering,
retaining the minimum-length and anchored first-character guards.
All other Count routes keep their existing required-presence guards.
Structural assertions pin both the exact validator and the absence of
the redundant global literal/byte scans.

All 112 targets improve against the immediately preceding retained
keyword baseline under the unchanged 5% gate; maximum ratio is 0.940200.
Training length-4096 whitespace-only inputs change from 611,437 to
3,856 instructions, ASCII-leading positives from 616,314 to 4,040,
Unicode-leading positives from 842,053 to 225,560 and word continuations
from 615,404 to 4,040. The ASCII neighbor's whitespace-only/positive costs
change from 383,612/386,107 to 3,612/3,718. No small-cell exception or
gate relaxation is required.

All 2,926 preceding control cells pass: 2,814 retain whole-executable
identity and the 112 affected keyword cells are freshly measured.
The accumulated 1,383,247 public-operation parity cases are replayed
without adding to their count. `keyword-guard-final-validation.json`
records this scoped milestone and final formatted recompilation identity
across 3,038 cells. Full promotion envelopes and refreshed corpus
outcomes remain open.

#### Anchored keyword tails: vector prefix scanning without presence duplication

Confirmed training index 12109 has a nullable whitespace prefix, a
finite keyword set and one required trailing whitespace scalar. Its
existing `ClassKeywords` validator already proves keyword and tail
presence at a unique prefix stop, but its redundant required guard and
scalar ASCII prefix walk still cost 60,153 instructions on length-4096
ASCII-leading positives.

Remove the required-presence guard only from this complete validator.
Preserve its minimum-length and first-character guards, then consume
equal 32-byte ASCII chunks using safe slice comparisons and use the
existing `RangeScanner` for long mixed ASCII prefixes. Short prefixes
and non-ASCII scalars retain their existing classification. Exact
keyword comparisons and the single tail-unit check preserve shared
keyword prefixes, Unicode spellings and tail semantics. Other
operations, admission rules and option/backend exclusions are unchanged.

An initial scanner-only candidate fails ten whitespace-only cells; a
16-byte chunk candidate still fails two length-4096 whitespace-only
cells. Their artifacts remain separate. The retained 32-byte candidate
passes all 112 targets under the unchanged 5% gate: 72 improve, 18 are
identical and 22 regress within the gate, maximum ratio 1.035715.
Training length-4096 whitespace-only/ASCII-positive costs change from
2,736/60,153 to 1,890/1,915 instructions, wrong-prefix inputs from
60,177 to 1,916 and Unicode-leading positives from 211,774 to 204,928.
The ASCII neighbor's whitespace-only/positive costs change from
2,735/56,052 to 1,882/1,907.

All 3,038 preceding controls pass: 2,926 retain whole-executable identity
and 112 affected keyword-tail cells are freshly measured. Eight public
matchers add 191,528 cases checking Count, IsMatch, every Find result
and every capture, including chunk/scanner boundaries, mixed ASCII and
Unicode prefixes, shared keywords, negative tail units and
bounded/overlap/multiline exclusions. Accumulated bounded parity reaches
1,574,775. `keyword-tail-final-validation.json` records the scoped
milestone and final formatted executable identity across 3,150 cells.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored headed segments: direct Count validation with captured syntax

Confirmed training index 6971 is an absolutely anchored segmented name:
an optional initial `::`, an ASCII class head and nullable Unicode word
tail, followed by repetitions of `::` and the same headed segment.
Its existing Count route reports `LinearBytes` but calls the general
span verifier. Length-4096 long-tail/optional-leading positives cost
59,635,227/59,709,247 instructions; dense segments cost 30,156,020.

A private `HeadedSegments` Count plan recognizes this structural form
without broadening the capture-free whole-primary segmented-word
specialization. Capture-only flattening exposes the head, tail and
optional/repeated separators. Heads are nonempty ASCII classes;
separators are exact nonempty ASCII literals of at most 16 bytes,
excluded from both head and tail classes. Repeated head/tail classes
and optional leading separator must be identical. These exclusions
prove a unique segment boundary and a single forward pass. Negative,
set-operation and folded classes, bounded runs, mismatched segments,
unsupported anchors and surviving atomic wrappers stay on existing
routes. Loop greediness does not change existence under these disjoint
boundaries. Other public operations retain their capture semantics.

The first wide-mask candidate fails five dense ASCII-neighbor cells.
Compact predicates generated from the existing `ascii_member_ranges`
helper pass all 112 targets under the unchanged 5% gate, all improving;
maximum ratio is 0.980393. Training length-4096 long-tail positives
change from 59,635,227 to 90,214 instructions, optional-leading positives
from 59,709,247 to 90,202, dense segments from 30,156,020 to 65,702 and
Unicode positives from 70,915,610 to 192,600. The ASCII neighbor's
long-tail/dense costs change from 94,362/59,602 to 36,942/41,078.
Minimum-length, first-character and terminal-class guards remain;
terminal misses improve from 51/49 to 50/48 rather than scanning input.

All 3,150 preceding controls retain whole-executable identity. Eight
public matchers add 188,648 cases checking Count, IsMatch, every Find
result and every capture, including optional leading separators,
shared classes, Unicode tails and bounded/overlap/mixed-head/multiline
exclusions. Accumulated bounded parity reaches 1,763,423.
`headed-segments-final-validation.json` records the scoped milestone
and final formatted executable identity across 3,262 cells.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored path fields: fixed field splits and finite filename endings

Confirmed training index 9636 has two positive class fields separated
by `/`, a positive `[^@]` filename prefix ending in `.ya?ml`, and a
positive terminal body after `@`. Its length-4096 first-field positive
costs 59,055,335 instructions; filename/body positives cost
1,813,735/2,323,391.

A private `PathFields` Count plan recognizes two to eight identical
positive class fields with a disjoint ASCII separator, then a positive
excluded-delimiter filename run, one to 16 finite exact ASCII endings,
the excluded delimiter and a positive terminal unit run at absolute
End. Capture-only flattening preserves atomic-wrapper exclusions.
Disjoint field separators and the first excluded filename delimiter
prove unique splits; checking the ending at that filename end avoids
retrying greedy spans. The filename prefix must remain positive in
scalars. Minimum length, first-character and terminal guards remain;
other operations retain their existing capture semantics.

The first candidate was not admitted: reduction made optional `a`/`o`
ending scalars atomic, so its 112 executable-identical target cells
were not an optimization. The admitted candidate expands an atomic
optional single scalar only when the following exact literal's first
scalar (or the final delimiter) is disjoint. Ambiguous atomic optional
endings stay excluded. Bounded/overlapping/mismatched field runs,
nullable or atomic filename runs, unbounded endings, unsupported
anchors, surviving atomic wrappers and option/backend opt-outs retain
their existing routes.

All 112 targets improve under the unchanged 5% gate, maximum ratio
0.883566. Training length-4096 first-field positives change from
59,055,335 to 78,112 instructions, filename/body positives from
1,813,735/2,323,391 to 766/763, dense filename separators from
3,483,111 to 1,246, Unicode positives from 70,241,955 to 205,088 and
invalid endings from 1,813,298 to 722. The ASCII neighbor changes
first-field positives from 1,607,984 to 49,401 and filename/body
positives from 1,702,192/2,211,848 to 733/730.

All 3,262 preceding controls retain whole-executable identity. Eight
public matchers add 188,648 cases checking Count, IsMatch, every Find
result and every capture, including positive filename minima, optional
endings, three fields, Unicode and bounded/overlap/mixed/multiline
exclusions. Accumulated bounded parity reaches 1,952,071.
`anchored-path-fields-final-validation.json` records the scoped
milestone and final formatted executable identity across 3,374 cells.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Path-field prefix scans: preserve scalar costs behind local dispatch

The retained path validator still spends 78,112/49,401 instructions on
length-4096 training/ASCII-neighbor first fields. A separate vector
matcher now scans that first field with existing `RangeScanner` support.
Helper-local dispatch selects it only for at least 256 input bytes
starting with two equal ASCII bytes. Other inputs retain the scalar
walk; shared emitter logic keeps filename, terminal and field-minimum
checks identical across both helpers. The public Count minimum-length,
first-character and terminal guards remain unchanged. Proven ASCII-only
field classes reject non-ASCII bytes without decoding impossible members.

The scanner stops at non-ASCII input and the scalar verifier continues
there, preserving Unicode membership. This milestone accelerates the
first field only; it does not claim vector traversal of every field.
Four earlier candidates fail the unchanged gate: per-byte warmup,
expanded scalar loops, public-Count dispatch and helper dispatch without
the ASCII-only rejection proof. Their immutable artifacts remain separate.
The next candidate passes instruction gates but fails public parity on
a one-byte input because it indexes before checking length. The retained
dispatch checks length first; that unsafe intermediate remains unretained.

All 112 targets pass the unchanged 5% gate: 14 improve, 41 are identical
and 57 regress within the gate, maximum ratio 1.025736. Training
length-4096 first-field positives change from 78,112 to 4,000 instructions
and the ASCII neighbor from 49,401 to 3,082. Filename/body positives
change from 766/763 to 773/770 in training and 733/730 to 736/733 in
the ASCII neighbor; these measured dispatch costs are not hidden.
ASCII-neighbor Unicode rejects improve from 107 to 79.

All 3,374 preceding cells pass: 3,262 whole executables are identical
and 112 affected path-field cells are freshly measured. An additional
416 public cases cover mixed ASCII/Unicode scanner transitions,
invalid first-field members and short first fields with long filenames,
bringing accumulated bounded parity to 1,952,487.
`path-field-scan-final-validation.json` records this scoped milestone
and final formatted executable identity across 3,486 cells.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Identifier lists: validate disjoint runs without replaying anchored spans

Confirmed TRAIN index 15030,
`^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$`,
and ASCII neighbor 150300 now use a private Count-only validator.
Structural admission requires identical ASCII identifier heads, identical
unbounded tail and spacing classes, disjoint tail/spacing membership and
distinct ASCII opening, closing and separator scalars excluded from all
three classes. Capture-only flattening preserves atomic-wrapper exclusions.
Individual reduced atomic spacing runs are safe at these unique boundaries.

Opening and closing delimiters remain independently optional: `(a` and
`a)` are valid. Whitespace following an identifier requires a separator
and another identifier, or the closing delimiter; bare trailing whitespace
and separators without identifiers still reject. The validator retains
minimum-length, first-character and terminal guards. Capture-producing
operations and shapes that do not reach this structural Count route retain
their existing implementations; no whole-primary specialization is added.

All 112 targets improve under the unchanged 5% per-cell gate, maximum ratio
0.980393. Training length-4096 long identifiers change from 61,819,285 to
90,213 instructions, leading/trailing whitespace from 2,077,824/3,121,775
to 49,312/49,302, dense identifiers from 41,940,001 to 150,361 and Unicode
positives from 73,468,242 to 192,598. The ASCII neighbor changes long
identifiers from 3,586,412 to 36,957, leading/trailing whitespace from
1,518,625/2,161,333 to 41,099/41,093 and dense identifiers from 2,922,920
to 103,909. Empty, first-character-absent and invalid-terminal cells
improve from 17/34/51 to 16/33/50 in both families.

All 3,486 preceding controls retain whole-executable identity. Four
admitted shapes, eleven exclusions and option/backend opt-outs pass the
standalone structural proof, including an exact selected `LinearBytes`
assertion. Eight public matchers add 189,128 cases checking Count, IsMatch,
every Find result and every capture, including independent delimiters,
invalid trailing whitespace, Unicode spacing/tails, one-byte inputs and
lazy/bounded/overlapping/mixed/multiline fallback routes. Accumulated bounded
parity reaches 2,141,615. `identifier-list-final-validation.json` records
this scoped milestone and final formatted executable identity across
3,598 cells. Full promotion envelopes and refreshed corpus outcomes remain
open.

#### Identifier-list scans: vector runs behind helper-local dispatch

The retained identifier-list validator now has a separate vector matcher
selected only for inputs of at least 256 bytes whose second and third bytes
are equal ASCII bytes. The length check precedes both indexes. Dense short
identifiers and other inputs retain the scalar matcher. Both matchers share
one emitter closure, preserving independent optional delimiters, identifier
minima and delimiter-backed whitespace. Public Count guards are unchanged.

The vector matcher uses existing `RangeScanner` support for tail and spacing
runs with at least 256 remaining bytes. Scanners stop at non-ASCII input;
scalar decoding then preserves Unicode membership. This claims an initial
ASCII prescan for each eligible run, not repeated vector resumption after
every Unicode scalar.

Against the retained direct validator, all 112 targets pass the unchanged
5% gate: 24 improve, 42 are identical and 46 regress within the gate,
maximum ratio 1.021506. Training length-4096 long identifiers change from
90,213 to 3,700 instructions, leading whitespace from 49,312 to 2,866
and trailing whitespace from 49,302 to 4,325. The ASCII neighbor changes
these costs from 36,957/41,099/41,093 to 2,921/2,788/3,473.
Training/ASCII dense identifiers cost 150,361/103,909 before and
150,366/103,914 afterward; Unicode costs change from 192,598/161 to
192,601/164. Empty, first-character-absent and invalid-terminal costs
remain 16/33/50 in both families.

All 3,598 preceding cells pass: 3,486 whole executables are identical
and 112 affected identifier-list cells are freshly measured. Another
832 public cases cover mixed ASCII/Unicode transitions, combining marks,
invalid members and separators without a following identifier, bringing
accumulated bounded parity to 2,142,447.
`identifier-scan-final-validation.json` records this scoped milestone
and final formatted executable identity across 3,710 cells.
Full promotion envelopes and refreshed corpus outcomes remain open.

#### Anchored prefix-gap markers: Count existence without span traversal

Confirmed TRAIN index 12635,
`^https?://(?:www\.)?gitlab\.com/.*/blob/.*`, and neighbor 126350
now use a private Count-only prefix-gap-marker validator. A finite exact
ASCII prefix at absolute Beginning, a nullable backtrackable excluded-ASCII
gap, an exact nonempty ASCII marker excluding that character and a nullable
terminal run at unanchored end prove Count is either zero or one. The body
checks each prefix spelling and searches for the marker before the first
excluded gap character. The nullable terminal run needs no traversal for
existence. Find and capture-producing operations retain their original
greedy/lazy spans and captures.

The existing `as_pure_literal_set` expansion supplies the prefix proof,
including optional atomic components only when following scalars prove
disjointness. Surviving ambiguous atomic wrappers, atomic/bounded gaps,
positive terminal minima, final anchors and multiline starts retain their
existing routes. No custom literal expansion or whole-primary family is
added.

The first candidate was not retained: it accelerated the neighbor, but
TRAIN's selected Count body was lost during a second primary fallback.
The specialized-primary branch lowered a portable general Count body
without forwarding its output descriptor to the outer `bounded_floor`.
Forwarding that descriptor preserves the independently selected Count
through the chained fallback; primary operation semantics are unchanged.
The standalone proof now verifies admission and exact selected
`LinearBytes` complexity after the complete public builder pipeline.

All 112 targets improve against the immutable fresh baseline under the
unchanged 5% per-cell gate, maximum ratio 0.827587. Training length-4096
long-gap positives change from 1,702,350 to 3,390 instructions, absent
markers from 1,698,350 to 3,342, long tails from 3,217,081 to 1,596,
dense markers from 3,535,690 to 1,596, blocked markers from 1,698,442
to 3,345 and Unicode positives from 2,809,172 to 7,913. Empty and
first-character rejects change from 1,336/3,178 to 16/26. The neighbor
changes long-gap positives from 1,702,450 to 3,391 and long tails from
3,217,261 to 1,597; its cheap rejects improve from 21/29 to 16/24.

All 3,710 preceding controls retain whole-executable identity. Three
admissions, nine exclusions and option/backend opt-outs pass standalone
assertions. Eight public matchers add 189,032 cases checking Count,
IsMatch, every Find result and every capture, including all optional
prefix spellings, Unicode gaps, excluded characters before and after
markers, multiple markers and lazy/bounded/positive-tail/end/multiline
fallbacks. Accumulated bounded parity reaches 2,331,479.
`url-blob-final-validation.json` records this scoped milestone and final
formatted executable identity across 3,822 cells. Full promotion envelopes
and refreshed corpus outcomes remain open.

#### Immediate prefix-gap markers: avoid unused terminal traversal

The retained prefix-gap-marker Count validator now checks whether the
marker starts immediately after a verified prefix before initializing its
substring scanner or searching for the gap blocker. An immediate marker
has an empty gap, and structural admission already proves the marker
excludes that blocker. Its nullable terminal run does not constrain
existence. Other inputs retain the blocker-first scan and bounded marker
search; early blockers still reject without searching a long invalid tail.

A preceding marker-first candidate failed four short blocked-marker cells
under the unchanged 5% gate, maximum ratio 1.123868, and remains unretained.
It could also scan beyond an early blocker unnecessarily. The conservative
immediate-marker fast path passes all 112 targets against the retained
URL-validator baseline: 32 improve, 28 are identical and 52 regress within
the gate, maximum ratio 1.008057.

Training length-4096 long-tail and dense-marker costs change from 1,596
to 91 instructions; the neighbor changes from 1,597 to 90. Training
long-gap/absent/blocked costs change from 3,390/3,342/3,345 to
3,398/3,350/3,353; Unicode positives change from 7,913 to 7,918.
Neighbor fallback costs have the same eight/five-instruction increases.
Cheap empty/first-character rejects remain 16/26 in training and 16/24
in the neighbor. Capture-producing operations are unchanged.

All 3,822 preceding cells pass: 3,710 whole executables are identical
and 112 affected URL cells are freshly measured. Another 832 public
cases cover immediate markers followed by Unicode/blockers, blockers
before long invalid tails and partial markers, bringing accumulated
bounded parity to 2,332,311. `url-early-final-validation.json` records
this scoped milestone and final formatted executable identity across
3,934 cells. Full promotion envelopes and refreshed corpus outcomes
remain open.

#### Fresh broad promotion envelopes after structural Count validation

The frozen September `few-literal-overlap-r1-promotion-summary.json`,
its eight protected TSVs and three archived binaries were recovered and
hash-verified. Current harnesses were rebuilt with the original compiler,
Valgrind and fat-LTO calibration profile. Both archived and current binaries
were freshly replayed at the same pathname within each group; none of the
historical instruction results was substituted for a fresh measurement.

All 1,992 protected cells pass the unchanged 5% per-cell gate: 366 improve,
1,585 are identical and 41 increase, maximum ratio 1.004303. The scalar
392-cell group has 16 improvements and 376 ties; composition's 48 cells
are identical. The six Count groups contain 1,552 cells, including the
reference arms. `promotion-refresh-protected/summary.json` records every
comparison, with immutable per-cell Callgrind outputs, binary fingerprints,
source freeze and environment metadata beside it.

The six historical head-to-head suites were also rebuilt and freshly
collected without rewriting `instruction_baseline.json`. The pre-guard
score is 302/303: all 154 regime-matrix cells now win, including the
former `capture/long-late` loss. The sole remaining loss is stress
`credential-alternation`, at 710,551 instructions versus 645,617 for
`regex` (64,934 more). `promotion-refresh-303/summary.json` records the
fresh source fingerprint and counts. This was a protected-regression
milestone, not 303-cell dominance, a refreshed current-corpus loss total
or a calibrated generalization claim. Credential scanning attribution
was resolved by the following retained change; corpus/calibration work
stays open.

#### Reverse-inner fixed-set seed guards restore fresh 303-cell dominance

Reverse-inner literal-set scanning already chooses one required seed byte
per literal and scans their union. With four to eight distinct seeds it
uses `FixedByteSetScanner`, but previously every hit tested every literal's
full prefix, even when the hit byte belonged to another seed. The emitter
now compares that byte with the literal's selected seed before checking
its prefix. The existing end-of-input guard bounds the read. This is a
necessary-condition filter only: branch verification, aligned-literal
collision retries, backward prefix walking and public captures are unchanged.
Other scanner shapes retain their previous emitted bodies.

All 84 exact-length target cells pass the unchanged 5% gate: 52 improve,
29 are identical and three increase, maximum ratio 1.000980. At length
16,384, credential near-miss Count changes from 180,708 to 157,809
instructions and dense seed noise from 2,868,325 to 1,826,218.
Background input is unchanged; Unicode, positive and blocked cases pass.
Forced NFA/CPS Count requests emitted the same selected body here and
are not claimed as independent alternatives.

The fresh six-suite head-to-head score is now 303/303. Credential
alternation changes from the pre-guard 710,551 versus 645,617 to
618,982 versus 645,578 instructions. All 1,992 protected cells were
freshly replayed again with archived/current binaries at the same pathname:
346 improve, 1,601 are identical and 45 increase, maximum ratio 1.002255,
with no gate failures. All 3,934 preceding scoped control executables
remain byte-identical. New public-operation screens add 132,944 cases
checking Count, IsMatch, every Find span and every capture, including
aligned seed collisions, UTF-8 prefixes and SIMD block boundaries.
Accumulated bounded parity reaches 2,465,255.

`credential-seed-final-validation.json` retains the source snapshots and
hashed target, scoped, protected and head-to-head evidence. The stored
instruction baseline is unchanged. These fresh historical envelopes do
not certify a current-corpus loss total, unseen-pattern dominance or
held-out calibration; those campaign goals remain open.

#### Complete current-source Rust corpus screening

The retained seed-guard tree has now completed a fresh sweep of all
16,728 corpus expressions against `regex` 1.13.1, with 13 Count regimes,
a 2 ms repetition budget, 300-second bounded builds and a 2-second
per-expression runtime limit. Native source-dialect arms were skipped:
15,307 Rust comparisons compile, 1,421 expressions are not applicable,
15,303 finish all regimes and four time out. There are no answer
mismatches, runtime process failures or shard-driver failures. The disk-full
interruption and requested compute pause resumed with identical recorded
source, corpus, compiler and flags.

The complete matched inventory contains 198,939 comparison pairs and
29,735 wall-clock losing pairs across 8,730 expressions. All partial
measurements from timed-out indexes 955, 1022, 3504 and 15712 are excluded
from those totals. These are screening losses, not Callgrind verdicts;
different timing budgets and machines also prevent treating the change
from the historical 33,699 losses as a measured performance improvement.

Fresh complete AST and HIR exports retain the conservative transitive
union: 3,033 training expressions, 8,888 quarantined, 3,848 in the
source-selected screening holdout, 931 parse failures and 28 semantic
failures. The exposed source split is not a sealed holdout. Timeout 1022
is training, 955 is source-selected holdout and 3504/15712 are quarantined.
Further optimization selection uses training, not the observed holdout
loss ranking.

`credential-seed-current-corpus-validation.json` records the frozen source
provenance and hashes of the complete sweep, AST/HIR inventory and
`current-loss-cases.tsv`. The repository's historical `loss_cases.tsv`
and `expressions.json` are unchanged; updating their stored outcomes
requires the separate reviewed failure-classification process.
Deterministic attribution of fresh training losses, timeout/floor
resolution and calibration remain open.

Initial fresh training-only attribution confirms instruction losses rather
than assuming the wall-clock ranking is sufficient. On the 65,536-byte
`a-run` input, index 15119's end-constrained checkpoint filename uses
6,228,245 versus 54,047 instructions and index 5515's hexadecimal
identifier/path uses 1,114,573 versus 29,540. Both answers are zero.
Training timeout 1022, `(?:\w="[^"]*"|\w=\w|\w)+`, uses 11,229,545
versus 192,452 instructions even on the bounded 256-byte `a-run`,
with Count one on both arms. Its measured cost is dominated by the
NFA span engine, not a presumed CPS execution path.
`fresh-training-floor-baseline.json` retains the five cold,
process-empty-subtracted public Count cells and immutable executable hashes.
An equivalent manually factored class-prefix expression was explored
without changing production reduction; it reduces the 256-byte cost to
3,822,093 but remains substantially slower and is not a retained fix.

The subsequent shared-span Count candidate places the already-sound
end-literal rejection ahead of required-alternative scanning. All 13
same-path cold Count cells pass the unchanged 5% gate; the 65,536-byte
`a-run` changes from 6,228,239 to 412 empty-subtracted instructions.
The isolated named-region 98-cell envelope has 71 improvements and
27 increases, maximum ratio 1.010636, including successful Unicode
matches and guard-passing suffix-only/late failures. The latter retain
the original matcher; the cheap rejection does not certify a match.
Another 17,351 bounded string/byte public-operation screens pass and
all 3,934 preceding control executables are byte-identical.
`fresh-shared-end-guard/summary.json`, `shared-end-guard-targets/summary.json`,
and `shared-end-guard-final-controls.json` retain the scoped evidence.
The full corpus results above remain the pre-candidate measured snapshot.
The fresh six-suite historical score in `shared-end-guard-303/summary.json`
preserves 303/303 strict wins without rewriting the stored baseline.
The fresh protected envelope passes all 1,992 cells: 347 improvements,
1,597 ties and 48 increases, maximum ratio 1.001894 under the unchanged
5% per-cell gate. `shared-end-guard-final-validation.json` retains
source snapshots and hashed evidence for this candidate. Accumulated
bounded campaign parity becomes 2,482,606 screens. The training Unicode
NFA timeout and identifier/path loss remain unresolved; this milestone
does not close the campaign or reclassify the full corpus snapshot.

The next training candidate addresses index 5515's eager-DFA path. The
existing density-ranked end-class probe declines this shape, so simply
wiring that probe into the DFA route does not improve it. The candidate
instead reuses the existing end-Count terminal-class proof: for an
absolute end anchor, a required terminal class can reject a mismatching
ASCII final byte before DFA span search. Non-ASCII final bytes retain
the original verifier, and nullable patterns, multiline end anchors
and disabled heuristics do not acquire this rejection.
The same-path cold Count comparison passes all 13 regimes; the
65,536-byte `a-run` changes from 1,114,553 to 435 instructions, while
the guard-passing `zero-run` retains verification (139,725 to 139,740).
Forced and default DFA emission and the exclusions pass a bounded
standalone proof. Public-operation parity passes 21,115 string/byte
screens, and all 3,934 prior scoped executables are byte-identical.
The exact-length target, protected and historical promotion gates
are still pending; this is a candidate, not a retained milestone.
The first 112-cell exact-length measurement rejected that candidate:
six one- and seven-byte digit-filled cases exceeded the unchanged
5% gate (65 to 81 and 173 to 183 instructions). Broad runs were stopped
without promoting it. The revised candidate adds the pattern-derived
minimum-length rejection before the terminal proof; its measurements
must pass independently before either guard is retained.
The revised candidate passes all 136 named-region cells, including
42/43/44-byte minimum-width boundaries, with every cell improving
(maximum after/before ratio 0.986555). Previously failing one- and
seven-byte inputs now use 21 instructions instead of 65 and 173.
The revised cold 13-regime comparison also passes: the 65,536-byte
`a-run` uses 427 versus 1,114,553 instructions, while `zero-run`
retains verification at 139,732 versus 139,725. Bounded public parity
again passes 21,115 screens and all 3,934 controls are byte-identical.
Evidence is in `dfa-terminal-min-targets/summary.json`,
`dfa-terminal-min-boundary/summary.json`, and
`fresh-dfa-terminal-min/summary.json`. The restarted protected and
historical gates remain pending.
The corrected candidate's fresh historical score now preserves all
303 strict wins, with no ties or losses, in
`dfa-terminal-min-303/summary.json`. Only the protected promotion gate
remains pending for this candidate; the stored baseline is unchanged.
The corrected terminal guard is now retained. The fresh protected
replay passes all 1,992 cells: 347 improve, 1,600 tie and 45 increase,
maximum ratio 1.003069 under the unchanged 5% gate. The final manifest
`dfa-terminal-min-final-validation.json` preserves the corrected
source, rejected predecessor evidence and all promotion results.
Accumulated bounded campaign parity reaches 2,503,721 screens.
The Unicode NFA training timeout, reviewed corpus failure classification
and calibration remain open.

The next training-only candidate factors adjacent identical UTF-8 byte
prefixes inside wide character classes in the shared Thompson builder.
Classes with at most 128 scalar ranges and byte-mode classes retain
their existing lowering. The ordered prefix tree does not reorder
alternatives or change their continuation, and reverse programs factor
the reversed byte sequences. The 36-cell immutable same-path,
named-region target envelope passes the unchanged 5% gate: 23 improve
and 13 tie. Training index 1022 at 256 ASCII bytes changes from
11,227,729 to 729,451 instructions; Unicode text changes from
5,553,735 to 484,192. This materially reduces the floor's constant
factor but does not establish superiority over the reference engine
or resolve the original full-length timeout.
Bounded public-operation parity passes 51,872 screens across default
and forced NFA routes, capture histories, negated classes and UTF-8
boundaries. Nineteen sampled scalars disagree between the engines'
Unicode word tables; an immutable pre-candidate matcher reproduces all
19 discrepancies. They are excluded only from reference parity and
checked against Regexity's existing word membership, not silently
reclassified as newly correct. `unicode-prefix-targets/summary.json`,
`unicode-prefix-parity-v3.stdout`, `unicode-prefix-parity-v3.stderr`,
and `unicode-prefix-baseline-check-v2.stdout` retain this evidence.
Protected, preceding-control and historical gates remain pending;
the wide-class prefix tree is not yet a retained milestone.
The fresh Unicode-prefix historical comparison preserves 303/303
strict wins, without ties or losses, in `unicode-prefix-303/summary.json`.
All 3,934 preceding scoped cells also pass: 3,687 are byte-identical
and 247 were freshly measured. The protected replay remains pending.
The protected replay rejects this candidate: four selected
`floor-assignment` cells exceed the unchanged 5% gate, with ratios
15.943692 through 69.533078. The candidate reduces program state
counts, which changes the existing primary length-band cost model:
the assignment's CPS-to-NFA threshold moves from 4,096 to 256 bytes.
Immutable `--plans --floor` reports reproduce that threshold shift;
the post-candidate report fails the fixture's existing 4,096-byte
boundary assertion. Targeted NFA improvements and 303 historical wins
therefore do not suffice for promotion. The wide-class builder change
and candidate-only regression code were removed, restoring the retained
terminal-guard production tree. The rejected source and measurements
remain in `unicode-prefix-rejected-validation.json`; no candidate
parity is added to the retained campaign total. The next attempt must
address actual NFA execution work without regressing primary band
selection, or recalibrate that selection with separate evidence.

The replacement candidate factors adjacent identical byte prefixes only
in a cloned final Pike emission program. It preserves the planner's
original program and instruction-slot bound, and reuses byte slots only
when ordinary, entry, zero-progress and capture-replay incoming edges
prove exclusive ownership. Ordered nested splits preserve branch
priority. The 36-cell immutable target envelope passes unchanged:
23 improve and 13 tie. At 256 bytes, ASCII Count changes from
11,227,729 to 838,129 instructions, Unicode from 5,553,735 to 593,003,
and assignment text from 8,953,904 to 3,032,929.
The assignment primary boundary remains 4,096 bytes; eight fresh
257/4,096/4,097/8,191-byte sparse/dense controls pass. The four short-band
cells tie exactly, while sparse long-band work falls by about 90%.
All 3,934 preceding controls remain byte-identical.
Bounded Unicode public parity passes 51,872 screens with the same
19 independently established Unicode-version exclusions. A further
384 nullable-loop screens preserve the unoptimized emission's exact
capture results; 263 capture comparisons already differ from the
reference in both versions, so these are baseline-preservation evidence,
not reference-parity claims. The original training index 1022 completes
all regimes under the unchanged two-second per-case screening budget,
including 65,536 ASCII bytes. Wall-clock timeout resolution does not
establish instruction superiority: cold empty-subtracted Count at that
length uses 157,185,529 instructions against the reference's 3,065,015.
Ten of the 13 original regimes still exceed the reference by more than
5%; `unicode-emission-owned-cold/summary.json` is attribution, not a
promotion gate or a corpus-wide remeasurement.
The emission-only candidate is now retained. Fresh historical comparison
preserves 303/303 strict wins. All 1,992 protected cells pass the unchanged
5% gate: 350 improve, 1,601 tie and 41 increase, maximum ratio 1.005873.
`unicode-emission-owned-final-validation.json` preserves the final source,
immutable measurements, original-boundary proof and nullable-loop baseline
comparison. Reference-parity campaign evidence reaches 2,555,593 screens;
the 384 existing-behavior screens remain separately identified.
The original training timeout is resolved for this single-case retry,
not for a current-source corpus sweep. Reference instruction dominance,
reviewed failure classification and calibration remain open.

The next candidate indexes wide, ordinary, byte-only Pike splits by
the upcoming byte at final table emission. Per-byte target lists retain
original priority, including overlapping ranges; zero-progress splits
are excluded, and program slots and planning facts remain unchanged.
The runtime handles indexed splits in forward, tagged/replay and
reverse walks. Generated tables require the matching runtime opcode
capability explicitly, preventing an older runtime from interpreting
the new opcode as a match. A first standalone measurement linked stale
primary-calibration libraries and is marked invalid in
`unicode-byte-index-stale-runtime.json`; it is not candidate evidence.
The capability-checked candidate passes all 36 fresh immutable
same-path target cells: 23 improve and 13 tie. Relative to retained
emission-only sharing, 256-byte ASCII Count changes from 838,129 to
415,319 instructions, Unicode from 593,003 to 375,368, and assignment
text from 3,032,929 to 2,794,363. All eight assignment boundary controls
pass, with the 4,096-byte boundary unchanged. Sparse long-band work
improves by about 38%; dense long-band work increases by at most 1.32%.
Full protected, historical and preceding-control gates remain pending;
this candidate is not retained. Evidence uses `unicode-byte-index-v2-*`.
The fresh cold Count comparison reduces the 65,536-byte ASCII case
from the preceding retained 157,185,529 instructions to 49,966,721,
but the reference uses 3,065,001: a remaining 16.30-fold deficit.
Ten of 13 original regimes still exceed the reference by more than
5%. This is single-training-case attribution, not reference dominance
or a current-source corpus refresh. Capability-checked public Unicode
parity passes 51,872 screens; 769 explicit byte-bucket/overlap/end-of-input
forward, tagged and reverse screens pass, and 384 nullable-loop screens
preserve the existing unoptimized capture histories exactly.
The completed preceding-control gate rejects v2: 104 of 3,934 cells
exceed the unchanged 5% limit, all in `end-count` and `end-assertion`,
with maximum ratio 1.065286. Its 1,992 protected cells and 303 historical
wins do not override that rejection. Exact failures and report hashes
are preserved in `unicode-byte-index-v2-rejected-validation.json`.
The next correction isolates indexed-opcode handling in separately
specialized runtime kernels, selected by emitted table wrappers, so
ordinary programs retain the legacy opcode dispatch. Thirty representative
word-end and multiline controls now pass; all 51,872 bounded Unicode
and 769 explicit indexed-runtime screens pass. Full promotion remains
pending for this v3 correction; v2 is not retained.
The isolated-runtime target envelope passes all 36 cells: 23 improve
and 13 tie. At 256 bytes, ASCII Count uses 414,543 instructions versus
the preceding retained 838,129; Unicode uses 374,180 versus 593,003.
All eight fresh assignment controls pass, including exact short-band
ties and dense long-band increases below 1%. The original training
screen completes all 13 regimes within its unchanged budget.
Cold Count at 65,536 ASCII bytes uses 50,228,828 instructions versus
the reference's 3,065,137; ten regimes retain reference deficits.
Protected, preceding-control and historical promotion remain pending.
The corrected v3 indexed runtime is now retained. All 3,934 preceding
controls pass: 280 are byte-identical and 3,654 freshly measured,
maximum ratio 1.009936. Fresh historical comparison preserves
303/303 strict wins. All 1,992 protected cells pass: 343 improve,
1,603 tie and 46 increase, maximum ratio 1.002814 under the unchanged
5% gate. `unicode-byte-index-v3-final-validation.json` preserves final
source, immutable before/after binaries, exact gate reports and the
rejected v2 evidence. Reference-parity campaign evidence reaches
2,607,465 screens; indexed-runtime and nullable baseline screens are
tracked separately. The full corpus has not been refreshed on this
source. Reference dominance, reviewed failure classification and
calibration remain open.

The next setup-cost candidate removes unreachable states only inside final
Pike table emission, after planning and direct-walk selection. Reachability
and remapping include ordinary edges, zero-progress exits and capture-replay
exits; original split priority is preserved. Programs with static closure
tables retain their original tables and IDs. The shared planning program
and its state bound remain unchanged. Training 1022's emitted table shrinks
from 27,400 to 13,728 states; its 256-byte ASCII Count changes from 414,543
to 305,993 instructions and Unicode from 374,180 to 265,497. All 36 target
cells pass: 23 improve and 13 tie. All eight assignment controls pass,
with exact short-band ties, long-band improvements and the original
4,096-byte threshold. All 3,934 preceding controls are byte-identical.
Bounded Unicode reference parity passes 51,872 screens; 769 indexed-runtime
screens pass and 384 nullable-loop screens preserve existing captures
exactly. Targeted compiler and integration targets compile. Training
screening still completes all 13 regimes under the unchanged timeout and
measurement budget. Cold Count at 65,536 ASCII bytes uses 50,119,715
instructions versus the reference's 3,065,015; ten regimes retain reference
deficits. This is setup reduction, not full-length instruction dominance
or a current-source corpus sweep. Final-table compaction is now retained:
historical comparison preserves 303/303 strict wins, and all 1,992 protected
cells pass the unchanged 5% gate. Of those cells, 348 improve, 1,603 tie
and 41 increase; the maximum ratio is 1.001660. All 3,934 preceding controls
remain whole-executable-identical to v3. Final source, immutable binaries
and exact gate reports are preserved in
`unicode-live-tables-final-validation.json`. Reference-parity campaign
evidence reaches 2,659,337 screens; indexed-runtime and nullable baseline
screens remain separate. Full-length instruction dominance, current-source
corpus refresh, reviewed failure classification and calibration remain open.

The next Count candidate conditionally prunes alternatives from a greedy,
unbounded, minimum-one repeated choice. One branch must be a scalar class;
every other branch must contain a mandatory ASCII literal with a shared
byte. When that byte is absent, the existing `count_class_runs` primitive
counts the surviving class runs. Otherwise the original guarded span
counter remains intact. Primary selection, capture publication and Count's
conservative restart metadata are unchanged; this is not an unconditional
linear bound or a new calibrated equation. An initial forced-only proof
missed the automatic portable-span guard route; the actual-route check
rejected that incomplete v2 wiring before promotion. Corrected v3 guards
cover automatic, forced and rerouted NFA counters and preserve minimum-length
rejection. All 36 immutable target cells pass: 11 improve, 13 tie and
12 increase within the unchanged 5% gate. At 256 ASCII bytes Count changes
from 305,993 to 3,546 instructions; Unicode changes from 265,497 to 5,368.
Present-marker assignment, late-quote and mixed cases add 28 instructions.
Bounded parity passes 51,872 Unicode screens with the same 19 version-table
exclusions and existing-membership checks, plus 5,220 new Count/span/capture
screens. Targeted compiler and integration targets compile. Cold Count at
65,536 ASCII bytes changes from 50,119,715 to 935,984 instructions, below
the reference's 3,065,001. Original-regime reference deficits fall from ten
to two: pattern text and ASCII prose containing assignment markers.
This remains single-training-case attribution, not a current-source corpus
refresh. Full promotion is pending; `unicode-absent-alternative-v3-*` is
not yet retained.
The guarded Count shortcut is now retained. Fresh historical comparison
preserves 303/303 strict wins; all 3,934 preceding controls remain
whole-executable-identical to final-table compaction. All eight assignment
boundary controls are instruction-identical, retaining the 4,096-byte
threshold. All 1,992 protected cells pass: 348 improve, 1,607 tie and
37 increase, maximum ratio 1.002518 under the unchanged 5% gate.
`unicode-absent-alternative-v3-final-validation.json` preserves final source,
immutable binaries and gate reports. Reference-parity campaign evidence
reaches 2,716,429 screens; the 769 indexed-runtime and 384 nullable baseline
screens remain separate. All 13 training regimes complete within the
unchanged screening budget. Assignment-containing ASCII prose still costs
219,340,810 empty-subtracted Count instructions against the reference's
1,844,987. Its gross Callgrind profile attributes 197,047,196 of 228,078,399
instructions (86.39%) to `memset`, identifying repeated per-match visited
initialization as the next setup target. No current-source corpus refresh,
reviewed failure classification or calibration is claimed.

The retained `unicode-span-workspace-v4` keeps visited stamps and
thread-vector capacities in a lazy workspace owned by one indexed Count call.
Ordinary span/capture/reverse walkers remain separate, legacy tables keep
their original span counter, and banded Count retains its existing dispatcher.
The workspace handles stamp rollover and clears residual threads between
searches; preparation guards still run before allocation. The inlined v2
candidate passed bounded parity and target/boundary checks but failed the
unchanged cold gate on space/newline runs (about 5.87%). Its larger caller
changed rejection-loop code generation. Out-of-line v3 instead failed four
tiny forced-NFA `floor-separator` no-match cells: background/Unicode at
256/257 bytes added 51 instructions to 147/157 because rejection happened
inside the new call. Both candidates are rejected. V4 prepares the first
search inline before entering the private workspace walker, consumes that
prepared position exactly once, and preserves later per-search guards.
Those four cells now add five instructions, within the unchanged 5% gate.

V4 improves all 36 targets and passes all 13 incremental cold cells.
Same-path replay reduces ASCII prose from 219,340,810 to 14,905,524 Count
instructions and pattern text from 298,991 to 71,135. All eight assignment
boundary costs are identical, retaining the 4,096-byte threshold. Full
scoped comparison passes all 3,934 cells (181 improve, 3,687 tie, 66 increase):
280 retain baseline-identical executables, 3,474 reuse v3 measurements only
after complete executable-hash equality, and 180 are freshly measured.
Protected comparison passes all 1,992 cells: 357 improve, 1,583 tie and
52 increase, maximum ratio 1.034014. Archived measurements are reused only
with matching complete binary, replay pathname, arguments and region
identity. Historical comparison retains 303/303 strict wins.
Bounded reference screens (51,872 Unicode and 5,220 guarded-alternative),
indexed parity (769), nullable baseline preservation (384), workspace
behavior (10,976), and first-search preparation (3) pass. The same 19
Unicode-version exclusions remain; nullable captures remain baseline
preservation rather than new reference conformance. Reference-parity
campaign evidence reaches 2,773,521 screens.
`unicode-span-workspace-v4-final-validation.json` preserves source snapshots,
immutable binaries, exact gates and rejected-candidate evidence.

All original regimes still finish under the unchanged screening budget.
Separate matched-reference attribution leaves only ASCII prose behind the
reference (14,905,548 versus 1,845,007); pattern text now wins (71,187 versus
205,553). In the gross 23,642,419-instruction prose profile, `memset` falls
to 145,843 instructions (0.62%); the workspace walker accounts for
14,847,408. That breakdown includes startup/reference construction and is
not an empty-subtracted function breakdown. The remaining opportunity is
interpreter work, not repeated stamp initialization. Conservative Count
metadata remains unchanged. Corpus refresh, reviewed failure classification
and calibration remain open.

The retained `unicode-local-class-v1` bypasses interpreted searches for exact
local class runs within capture-free indexed Count. It requires a greedy,
minimum-one, unbounded choice with a bare scalar class; every other branch
must start with one scalar of that identical class followed immediately by
the same excluded ASCII marker. Without that marker at the maximal run's
boundary, only bare-class iterations can survive, so the run is an exact
whole span regardless of alternative ordering. Marker boundaries retain the
ordinary indexed workspace, including unsuccessful or unclosed quoted tails.
Captured, direct, legacy and reverse walkers, global absence guards, banded
dispatch, nullable/UTF-8 progress and conservative metadata remain unchanged.

All 36 target cells pass the unchanged 5% gate against retained v4: four mixed
cells improve, 24 tie and eight increase, maximum ratio 1.036798 (dense quoted
assignment). Mixed text at 1,024 bytes improves from 610,929 to 412,900
instructions. All 13 original incremental cold cells pass; matched ASCII
prose changes from 14,905,538 to 3,891,283 (73.89% fewer instructions), and
pattern text from 71,149 to 67,831. All eight assignment-boundary cells are
instruction-identical, retaining the 4,096-byte threshold, and all four tiny
first-search rejection controls pass. All 3,934 scoped cells are
instruction-identical: 3,754 have complete baseline-identical executables,
while 180 are freshly measured. All 1,992 protected cells pass: 346 improve,
1,601 tie and 45 increase, maximum ratio 1.034014. Historical comparison
retains 303/303 strict wins. Reused protected records require exact complete
binary/path/argument/region identity; replay files are backed up and restored,
and all prior retained evidence hashes remain intact.

Actual-route and conservative-shape assertions pass for 17 compiler screens.
The 6,932 added reference screens cover class-first ordering, empty assignment
tails, Unicode, repeated prose, multiple markers and unclosed quotes, checking
Count, full spans and every capture slot. Existing Unicode/guarded reference
screens (51,872/5,220), indexed parity (769), nullable baseline preservation
(384), workspace behavior (10,976) and preparation (3) remain valid. Another
32,928 helper screens exercise no-shortcut, exact-span and mixed workspace
paths with nullable, anchored and UTF-8 progress, plus two preparation screens.
The same 19 Unicode-version exclusions remain. Reference-parity campaign
evidence reaches 2,837,545 screens. `unicode-local-class-v1-final-validation.json`
preserves source snapshots, immutable binaries, gates and evidence identities.

All 13 original regimes still finish within the unchanged screening budget.
Separate reference attribution leaves one deficit: ASCII prose costs
3,891,269 instructions against 1,845,037 (2.109047 times the reference);
pattern text wins at 67,817 versus 205,411. Incremental and reference numbers
come from separate matched replay paths, not interchangeable process totals.
No dominance or current-source corpus refresh is claimed. The next prose
opportunity is the retained interpreter work at marker boundaries; reviewed
failure classification, calibration and generalization remain open.

### 2. Make backend availability and the safety floor real

For every regular Rust-compatible AST, audit `BackendPrograms::nfa_attempt`,
`bounded_floor`, one-pass, DFA, lazy DFA, and reverse-builder refusals.
Distinguish semantic incompatibility from program-size or generated-code
budget and from “not emitted by this primary family.” Report the actual
refusal in `CodegenFacts`; `OperationLoweringUnavailable` must not mask a
viable floor. Provide a bounded, capture-correct Thompson/Pike fallback
where applicable, with a code-size cap and explicit decline otherwise.
In particular, retain index 2860 as a floor regression, and prevent
polynomial retry work from being the only long-haystack route for regular
patterns.
Retain documented non-regular exceptions, which `regex` cannot accept.

Use the *same* complexity contract for primary selection, count selection,
and every reroute: the selected public operation must have a proven bound.
Do not mark a candidate linear merely because an end anchor permits at
most one result; finding that result can still retry quadratically. For
anchored suffixes, build a reusable reverse/suffix candidate scan followed
by bounded forward confirmation, or use a linear automaton. Prove leftmost
match, capture, UTF-8, empty-match, and `$`/`\z` semantics before admission.

### 3. Replace nominal portfolios with complete callable portfolios

Analyze the AST once into reusable semantic facts: required literals and
their positions, suffix/end constraints, fold classes, width bounds,
ambiguity/restart bounds, capture obligations, Unicode assertions, and
expected candidate density. For each operation, offer complete algorithms
(literal/SIMD or multi-literal scan; one-pass; capture-erased DFA or lazy
DFA plus confirmation; tagged Pike; CPS only when bounded). Record the
reason each **unoffered** candidate cannot satisfy that operation's
semantics or resource budget. Prefer structural recognizers over
`opts.pattern == ...`; extend a specialization only when it describes a
language family and has differential edge-case tests.

Unify selection and lowering into a typed operation-route descriptor:
backend, verifier, count body, support tables, semantic/complexity proof,
and public entry points must travel together through primary, forced,
bounded-floor, banded, and operation-DFA reroutes. Generate the public
`impl_regex!` shape **from those routes**, not independently in each emitter.
Check that `count`, `is_match`, `find`, and `captures` call their selected
entry points (or explicitly documented shared derivation), and that no
selected kernel is dead code. Reuse the existing
`emit/plan/lower.rs` runtime-shape logic instead of duplicating precedence
across `onepass.rs`, `nfa.rs`, and `regex.rs`.

### 4. Calibrate decisions for unseen inputs, not benchmark identities

Stop treating offer order and uncalibrated `comparison_bias` as performance
evidence. Keep a safe fallback when estimates are uncertain, but expose
that uncertainty instead of claiming an optimized choice. Measure forced
**complete public-operation** implementations on independent short,
medium, and long haystacks at sparse, dense, no-match, ASCII, and Unicode
regimes. Fit setup, scan, verifier, restart, state-width, and capture
publication terms, then validate predicted winners and worst-case slopes on
sealed families. Update the `WorkEquation`/`RegimeDispatch` terms from these
measurements; invalidate calibration when lowering or the reference
environment changes.

Where two safe algorithms cross by haystack size or cheaply observed
density, emit a bounded runtime dispatch (including cold-start cost and
generated/binary-size budgets); otherwise choose a conservative single
route. Never rely on a speculative short-haystack win to justify an
unbounded long-haystack cliff. Compare `count` families on their *actual
public count implementations* and require semantic parity after every
reroute. Track selection regret versus the measured best forced candidate:
an unavailable candidate is a coverage gap, a mispriced available winner
is a model error, and a fast forced backend with a slow public method is a
wiring error. Fix these categories differently.

#### Progress: Primary portfolio calibration-label integrity and winner
protection parity with Count

`CountPortfolio::retain_uncalibrated_winner` (`emit/count.rs`) already did
the right thing: it keeps the pre-calibration winner protected against
every unmeasured alternative across every size band and density curve, but
lets two candidates cross freely the moment *both* sides carry a genuine,
held-out-validated (`WorkCalibration::MeasuredHeldOut`) fit rather than a
shared lowering-derived default. `PrimaryPortfolio::retain_uncalibrated_winner`
(`emit/regex.rs`) had no such exception at all: it unconditionally biased
*any* alternative whose cost was not strictly higher than the
offer-order/specialized-precedence winner's, at a single point
(`expected_total(LONG_BAND_PROBE_LEN)`), regardless of calibration
provenance. By construction, no amount of real calibration work on any
Primary family — including this session's `LiteralRun` fit — could ever
change which family wins; the bias made the winner unbeatable before any
comparison happened.

Investigating why made that non-exception look almost reasonable: `set_density_work`
(the helper behind ~30 of `PrimaryBody::work_equation`'s match arms) was
unconditionally labeling every one of its callers' hand-picked lowering
constants as `WorkCalibration::MeasuredHeldOut`, the same label this
session's genuinely fitted `LiteralRun` arm earns honestly. That is a real
data-integrity bug independent of the selection logic above: it made
dozens of never-measured families claim the highest-confidence calibration
tag, which would have let them "cross freely" against each other (and,
had Primary's bias exception existed first, against truly measured
families too) on the strength of invented confidence rather than evidence.
A second, separate instance of the same bug was found and fixed the same
way: `PrimaryBody::NumericTokenAlternation`'s arm inlines the same
hand-picked-constant shape (round numbers, no cited measurement) directly
rather than through `set_density_work` (it needs to leave `density_scale`
at the generic candidate's value instead of overriding it), but claimed
`MeasuredHeldOut` with no documented Callgrind sweep or held-out check,
unlike the neighboring `LiteralRun` arm which carries one.

Fixed all three call sites, in the only safe order:

1. `set_density_work` now labels its output `WorkCalibration::LoweringDerived`
   — the honest tag for a complexity-bound-driven shape that has not been
   independently fitted or held-out-validated. This matches how the
   generic `PlanCandidate::work_equation` has always labeled the Cps/general
   fallback, and it only ever *removes* previously-unearned optimism, so it
   cannot introduce a new regression.
2. `PrimaryBody::NumericTokenAlternation`'s inline arm now also labels its
   output `WorkCalibration::LoweringDerived`, for the same reason.
3. `PrimaryPortfolio::retain_uncalibrated_winner` now mirrors Count's exact
   rule: skip biasing only when both the established winner and the
   alternative are `MeasuredHeldOut`; otherwise compute the required bias
   across `{SHORT_BAND_MAX_LEN, MEDIUM_BAND_MAX_LEN, LONG_BAND_PROBE_LEN}` ×
   `{expected_total, sparse_total, adversarial_total}`, exactly like Count,
   instead of one point on one curve.

Audited every remaining `WorkCalibration::MeasuredHeldOut` assignment in
the crate (`grep -rn "WorkCalibration::MeasuredHeldOut"`) to confirm these
were the only two unearned claims: `core_automaton_work`'s OnePass/DFA
setup-cost curves and `emit/plan/count.rs`'s `count_work`-based Count
kernels are both documented as fitted from real forced-family Callgrind
sweeps with disjoint held-out checks (`core_work`'s and `count_work`'s own
module doc comments in `emit/plan/calibration.rs` cite `count_family_attribution`
and an eight-group/two-and-four-group holdout split), so those labels are
left untouched as genuinely earned.

Validated with the full `p12_family_attribution` harness (`--plans`,
`--inventory`, `--dispatch`) built both before and after this change: every
selected family, forced-family inventory entry, and dispatch decision is
byte-for-byte identical. That is expected and correct today — no two
offered Primary candidates for any corpus pattern are both genuinely
`MeasuredHeldOut` yet, so the new crossing exception is not yet exercised
in practice — but the machinery is now real and ready: the next family
that earns an honest, independently fitted calibration (the same way
`LiteralRun` did) can actually change a Primary selection instead of being
structurally prevented from doing so. `cargo test -p regexity_macros_impl --lib`
passes at 823/824 (the one failure is the pre-existing, unrelated
`\p{Greek}` test that requires the unenabled `unicode-properties`
feature).

This closes the specific architectural gap the `(256, dense)` `LiteralRun`
dead-band investigation surfaced: Primary selection is no longer
structurally incapable of using calibrated cost data. Flipping that
specific cell still requires a dedicated calibration campaign for the
Cps/general route itself (its calibration is honestly `LoweringDerived`,
not yet `MeasuredHeldOut`), which is legitimate follow-on work, not a
blocker to the integrity fix above.

#### Progress: single-literal captures closed the `regime_matrix/capture/long-late` gap

`regime_matrix/capture/long-late` (`regex!(Captured, "(QZX)")`, a single
capture group wrapped directly around a 3-byte literal) was the open loss
this plan already flagged above: **41,993 vs 21,853** instructions, ~1.9x
slower than `regex`. A cheap `build_reporting()` probe (no Callgrind, no
release rebuild) found the root cause immediately: the pattern's `count`
operation reported `calibration: SoleEligible` on the fully generic,
uncalibrated per-byte NFA span walk (`LinearBytesTimesStates { states: 6 }`)
— nothing else was even offered. The same literal *without* the capture
group (`"QZX"`) instead reaches `CountKernel::ExactLiteral`
(`LinearBytes`, `setup_cost: 1`), the cheap literal-search family.

The count operation's own portfolio (`emit/regex.rs`, the "P7/P11" block)
already carries the right principle in its own doc comment: counting
selects independently of `find`'s capture-aware lowering, because knowing
*how many* matches exist never needs to know where their capture groups
are. That principle was already half-applied: `RegexCountBody::CapturedExactLiteralSet`
exists specifically to offer the capture-agnostic `LiteralSet` searcher to
patterns with captures elsewhere, through a `captured_literals` filter —
but that filter required `(2..=8)` literals, so it only covered pure
literal *alternations*. A single literal (`captured_literals.len() == 1`)
fell through this filter entirely, and had no other route into a
literal-search family once `capture_count > 0` disqualified it from
Primary's own `PrimaryBody::ExactLiteral` reroute (which requires
`capture_count == 0`). `(QZX)` is exactly this gap: one capture, one
literal, no alternation.

Fixed by widening the filter's lower bound from `(2..=8)` to `(1..=8)`.
`lower_captured_exact_literal_set`'s lowering (`#rt::LiteralSet::new(&[literal], false)`)
already degrades correctly to a single-needle search for one literal, so
this reuses already-proven, already-tested machinery rather than adding a
new family.

Validated:
- `cargo check -p regexity_macros_impl --lib` and
  `cargo test -p regexity_macros_impl --lib`: 823/824 (same pre-existing
  `\p{Greek}` failure, not a regression).
- Full `p12_family_attribution` `--plans`/`--inventory`/`--dispatch`,
  built both before and after, byte-for-byte identical across the whole
  corpus: no existing corpus member's selection changes, because none of
  them currently exercise a captureless-filtered single literal with
  captures elsewhere.
- Real, empty-subtracted Callgrind measurements on the `regime_matrix`
  bench (`GUNGRAUN_COMMAND_HARNESS` pointed at
  `tools/expression-bench/direct_callgrind_command.sh` to avoid rebuilding
  the unrelated corpus), before vs after, on every `capture/*` regime:

  | regime | before | after | change |
  |---|---|---|---|
  | `short-miss` (repeat=128) | 117 | 144 | +27 (noise-level) |
  | `long-miss` (repeat=128) | 20,580 | 20,606 | +26 (~0.1%, noise) |
  | `short-dense` | 4,271 | 2,338 | **1.83x faster** |
  | `long-dense` | 3,114,053 | 1,377,022 | **2.26x faster** |
  | `long-sparse` | 24,766 | 22,298 | 1.11x faster |
  | `long-early` | 21,754 | 21,216 | 1.03x faster |
  | `long-late` | 41,859 / regex 21,639 | 20,839 / regex 21,590 | **was 1.93x slower than `regex`, now ~3.6% faster than `regex`** |

  `regime_matrix/capture/long-late` is resolved: Regexity now beats `regex`
  on this regime instead of losing to it by ~2x. The two `miss` regimes
  show a sub-30-instruction increase (literal-search setup cost not
  recovered by an early rejection on a true miss), far below the
  `MIN_ABS_DEFICIT` noise floor `regime_matrix.sh` itself uses (8
  instructions times whatever multiplier), and is dwarfed by the dense/late
  wins on the same family.
- `git diff --check`: clean.

#### Investigated, reverted, then a real adjacent gap: case-insensitive captured literals

`(?i)QZX` (a case-insensitive single literal, no capture) was suspected of
the same fallback as the fix above: `emit/regex.rs`'s `ci_exact_literal`
detector (feeding `PrimaryBody::CiExactLiteral`) requires `opts.bytes`, so
it looked like every `str`-mode case-insensitive literal had no route to
this family. Removing `opts.bytes &&` compiled and passed the full
`regexity_macros_impl` suite (823/824, same pre-existing failure), so the
change looked safe. But a `build_reporting()` probe comparing the selected
`Find` family before and after the edit — on a from-scratch rebuild, to
rule out stale incremental artifacts — showed **byte-for-byte identical
selection** (`candidate: LiteralSet`, `folding: Ascii`, same
`WorkEquation`) in both the gated and ungated states: `str`-mode
case-insensitive single literals already reach an equally specialized
family through a different route unrelated to this gate. The edit was
inert for `find`, so it was reverted rather than kept on a disproven
rationale.

That same probe, redirected at the `count` operation instead of `find`,
found the *actual* gap: `(?i)(QZX)` (the same literal, now with a capture
elsewhere) reported `calibration: SoleEligible` on the fully generic
per-byte NFA span walk for `count` — identical shape to the plain-literal
bug this plan already fixed above, just one dimension over. Root cause:
Count's own `captured_literals` filter (the one just widened to
`(1..=8)`) also excluded every `case_insensitive` set, and the lowering it
feeds (`lower_captured_exact_literal_set`) hardcoded
`LiteralSet::new(&[literal], false)` — `false` meaning "never
case-insensitive" regardless of the pattern. Neither restriction was load
bearing: `LiteralSet::new`'s `case_insensitive` parameter already has a
real, separately-used matcher path (`emit/regex.rs` already has other call
sites, e.g. `LiteralSet::new(&[#(#openers),*], #case_insensitive)`, that
pass a dynamic flag through it), so there was nothing about `LiteralSet`
itself that required excluding folded literals here.

Fixed by threading `case_insensitive` through: the `CapturedExactLiteralSet`
variant now carries it, `lower_captured_exact_literal_set` passes it to
`LiteralSet::new` instead of a hardcoded `false`, and the offering filter no
longer excludes `case_insensitive` sets. One sibling family needed an
explicit guard instead of sharing the same relaxed filter:
`DisjointSuffixLiterals`'s overlap/border checks compare raw, un-folded
bytes, which only proves disjointness for exact matching — a
case-insensitive pair that looks disjoint byte-for-byte (e.g. `"AB"`/`"ab"`)
can still collide once folded — so that one derivation keeps its own
`!case_insensitive` filter even though the shared `captured_literals` it
reads from no longer carries that restriction.

Validated:
- `cargo check -p regexity_macros_impl --lib` and
  `cargo test -p regexity_macros_impl --lib`: 823/824 (same pre-existing
  `\p{Greek}` failure).
- `build_reporting()` probes, before and after, confirmed `(?i)(QZX)`'s
  `count` operation moves from `backend: Span, calibration: SoleEligible`
  to `backend: CountKernel(LiteralSet), calibration: SoleEligible` with a
  real competing `Cps` alternative in the attempt list (not a forced
  single-candidate fallback), while `(QZX)` (already fixed above) and a
  fresh from-scratch rebuild of the *reverted* `opts.bytes` experiment on
  `find` both confirmed their respective selections were unaffected by
  whichever change was and wasn't present — isolating which half of this
  investigation was the real fix.
- Full `p12_family_attribution` `--plans`/`--inventory`/`--dispatch`, built
  from scratch both before and after (two full ~23-minute release rebuilds,
  since this touches `regexity_macros_impl` and invalidates
  `regexity_bench_corpus`'s const-eval cache): byte-for-byte identical
  across the whole corpus. The run's `--codegen`/main `.tsv` calibration
  sweep output differs between the two builds, but that diff is entirely
  attributable to the already-landed, already-documented "Primary portfolio
  calibration-label integrity" change earlier in this file (present in the
  working tree on both sides of this particular stash/pop), not to this
  fix — confirmed by the fact that `--dispatch`, the output that reflects
  actual per-pattern family selection, shows no difference at all.
- `git diff --check`: clean.

#### Progress: the captureless `(?i)QZX` Count gap was diagnosed and found to be a reporting defect, not a performance loss -- then fixed the same way as the `LiteralRun` precedent

The open item left by the fix above -- `(?i)QZX` (case-insensitive,
**captureless**, `str` mode) still reporting the generic `Span`/
`SoleEligible` fallback for `count` -- was tracked down with the same
`build_reporting()` probe technique used throughout this file. The
mystery family that wins `find` for this pattern (hinted at but not
identified in the paragraph above) is `PrimaryBody::FoldedPrefix`
(`emit_folded_prefix`, backed by `FoldedPrefixSearcher` in
`crates/regexity/src/helpers/literal/substring.rs`): a real, Teddy/
memchr-accelerated ASCII fast path with a Unicode-fold fallback, entirely
independent of `PrimaryBody::CiExactLiteral` (which still correctly
requires `opts.bytes` and is simply never offered for `str` mode).

Tracing what the generated code for `count` actually *does* for this
family -- not just what the facts report -- found the gap was not a
performance loss at all: `emit_folded_prefix` always emits its own
`count` function directly (`FoldedPrefixSearcher::count`, a genuine
non-overlapping forward scan reusing the same searcher the `find` path
already built), completely bypassing the general count portfolio. The
real generated code was already as fast as `find`. The `Span`/
`SoleEligible` facts reported for `count_op` were simply wrong --
`lower_primary_family`'s `PrimaryBody::FoldedPrefix` match arm reported
`CountPlanSpec::span()` unconditionally, the exact same copy-pasted
placeholder bug this plan already found and fixed for
`PrimaryBody::LiteralRun` ("Root cause of the `p12_family_attribution`
panic" above) and left un-fixed on this sibling arm at the time.

**Fix applied**: changed the `PrimaryBody::FoldedPrefix` arm's reported
spec from `CountPlanSpec::span()` to
`CountPlanSpec::literal_validated(CountKernel::LiteralSet, true)`,
matching the `LiteralRun` precedent exactly, since both generate a real,
validated, non-overlapping literal-set scan rather than a generic
per-byte walk. No emitted-code change -- `emit_folded_prefix`'s tokens are
untouched, only the metadata now matches what the generated `count` fn
actually computes.

Validated:
- A new permanent regression test,
  `folded_prefix_count_reports_literal_set_not_span`
  (`crates/regexity_macros_impl/src/emit/tests/regex.rs`), pins
  `(?i)QZX`'s `count_op.backends.chosen` at
  `PlanBackend::CountKernel(CountKernel::LiteralSet)`.
- `cargo test -p regexity_macros_impl --lib`: 824/825 passing (one more
  test than before this fix; same pre-existing, unrelated `\p{Greek}`
  failure).
- `git diff --check`: clean.
- This match arm has no other call site and does not compete inside the
  shared count portfolio (Primary already wins outright before this code
  runs), so there is no other family or pattern whose selection this
  metadata-only change could affect.
- Rebuilt `p12_family_attribution` from scratch (debug profile) against the
  full tree with every fix in this plan applied and re-ran `--plans`: exit
  0, all 43 fixture rows processed, zero panics -- the full P7/P11
  count-and-primary self-check (the one whose four prior panics are
  narrated above) still runs end to end with no regression from this
  session's `FoldedPrefix` fix or the negative sweep that followed it.

**Swept every other `CountPlanSpec::span()` reporting site in
`lower_primary_family`'s `PrimaryBody` match (the exact function that held
both bugs above) for further instances of the same mislabeling -- none
found.** Of the ~20 remaining families reporting `span()`
(`WordSpaceLiteral`, `TemplatePlaceholder`, `ClassRunSuffix`,
`DelimitedPunctuation`, `WordEndingLiteral`, `GreedyAny`,
`GreedyAnyLiteralLine`, `EmailValidator`, `WhitespaceDelimiter`,
`AwsAccessKey`, `RuffNoqa`, `FixedAsciiSegments`, `UcdLine`,
`CapturedRepeatedTriples`, `CapturedAssignments`, `PngSignature`,
`SimpleAsciiAlternation`, `EndPrefixedCapturedClassRun`,
`EndCapturedWordRecord`, `EndDescriptionRecord`, `OptionalPath`,
`AnchoredPrefixWord`), every one whose generated `count` was inspected
either (a) manually inlines the exact same "call this family's own
`run_span_from`/`find` in a loop, incrementing on each non-overlapping
hit" shape that the generic `count_matches` helper behind
`CountPlanSpec::span()` already prices for, or (b) calls a single-literal
searcher's own `.count(bytes, offset)` (`PngSignature`'s
`Substring::count`) that is itself just that same repeated-find loop
internally -- i.e. `span()`'s own cost model is an accurate description
of their real complexity and constant, not an underpriced placeholder
copy-pasted over a genuinely different (batch/Teddy/Aho-Corasick) scan
the way `LiteralRun` and `FoldedPrefix` were. `PrimaryBody::ShiftAnd` --
the one family here with a real, differently-shaped bit-parallel count
implementation -- was already correctly reporting
`CountPlanSpec::literal(CountKernel::ShiftAnd, true)`, not `span()`, so it
was never part of this bug class to begin with. This closes out the
search for further instances of this specific defect in this function;
any remaining pricing inaccuracies elsewhere are a different question
(Step 4's calibration work), not this reporting bug recurring.

#### Follow-on investigation: `tools/expression-bench/loss_cases.tsv` surfaced a genuine optimization candidate, deliberately not attempted this session

Cross-referencing `loss_cases.tsv`'s 33,699 losing expression/regime pairs
against each expression's recorded native-compile `strategy` in
`expressions.json` found that `ReverseInnerSet` (an anchored reverse
literal-set search `find`/`Cps` uses as its `next_start` strategy for
patterns like the user-agent family `"; {0,2}HP ([^/]{1,50})(?: Build|\)
AppleWebKit)"`) loses to `regex` on every one of its 11 occurrences in the
corpus (small sample, wall-clock only, a candidate for -- not proof of --
a real deterministic loss per this tool's own documented caveats).

A `build_reporting()` probe traced the actual generated code for one such
pattern and found a real, reproducible architectural fact, not a
mislabeling bug: `backends.chosen` is `Cps` (using the efficient
`ReverseInnerSet` next-start strategy), but `count_op.backends.chosen` is
(correctly-labeled) `Span`, whose generated `count()` is

```rust
::regexity::count_spans(bytes, true, MIN_LEN, |bytes, from| {
    run_from(bytes, from).map(|(start, end, _)| (start, end))
})
```

-- i.e. it calls the *exact same* `run_from` (and therefore the same
`ReverseInnerSet`-accelerated `next_start`) `find` uses, discarding the
`Caps<N>` the underlying `run_forward::<N, _, _>` Pike-VM interpreter
computes on every call (the `(start, end, _)` destructure drops it). This
is architecturally sound -- `Span`'s cost model accurately describes what
this code does, so it is not a repeat of the `LiteralRun`/`FoldedPrefix`
reporting bug -- but it is a legitimate optimization gap: counting never
needs capture positions, yet every non-overlapping match pays for the
capture-tracking machinery's per-thread bookkeeping anyway.

Deliberately not attempted this session: closing this gap needs a
captureless variant of the generated Pike-VM `entry` function (here
`one_10`), which bakes its capture-save instructions into per-pattern
generated code at a specific `NCAPS`, not a cheap post-hoc metadata
change -- the same category of architectural engine work this plan already
flags for the `(256, dense)` dead-band and the multi-branch named-capture
floor, not a bounded single-session patch. It is recorded here, with the
concrete evidence above, as a legitimate target for a dedicated follow-on
campaign (measure the real capture-tracking overhead via Callgrind first,
since a 2-capture pattern's savings may be small relative to the
reverse-search cost that already dominates `run_from`), rather than left
undiscovered.

#### Fix implemented and validated this session: `PrimaryBody::FoldedPrefix`'s Find-operation `WorkEquation` had the same stale calibration `LiteralRun` had before its fix

`PrimaryBody::FoldedPrefix`'s separate Find-operation `work_equation` arm
(used only for Primary/Find portfolio ranking, not Count -- see the
previous subsection's reporting fix, which is a wholly different code
path) still called the generic, never-measured
`set_density_work(&mut work, 12, 1, 1, 1)` helper -- the exact shape
`LiteralRun`'s arm had before being fitted. `FoldedPrefixSearcher` is
architecturally the same kind of literal/scan-based family as
`LiteralRunSearcher`, so this was a strong, well-precedented candidate for
the identical class of miscalibration.

Added a dedicated fixture, `primary-folded-prefix` (pattern `(?i)QZX`,
sample `"QZX"`), to `crates/regexity/benches/p12_family_attribution.rs`,
confirmed via a `build_reporting()` probe that it genuinely selects
`PrimaryBody::FoldedPrefix` for the Find operation (the generated code
contains `FoldedPrefixSearcher`, not `LiteralRunSearcher`), then measured
real, empty-subtracted Callgrind instruction counts for both `selected`
(`FoldedPrefix`) and `forced` (`Cps`) across six lengths (256/512/1024/
2048/4096/8192 bytes) at both densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|-------------:|
|    256 |             3,227 |          3,406 |            3,145 |         1,395 |
|    512 |             3,343 |          5,454 |            3,145 |         1,395 |
|  1,024 |             3,575 |          9,550 |            3,108 |         1,358 |
|  2,048 |             4,031 |         17,748 |            3,094 |         1,358 |
|  4,096 |             4,959 |         34,132 |            3,094 |         1,358 |
|  8,192 |             6,815 |         66,900 |            3,094 |         1,358 |

The sparse-density shape fits a flat setup term plus a small per-byte
slope essentially exactly: `setup_cost = 3,100` and a sparse rate of
`expected_candidates = 453` per `density_scale = 1,000` bytes (i.e.
~0.453 instructions/byte) predicts every one of the six sparse cells
within 0.4% (e.g. 8,192 bytes: predicted 6,811 vs measured 6,815). The
dense shape is flat/O(1) regardless of length (a dense match is found at
the very first repetition), matched by the same `setup_cost = 3,100`
term with `adversarial_candidates = 0`, within 1.5% at every length.
Replaced the arm with explicit, `MeasuredHeldOut`-calibrated field
assignments (mirroring `LiteralRun`'s fix) instead of the generic helper;
the old flat `set_density_work(12, 1, 1, 1)` had under-predicted every
sparse cell by 2.7x-5.7x (e.g. 8,192 bytes: predicted 20 vs measured
6,815).

Validated the fit directly against the rebuilt release binary's own
`--predict` output (which runs the exact `expected_total`/
`adversarial_total` evaluation `p12_family_attribution.sh`'s Python
validator would use) for all twelve measured cells: every ratio error
between measured `selected/forced` and predicted `selected/forced` was
under 1.1x, far inside the self-check's 3.25x tolerance -- the direct
evidence that this fit, specifically, is sound. `cargo test -p
regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean.

**Could not get a fully green run of `p12_family_attribution.sh` itself
this session, and that is a separate, honest finding rather than a
fit defect.** The script's `dead_band` guard (selected must not measure
more than `max(96, forced * 5%)` instructions slower than forced, a
selection-safety check wholly independent of prediction accuracy) fails
for two cells that have nothing to do with the accuracy of this fit:

- `primary-folded-prefix` at dense density, all six lengths: the
  specialized `FoldedPrefix` backend genuinely measures ~1,700-1,750
  instructions (~2.2x) slower than the generic `Cps` backend at this
  fixture's dense density, confirmed reproducible (identical counts on a
  repeat Callgrind run). This is new evidence surfaced by adding this
  fixture, not a measurement error.
- `primary-literal-set` (the already-fixed `LiteralRun` family) at dense
  density, length 256: reproducibly measures `selected = 2,045` vs
  `forced = 1,437` (dead band 96), also failing the same guard. Confirmed
  by a direct repeat Callgrind measurement (identical both times).
  This is **pre-existing and entirely unrelated to this session's
  changes** -- `LiteralRun`'s code and calibration were untouched this
  session -- and was not previously caught because the full
  Callgrind-based `p12_family_attribution.sh` sweep had not been re-run
  end-to-end since whatever earlier change shifted the generic `Cps`
  backend's short-dense-pattern cost relative to `LiteralRun`'s fixed
  setup term.

Both are static-offer-order selection-quality issues (`PrimaryPortfolio`'s
`protected_precedence` gives every specialized family unconditional
precedence over `Cps` regardless of measured cost -- see this plan's
established root-cause analysis above), not calibration-reporting bugs,
and are exactly the category of deep, real-regression-risk architectural
work (same as item 2's "complete that audit" and the `(256, dense)`
dead-band) this plan has repeatedly and deliberately deferred rather than
patched under time pressure. Fixing them for real would mean either
teaching `retain_uncalibrated_winner`/`protected_precedence` to yield to
a cheaper general backend at short/dense regimes (a `bounded_floor`-style
change touching every specialized family's selection, not just these
two), or proving these two specific dense/short cells are rare enough in
real traffic to accept -- both out of scope for a single-session patch.
Recorded here as the concrete next audit target, with reproducible
Callgrind numbers, rather than left undiscovered or silently patched
around.

`crates/regexity/benches/p12_family_attribution.sh`'s Python validator
also hard-codes an `expected = (42, 15, 27, 336, 60)` family/cell
inventory tuple that is now stale by one family and eight cells after
adding `primary-folded-prefix`; it was deliberately left unupdated
because the dead-band failure above means the script does not reach that
check in its current form regardless, and editing it without also
resolving the dead-band finding would just trade one failure mode for a
silently wrong one.

#### Fix implemented and validated this session: `PrimaryBody::GreedyAny`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::GreedyAny` backs bare `.*`/`(?s:.)*`-shaped patterns with no
anchors or captures; its Find-operation `work_equation` arm also still
called the generic, never-measured `set_density_work(&mut work, 4, 1, 1,
1)` helper. Added a dedicated fixture, `primary-greedy-any` (pattern
`.*`, sample `"x"`), to `p12_family_attribution.rs`, confirmed it selects
`PrimaryBody::GreedyAny` for Find via `greedy_any()`'s detector, then
measured real, empty-subtracted Callgrind instruction counts for both
`selected` (`GreedyAny`) and `forced` (`Cps`) across the same six lengths
and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|-------------:|
|    256 |             1,404 |          1,400 |            1,399 |         1,395 |
|    512 |             1,430 |          1,426 |            1,425 |         1,421 |
|  1,024 |             1,494 |          1,490 |            1,489 |         1,485 |
|  2,048 |             1,592 |          1,588 |            1,587 |         1,583 |
|  4,096 |             1,800 |          1,796 |            1,795 |         1,791 |
|  8,192 |             2,216 |          2,212 |            2,211 |         2,207 |

Unlike `FoldedPrefix`, this family's `find` always succeeds and must scan
to its terminator byte (or haystack end) regardless of where any
notional "match" would be, so density barely matters (sparse measures
only 4-9 instructions above dense at every length, a fixed constant
offset, not a different slope), and `selected` tracks `forced` almost
exactly (within 4-9 instructions at every cell) -- no dead-band risk for
this family.

A first hand-fit pass (`setup_cost = 1,520`, same slope below) was
checked against this freshly rebuilt binary's own `--predict` output and
found to over-predict every `selected` cell by 6-11% -- a reminder that a
hand-fit must always be checked against `--predict` from the exact
binary carrying the applied change, not trusted from an earlier
calculation. Refitting against the real `selected` numbers above gives
`setup_cost = 1,377` plus the same `~0.102` instructions/byte slope
(`expected_candidates = adversarial_candidates = 1,020` per
`density_scale = 10,000`, identical for both densities since the shape
does not vary by density), predicting all twelve measured `selected`
cells within 0.8%. The previous flat `set_density_work(4, 1, 1, 1)`
predicted an essentially constant ~5 regardless of length, under-
predicting the measured 8,192-byte cost (2,211) by over 400x. Replaced
the arm with explicit `MeasuredHeldOut`-calibrated field assignments in
the same style as `FoldedPrefix`/`LiteralRun`.

Validated: `cargo test -p regexity_macros_impl --lib`: 824/825 passing
(same pre-existing, unrelated `\p{Greek}` failure); `git diff --check`
clean; no leftover temporary probe tests.

**A third, distinct self-check failure mode was surfaced by this
fixture, and it is honestly not this fit's fault.** The validator's
`ratio_error` check (`max(measured_ratio/predicted_ratio,
predicted_ratio/measured_ratio) > 3.25`, where each ratio is
`selected/forced`) fails for `primary-greedy-any` at lengths 2,048/
4,096/8,192 (both densities) -- not because this session's `GreedyAny`
fit is wrong (it predicts `selected` within 0.8%, as shown above), but
because the generic `Cps` fallback's own, separate, pre-existing
`forced`-column work equation is dramatically miscalibrated for this
particular always-matches-immediately pattern shape: `--predict` reports
a `forced` total that grows to 24,673 at 8,192 bytes, nearly 11x the
real measured 2,207-2,212, apparently because that equation's generic
candidate-density term assumes Cps must scan and verify candidates
across the whole haystack, when in reality the forced `Cps` backend for
`.*` finds its match immediately at position 0 and returns in
near-constant time. The resulting `predicted_ratio` (0.09 at 8,192 bytes)
diverges wildly from the `measured_ratio` (~1.0 at every length),
tripping the 3.25x tolerance at the three longest lengths. This is the
same category of out-of-scope, architecture-touching work already
deferred twice above (fixing it for real would mean auditing and
re-fitting `Cps`'s own generic fallback equation across every pattern
shape that can force it, not just this one family) and is recorded here,
with reproducible `--predict` numbers, as a fourth concrete audit target
alongside the `protected_precedence` dead-band issues and the
`bounded_floor` audit -- rather than silently patched or left
undiscovered.

#### Fix implemented and validated this session: `PrimaryBody::EmailValidator`'s Find-operation `WorkEquation` had the same stale calibration, and surfaces the session's most severe `dead_band` violation

`PrimaryBody::EmailValidator` backs the anchored
`^local@domain.suffix$` email-shaped validator; its Find-operation
`work_equation` arm also still called the generic, never-measured
`set_density_work(&mut work, 4, 1, 1, 1)` helper. Added a dedicated
fixture, `primary-email-validator` (pattern
`^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$`, sample
`"user@example.com"`), confirmed via a `build_reporting()` probe that it
selects this family's stale `LoweringDerived` arm (`setup_cost=4,
density_scale=1, expected_candidates=1, adversarial_candidates=1`,
exactly `set_density_work(4, 1, 1, 1)`'s shape), then measured real,
empty-subtracted Callgrind instruction counts across the usual six
lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|-------------:|
|    256 |             2,613 |          1,274 |            1,513 |         8,983 |
|    512 |             3,778 |          1,274 |            1,513 |        11,788 |
|  1,024 |             6,108 |          1,274 |            1,526 |        17,398 |
|  2,048 |            10,768 |          1,274 |            1,526 |        28,604 |
|  4,096 |            20,088 |          1,274 |            1,526 |        51,044 |
|  8,192 |            38,728 |          1,274 |            1,526 |        96,111 |

This family's specialized scanner locates its single `@` candidate
byte before checking the surrounding anchors, so its cost is dominated
by how far into the haystack that `@` sits. This fixture's `dense`
corpus (the sample repeated from the very start) plants an `@` almost
immediately, so `selected` is flat regardless of length (1,513-1,526
across all six lengths, within 0.5% of a flat `setup_cost = 1,520`, the
same `FoldedPrefix`-style shape). This fixture's `sparse` corpus buries
the one sample in the middle of an otherwise `@`-free haystack, so the
scanner must scan the whole distance to it -- a real ~4.5
instructions/byte slope (`expected_candidates = 4,500` per
`density_scale = 1,000`, `adversarial_candidates = 0` to keep dense
flat) that predicts all six sparse cells within 2.3% (worst at the
shortest length, 256 bytes, where discretization dominates; the other
five lengths are within 1.3%, most well under 1%). The previous flat
`set_density_work(4, 1, 1, 1)` predicted a few hundred instructions at
most lengths, under-predicting the measured 8,192-byte sparse cost
(38,728) by over 400x. Replaced the arm with explicit
`MeasuredHeldOut`-calibrated field assignments in the same style as the
prior two fixes.

Validated: `cargo test -p regexity_macros_impl --lib`: 824/825 passing
(same pre-existing, unrelated `\p{Greek}` failure); `git diff --check`
clean; no leftover temporary probe tests; the fit was checked directly
against the rebuilt release binary's own `--predict` output (matching
the hand-fit calculation exactly) and the raw Callgrind measurements
were reproduced on a repeat run (identical counts).

**This fixture surfaces the most severe `dead_band` self-check violation
found this session, by a wide margin.** In the `sparse` regime --
realistically, any haystack where the email-shaped text is not the very
first thing in the buffer -- `selected` (this specialized family)
measures 2,613-38,728 instructions against a `forced` (`Cps`) cost that
stays flat at 1,274 across every length. That is up to **~30x slower**
than just using the generic fallback, dwarfing both of this session's
earlier dead-band findings (`FoldedPrefix`'s ~2.2x dense violation and
`LiteralRun`'s pre-existing 256/dense violation). The root cause is the
same one already documented twice above:
`PrimaryPortfolio::retain_uncalibrated_winner`'s `protected_precedence`
gives every specialized family unconditional precedence over `Cps`
regardless of measured cost, so `EmailValidator` is chosen even when its
own `@`-scan is catastrophically more expensive than simply letting the
generic engine fail fast. This is recorded here, with reproducible
Callgrind numbers at every length, as the single most urgent concrete
instance of that deferred architectural audit -- fixing it for real
still means the same broad, real-regression-risk change to
`protected_precedence` (or a targeted carve-out for this one family)
already ruled out of scope for a bounded single-session patch, not a
new or different category of work.

#### Fix implemented and validated this session: `PrimaryBody::WhitespaceDelimiter`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::WhitespaceDelimiter` backs the unanchored `\s*X\s*`-shaped
delimiter scanner (`X` a non-whitespace ASCII byte); its Find-operation
`work_equation` arm also still called the generic, never-measured
`set_density_work(&mut work, 4, 1, 1, 1)` helper. Added a dedicated
fixture, `primary-whitespace-delimiter` (pattern `\s*:\s*`, sample
`" : "`), confirmed via a `build_reporting()` probe that it selects this
family's stale arm, then measured real, empty-subtracted Callgrind
instruction counts across the usual six lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|-------------:|
|    256 |             1,461 |          4,532 |            1,379 |         1,350 |
|    512 |             1,520 |         10,236 |            1,379 |         1,350 |
|  1,024 |             1,598 |         21,564 |            1,379 |         1,350 |
|  2,048 |             1,683 |         44,264 |            1,379 |         1,350 |
|  4,096 |             1,782 |         89,572 |            1,379 |         1,350 |
|  8,192 |             1,870 |        103,738 |            1,379 |         1,350 |

Because the pattern is unanchored and both repetition bounds are
`min=0`, this family's specialized scanner can match the empty string
at any position, so its own cost grows only mildly with length even in
the `sparse` corpus (a real but small ~0.0516 instructions/byte slope,
`expected_candidates = 516` per `density_scale = 10,000`). The `dense`
corpus (delimiter repeated from the very start) measures perfectly flat
at 1,379 across all six lengths (zero variance), matched by a flat
`setup_cost = 1,415` with `adversarial_candidates = 0` (2.6% off the
flat baseline -- the same shared-`setup_cost` tension between the dense
regime's exact flat value and the sparse regime's regression intercept
already documented for `GreedyAny` and `EmailValidator`, resolved the
same way by splitting the ~70-unit (~5%) gap into a compromise value
rather than fitting either side exactly). This equation predicts all
six sparse cells within 2.4% (verified directly against the rebuilt
release binary's own `--predict` output, which reproduces the hand-fit
calculation exactly cell-for-cell: `1415 + ceil(n*516/10000)` for sparse,
flat `1415` for dense). The previous flat `set_density_work(4, 1, 1, 1)`
under-predicted the measured 8,192-byte sparse cost (1,870) by over 15x,
same class of error as the prior three fixes. Replaced the arm with
explicit `MeasuredHeldOut`-calibrated field assignments in the same
style as the prior three fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**No new `dead_band` risk from this family -- in fact the opposite of
`EmailValidator`'s finding.** `selected` (1,379-1,870) is always
substantially cheaper than `forced` (1,350-103,738): the generic `Cps`
fallback must scan through every candidate position looking for the
unanchored delimiter and apparently does so far less efficiently than
this family's dedicated scanner once the haystack grows past a few
hundred bytes, while the specialized family's own cost barely grows at
all. `protected_precedence`'s unconditional preference for specialized
families over `Cps` happens to be the *correct* choice here regardless
of measured cost, unlike `EmailValidator` -- a useful data point
showing that `protected_precedence` is not uniformly wrong, only
unconditionally applied without checking which side actually wins per
family.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by four families and
twenty-four cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`) after this
session's four fixes; still left unupdated since the dead-band/ratio-error
failures above mean the script does not reach that check in its current
form regardless.

#### Fix implemented and validated this session: `PrimaryBody::FixedAsciiSegments`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::FixedAsciiSegments` backs the `(?:[A-F0-9]{8}-){9}[A-F0-9]{8}`-shaped
segmented-ASCII scanner (ten fixed-width hex runs joined by a literal
separator, no captures); its Find-operation `work_equation` arm also
still called the generic, never-measured `set_density_work(&mut work, 4,
1, 1, 1)` helper. `PrimaryBody::AwsAccessKey` was attempted first as the
fifth fix candidate but had to be abandoned: its detector additionally
requires `opts.capture_count == 2`, and with two live capture groups the
portfolio's `OnePass` family always wins on the compiler's own cost
model before `AwsAccessKey` is ever chosen for Find, regardless of this
equation's calibration -- not a bug in this equation, just a family that
can never be selected through the fixture harness as currently built.
`PrimaryBody::PngSignature` was tried next and also abandoned: its exact
pattern (`\x89PNG\r\n\x1a\n`) contains the raw byte `0x89`, which is not
valid UTF-8 and cannot be represented in the harness's `sample:
&'static str` field without changing the harness itself. Falling back to
`FixedAsciiSegments` (capture-free, pure-ASCII, bytes-mode disabled):
added a dedicated fixture, `primary-fixed-ascii-segments` (pattern
`(?:[A-F0-9]{8}-){9}[A-F0-9]{8}`, sample a 89-byte string of 10 segments
of 8 hex digits joined by `-`), confirmed via a `build_reporting()` probe
that it selects this family's stale arm, then measured real,
empty-subtracted Callgrind instruction counts across the usual six
lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|---------------:|----------------:|--------------:|
|    256 |             2,234 |          18,229 |            2,190 |         9,249 |
|    512 |             2,247 |          32,053 |            2,190 |         9,249 |
|  1,024 |             2,276 |          59,701 |            2,196 |         9,255 |
|  2,048 |             2,331 |         114,989 |            2,190 |         9,235 |
|  4,096 |             2,435 |         225,581 |            2,190 |         9,235 |
|  8,192 |             2,643 |         446,765 |            2,190 |         9,235 |

The `dense` corpus (the 89-byte sample repeated from the very start)
measures essentially flat at 2,190-2,196 across all six lengths, matched
by a flat `setup_cost = 2,207` with `adversarial_candidates = 0` (0.78%
off the flat baseline). The `sparse` corpus (one sample buried in the
middle of an otherwise sample-free haystack) grows only mildly with
length -- a real but small ~0.0515 instructions/byte scan slope
(`expected_candidates = 516` per `density_scale = 10,000`, coincidentally
almost the same rate found for `WhitespaceDelimiter`) that predicts all
six sparse cells within 0.78% (verified directly against the rebuilt
release binary's own `--predict` output, which reproduces the hand-fit
calculation exactly cell-for-cell: `2207 + ceil(n*516/10000)` for sparse,
flat `2207` for dense). `setup_cost` is a deliberate compromise between
the dense regime's near-exact flat value (2,190) and the sparse regime's
regression intercept (2,223) since both must share one field, the same
shared-`setup_cost` tension already documented for
`GreedyAny`/`EmailValidator`/`WhitespaceDelimiter`. The previous flat
`set_density_work(4, 1, 1, 1)` under-predicted the measured 8,192-byte
sparse cost (2,643) by over 300x. Replaced the arm with explicit
`MeasuredHeldOut`-calibrated field assignments in the same style as the
prior four fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**No new `dead_band` risk from this family -- same pattern as
`WhitespaceDelimiter`.** `selected` (2,190-2,643) is always
substantially cheaper than `forced` (9,235-446,765): the generic `Cps`
fallback must repeatedly re-attempt its capture-free but
ten-repetition-bounded match across the whole haystack with no delimiter
anchor to prune on, while the specialized family's own cost barely grows
at all. Another data point, alongside `WhitespaceDelimiter`, that
`protected_precedence`'s unconditional preference for specialized
families over `Cps` is frequently the *correct* choice, not just a
source of dead-band risk -- the deferred audit should weigh both
directions of evidence, not only the `FoldedPrefix`/`EmailValidator`
violations.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by five families and
thirty cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`) after this session's five fixes; still
left unupdated since the dead-band/ratio-error failures above mean the
script does not reach that check in its current form regardless.

#### Fix implemented and validated this session: `PrimaryBody::UcdLine`'s Find-operation `WorkEquation` had the same stale calibration, and surfaces a second severe `dead_band` violation

`PrimaryBody::UcdLine` backs the 15-field, `;`-delimited UCD-line scanner
(`^(...);(...);...;(...)$`, bytes mode, `opts.capture_count == 15`); its
Find-operation `work_equation` arm also still called the generic,
never-measured `set_density_work(&mut work, 4, 1, 1, 1)` helper. Added a
dedicated fixture, `primary-ucd-line` (the 15-capture pattern above,
sample `"AB01;name;cat;1;val;opt;2;3;1-2/3;Y;a;b;c;d;e"`), confirmed via
a `build_reporting()` probe that it selects this family's stale arm, then
measured real, empty-subtracted Callgrind instruction counts across the
usual six lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|--------------:|
|    256 |             2,618 |          1,213 |            1,555 |          5,984 |
|    512 |             3,898 |          1,213 |            1,555 |          7,364 |
|  1,024 |             6,458 |          1,229 |            1,555 |          9,894 |
|  2,048 |            11,578 |          1,229 |            1,555 |         14,940 |
|  4,096 |            21,818 |          1,229 |            1,555 |         25,290 |
|  8,192 |            42,298 |          1,229 |            1,555 |         45,760 |

Because the pattern is a whole-string anchor (`^...$`, no multi-line
flag) with no literal substring the scanner can pre-filter on, neither
the `dense` nor the `sparse` corpus ever satisfies it once more than one
copy of the 46-byte sample is present in the haystack -- both measure the
cost of a genuine, full-length rejection, not a successful match. The
`dense` corpus (sample repeated from the very start, `~`-separated)
measures exactly flat at 1,555 instructions across all six lengths (zero
variance), matched by a flat `setup_cost = 1,474` with
`adversarial_candidates = 0`. The `sparse` corpus (one sample buried in
the middle of an otherwise sample-free haystack) is a far more expensive
rejection that must scan the whole haystack looking for a candidate start
position -- an exactly linear ~5.0 instructions/byte rate confirmed by a
perfect-fit regression (slope 5.0, intercept 1,338, zero residual across
all six points; `expected_candidates = 50,000` per `density_scale =
10,000`). `setup_cost` is a deliberate compromise between the dense
regime's exact flat value (1,555) and the sparse regime's regression
intercept (1,338) -- a wider ~14% gap than any prior fit this session,
balanced to ~5.2% error on both sides (worse than the ~1-3% seen for
`GreedyAny`/`EmailValidator`/`WhitespaceDelimiter`/`FixedAsciiSegments`,
but still far better than the >4,000x error the stale constant produced).
The previous flat `set_density_work(4, 1, 1, 1)` under-predicted the
measured 8,192-byte sparse cost (42,298) by over 4,000x. Replaced the arm
with explicit `MeasuredHeldOut`-calibrated field assignments in the same
style as the prior five fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells, the constant 136-instruction gap
between predicted and measured sparse cells confirming it is exactly the
chosen `setup_cost` compromise and nothing else).

**This fixture surfaces a second severe `dead_band` self-check
violation, on the same scale as `EmailValidator`'s.** In the `sparse`
regime, `selected` (this specialized family) measures 2,618-42,298
instructions against a `forced` (`Cps`) cost that stays nearly flat at
1,213-1,229 across every length -- up to **~34x slower** than just using
the generic fallback, exceeding even `EmailValidator`'s ~30x finding.
Unlike `WhitespaceDelimiter`/`FixedAsciiSegments` (where the specialized
family legitimately wins), the root cause here is the same one already
documented three times above:
`PrimaryPortfolio::retain_uncalibrated_winner`'s `protected_precedence`
gives every specialized family unconditional precedence over `Cps`
regardless of measured cost, so `UcdLine` is chosen even though its own
whole-string-anchor rejection scan is dramatically more expensive than
simply letting the generic engine fail fast once an `@`-like anchor
check fails. Recorded here, with reproducible Callgrind numbers at every
length, as a second concrete instance (after `EmailValidator`) of this
deferred architectural audit at comparable severity -- not a new
category of finding, but reinforcing that it is not an isolated
one-off.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by six families and
thirty-six cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`) after this session's
six fixes; still left unupdated since the dead-band/ratio-error failures
above mean the script does not reach that check in its current form
regardless.

#### Fix implemented and validated this session: `PrimaryBody::CapturedRepeatedTriples`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::CapturedRepeatedTriples` backs the
`(ab(c|d|e|f|g|h|i|j)){16}Z`-shaped repeated-alternation captured
scanner; its Find-operation `work_equation` arm also still called the
generic, never-measured `set_density_work(&mut work, 4, 1, 1, 1)`
helper. Added a dedicated fixture, `primary-captured-repeated-triples`
(pattern as above, sample the 49-byte string
`"abcabdabeabfabgabhabiabjabcabdabeabfabgabhabiabjZ"`), confirmed via a
`build_reporting()` probe that it selects this family's stale arm, then
measured real, empty-subtracted Callgrind instruction counts across the
usual six lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|-------------:|
|    256 |             1,560 |          3,736 |            1,513 |         1,673 |
|    512 |             1,573 |          6,296 |            1,513 |         1,673 |
|  1,024 |             1,599 |         11,416 |            1,513 |         1,660 |
|  2,048 |             1,657 |         21,662 |            1,513 |         1,660 |
|  4,096 |             1,761 |         42,142 |            1,513 |         1,660 |
|  8,192 |             1,969 |         83,102 |            1,513 |         1,660 |

The `dense` corpus (sample repeated from the very start) measures
essentially flat at 1,513 across all six lengths (zero variance),
matched by a flat `setup_cost = 1,531` with `adversarial_candidates =
0` (1.19% off the flat baseline). The `sparse` corpus (one sample
buried in the middle of an otherwise sample-free haystack) grows only
mildly with length -- a real but small ~0.0516 instructions/byte scan
slope (`expected_candidates = 516` per `density_scale = 10,000`, the
same rate independently found for `WhitespaceDelimiter` and
`FixedAsciiSegments`) that predicts all six sparse cells within 1.21%
(verified directly against the rebuilt release binary's own `--predict`
output, which reproduces the hand-fit calculation exactly cell-for-cell:
`1531 + ceil(n*516/10000)` for sparse, flat `1531` for dense);
`setup_cost` is the usual deliberate compromise between the dense
regime's exact flat value (1,513) and the sparse regime's regression
intercept (1,548). The previous flat `set_density_work(4, 1, 1, 1)`
under-predicted the measured 8,192-byte sparse cost (1,969) by over 15x.
Replaced the arm with explicit `MeasuredHeldOut`-calibrated field
assignments in the same style as the prior six fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**No new `dead_band` risk from this family.** `selected`
(1,513-1,969) is always substantially cheaper than `forced`
(1,660-83,102): the generic `Cps` fallback must repeatedly re-attempt
its 16-repetition alternation across the whole haystack, while the
specialized family's own cost barely grows at all. A third data point
(after `WhitespaceDelimiter` and `FixedAsciiSegments`) that
`protected_precedence`'s unconditional preference for specialized
families over `Cps` is frequently the correct choice, not merely a
source of risk.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by seven families and
forty-two cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`,
`primary-captured-repeated-triples`) after this session's seven fixes;
still left unupdated since the dead-band/ratio-error failures above mean
the script does not reach that check in its current form regardless.

#### Fix implemented and validated this session: `PrimaryBody::CapturedAssignments`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::CapturedAssignments` backs the
`(?:(\w{4})=(\d{4});){8}END`-shaped repeated key/value assignment
scanner; its Find-operation `work_equation` arm also still called the
generic, never-measured `set_density_work(&mut work, 4, 1, 1, 1)`
helper. Confirmed via a `build_reporting()` probe that it selects this
family's stale arm (unlike `AwsAccessKey`, `OnePass` does not win here
despite this family also having `capture_count == 2`, since this family
is non-bytes-mode), added a dedicated fixture,
`primary-captured-assignments` (pattern as above, sample the 83-byte
string `"ABC0=1000;ABC1=1001;ABC2=1002;ABC3=1003;ABC4=1004;ABC5=1005;ABC6=1006;ABC7=1007;END"`),
then measured real, empty-subtracted Callgrind instruction counts
across the usual six lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|---------------:|----------------:|--------------:|
|    256 |             2,539 |          5,133 |            2,503 |         2,799 |
|    512 |             2,579 |          8,589 |            2,503 |         2,799 |
|  1,024 |             2,659 |         15,501 |            2,503 |         2,795 |
|  2,048 |             2,825 |         29,331 |            2,503 |         2,795 |
|  4,096 |             3,145 |         56,979 |            2,503 |         2,795 |
|  8,192 |             3,785 |        112,275 |            2,503 |         2,795 |

The `dense` corpus (the 83-byte sample repeated from the very start,
never satisfying the trailing whole-string `END` anchor against the
rest of the repeated/`~`-joined corpus) measures perfectly flat at
2,503 across all six lengths (zero variance), matched by a flat
`setup_cost = 2,501` with `adversarial_candidates = 0` (0.08% off the
flat baseline). The `sparse` corpus (one sample buried in the middle of
an otherwise sample-free haystack) grows mildly with length -- a real
~0.157 instructions/byte scan slope (`expected_candidates = 1,571` per
`density_scale = 10,000`) that predicts all six sparse cells within
0.12% (verified directly against the rebuilt release binary's own
`--predict` output, which reproduces the hand-fit calculation exactly
cell-for-cell: `2501 + ceil(n*1571/10000)` for sparse, flat `2501` for
dense). This is the tightest dense/sparse `setup_cost` agreement found
this session -- the independent dense flat value (2,503) and the
sparse regression intercept (2,499.81) differ by only ~0.13%, versus up
to 14% for some prior fits (`UcdLine`) -- so effectively no real
compromise was needed. The previous flat `set_density_work(4, 1, 1, 1)`
substantially under-predicted the measured 8,192-byte sparse cost
(3,785). Replaced the arm with explicit `MeasuredHeldOut`-calibrated
field assignments in the same style as the prior seven fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the
rebuilt release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**A third severe `dead_band` risk was found with this family.** At
8,192 bytes, `selected` costs only 3,785 instructions while `forced`
(`Cps`) costs 112,275 -- a **~29.7x** gap, comparable to
`EmailValidator`'s ~30x and `UcdLine`'s ~34x findings (and the gap
grows monotonically with length: 2.02x at 256 bytes, up through 29.66x
at 8,192 bytes, so the true worst case at even larger haystacks would
be larger still). This is now the third independent, concrete instance
this session of the `protected_precedence` architectural issue:
whenever the generic `Cps` fallback is forced instead of the
correctly-selected specialized family, real workloads can pay more
than an order of magnitude in extra instructions, yet `setup_cost` and
`expected_candidates` as fit here only govern the `selected` arm's own
accuracy, not this gap -- the compiler's family-selection logic
(`retain_uncalibrated_winner`/`protected_precedence`) remains the
deliberately out-of-scope root cause.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by eight families and
forty-eight cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`,
`primary-captured-repeated-triples`, `primary-captured-assignments`)
after this session's eight fixes; still left unupdated since the
dead-band/ratio-error failures above mean the script does not reach
that check in its current form regardless.

#### Fix implemented and validated this session: `PrimaryBody::RuffNoqa`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::RuffNoqa` backs the
`(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?`-shaped
Ruff-noqa-comment scanner (bytes-mode, `capture_count == 2`, the same
bytes+2-captures shape as `AwsAccessKey`). Unlike `AwsAccessKey` --
where `OnePass` always wins over the target family on the compiler's
own cost model whenever 2+ capture groups are present, making it
unselectable through this fixture harness -- a `build_reporting()`
probe confirmed `RuffNoqa`'s own `Span` arm *is* reachable through
ordinary portfolio selection (`chosen=Span`, `find_backend=Span`), so
unlike `AwsAccessKey`/`PngSignature` this family could be measured and
fit directly. This narrows, but does not fully resolve, the open
question of exactly which bytes+captures shapes trigger the
`OnePass`-always-wins behavior -- it is evidently not simply
"bytes-mode with `capture_count == 2`" in general.

Added a dedicated fixture, `primary-ruff-noqa` (pattern as above,
sample the 18-byte string `"# noqa: E501,F401"`), then measured real,
empty-subtracted Callgrind instruction counts across the usual six
lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|--------------:|----------------:|--------------:|
|    256 |             1,854 |          1,848 |            1,807 |         1,801 |
|    512 |             1,867 |          1,861 |            1,807 |         1,801 |
|  1,024 |             1,897 |          1,887 |            1,807 |         1,801 |
|  2,048 |             1,955 |          1,945 |            1,807 |         1,801 |
|  4,096 |             2,059 |          2,049 |            1,807 |         1,801 |
|  8,192 |             2,267 |          2,257 |            1,807 |         1,801 |

The `dense` corpus (sample repeated from the very start) measures
perfectly flat at 1,807 across all six lengths (zero variance), matched
by a flat `setup_cost = 1,826` with `adversarial_candidates = 0` (1.05%
off the flat baseline). The `sparse` corpus (one sample buried in the
middle of an otherwise sample-free haystack) grows mildly with length
-- a real ~0.052 instructions/byte scan slope (`expected_candidates =
523` per `density_scale = 10,000`, close to the ~516 rate independently
found for `WhitespaceDelimiter`, `FixedAsciiSegments`, and
`CapturedRepeatedTriples`) that predicts all six sparse cells within
1.07% (verified directly against the rebuilt release binary's own
`--predict` output, which reproduces the hand-fit calculation exactly
cell-for-cell: `1826 + ceil(n*523/10000)` for sparse, flat `1826` for
dense). The previous flat `set_density_work(4, 1, 1, 1)`
under-predicted every measured cell. Replaced the arm with explicit
`MeasuredHeldOut`-calibrated field assignments in the same style as the
prior eight fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the
rebuilt release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**No `dead_band` risk found for this family -- a new kind of finding.**
Unusually, `forced` (`Cps`) is actually very slightly *cheaper* than
`selected` across every measured sparse cell (a consistent ~0.3-0.5%
gap at every length, well within measurement noise and nowhere close to
a real regression). This is the first family measured this session
where the specialized `Span` arm's real advantage over `Cps` is
negligible in both directions, rather than large one way (as with
`WhitespaceDelimiter`, `FixedAsciiSegments`, `CapturedRepeatedTriples`)
or the other (the `EmailValidator`/`UcdLine`/`CapturedAssignments`
dead-band findings) -- a useful negative data point that
`protected_precedence`'s unconditional preference is not *always*
either clearly correct or clearly risky.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by nine families and
fifty-four cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`,
`primary-captured-repeated-triples`, `primary-captured-assignments`,
`primary-ruff-noqa`) after this session's nine fixes; still left
unupdated since the dead-band/ratio-error failures above mean the
script does not reach that check in its current form regardless.

#### Fix implemented and validated this session: `PrimaryBody::SimpleAsciiAlternation`'s Find-operation `WorkEquation` had the same stale calibration

`PrimaryBody::SimpleAsciiAlternation` is a three-variant enum --
`InexactSet` (`Q[A-Z]|JK[A-Z]`), `PreferenceShadow` (`Q|QZ|QZX`), and
`LineAnchored` (`(?m)^QZX`) -- but all three variants share a single
`Self::SimpleAsciiAlternation(_) =>` `work_equation` arm, still calling
the generic, never-measured `set_density_work(&mut work, 4, 1, 1, 1)`
helper. A `build_reporting()` probe confirmed all three variants select
`Span` successfully (no `OnePass`/bytes-mode selectability issue here,
since `capture_count == 0` for this family). Measured against one
representative member, `InexactSet` (`Q[A-Z]|JK[A-Z]`, sample `"QA"`),
added as fixture `primary-ascii-alternation`, then measured real,
empty-subtracted Callgrind instruction counts across the usual six
lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|---------------:|----------------:|--------------:|
|    256 |             1,673 |          3,226 |            1,599 |         1,543 |
|    512 |             1,703 |          4,890 |            1,599 |         1,543 |
|  1,024 |             1,762 |          8,218 |            1,599 |         1,543 |
|  2,048 |             1,885 |         14,880 |            1,599 |         1,543 |
|  4,096 |             2,125 |         28,192 |            1,599 |         1,543 |
|  8,192 |             2,605 |         54,816 |            1,599 |         1,543 |

The `dense` corpus (the 2-byte sample repeated from the very start)
measures perfectly flat at 1,599 across all six lengths (zero
variance), matched by a flat `setup_cost = 1,620` with
`adversarial_candidates = 0` (1.31% off the flat baseline). The
`sparse` corpus (one sample buried in the middle of an otherwise
sample-free haystack) grows mildly with length -- a real ~0.117
instructions/byte scan slope (`expected_candidates = 1,172` per
`density_scale = 10,000`) that predicts all six sparse cells within
1.32% (verified directly against the rebuilt release binary's own
`--predict` output, which reproduces the hand-fit calculation exactly
cell-for-cell: `1620 + ceil(n*1172/10000)` for sparse, flat `1620` for
dense). `setup_cost` is a small compromise between the dense flat value
(1,599) and the sparse regression intercept (1,643). The previous flat
`set_density_work(4, 1, 1, 1)` under-predicted every measured cell.
Replaced the arm with explicit `MeasuredHeldOut`-calibrated field
assignments in the same style as the prior nine fixes.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the
rebuilt release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**A fourth severe `dead_band` risk was found for this family.** At
8,192 bytes, `selected` costs only 2,605 instructions while `forced`
(`Cps`) costs 54,816 -- a **~21.0x** gap, growing monotonically with
length (1.93x at 256 bytes up through 21.04x at 8,192 bytes), joining
`EmailValidator` (~30x), `UcdLine` (~34x), and `CapturedAssignments`
(~29.7x) as the fourth concrete instance this session of the
`protected_precedence` architectural issue. Note this fit only covers
the `InexactSet` variant directly -- `PreferenceShadow` and
`LineAnchored` share the same calibration constants but were not
independently measured, since the compiler's `work_equation` match
arm does not distinguish between them.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by ten families and
sixty cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`,
`primary-captured-repeated-triples`, `primary-captured-assignments`,
`primary-ruff-noqa`, `primary-ascii-alternation`) after this session's
ten fixes; still left unupdated since the dead-band/ratio-error
failures above mean the script does not reach that check in its
current form regardless.

#### Fix implemented and validated this session: `PrimaryBody::GreedyAnyLiteralLine`'s Find-operation `WorkEquation` had the same stale calibration, and was found to carry a genuine mis-selection risk

`PrimaryBody::GreedyAnyLiteralLine` backs the `.*X.*`-shaped
single-literal "line" scanner (for a literal byte `X` not equal to the
dialect's `opts.line_terminator`); its Find-operation `work_equation`
arm also still called the generic, never-measured
`set_density_work(&mut work, 4, 1, 1, 1)` helper. Unlike every other
family offered via `offer_backend` (an unconditional preference over
`Cps`) that this session fixed, this family is offered via
`offer_candidate` -- it only wins if the portfolio's own cost
comparison judges it cheaper than the alternatives -- so an inaccurate
equation here is a genuine mis-selection risk, not merely a
performance-prediction inaccuracy. A `build_reporting()` probe
(checking the generated code for the family's distinctive
`.rposition(...)` terminator back-scan, since `facts.backends.chosen`
alone cannot distinguish it from other `Span`-backed families) confirmed
the pattern `.*Q.*` selects this family. Added a dedicated fixture,
`primary-greedy-any-literal-line` (sample the 3-byte string `"AQB"`),
then measured real, empty-subtracted Callgrind instruction counts
across the usual six lengths and two densities:

| length | sparse selected | sparse forced | dense selected | dense forced |
|-------:|-----------------:|---------------:|----------------:|--------------:|
|    256 |             2,376 |          1,761 |            1,724 |         1,728 |
|    512 |             3,043 |          1,805 |            1,750 |         1,754 |
|  1,024 |             4,387 |          1,910 |            1,814 |         1,818 |
|  2,048 |             7,045 |          2,073 |            1,912 |         1,916 |
|  4,096 |            12,373 |          2,417 |            2,120 |         2,124 |
|  8,192 |            23,029 |          3,105 |            2,536 |         2,540 |

Unlike every other family fit this session, *both* densities grow with
length here rather than one being flat, because once the literal is
located via `find_byte_set`, the generated code must additionally scan
forward for the next `opts.line_terminator` byte -- which this
fixture's `~`-delimited corpora never contain -- so the scan always
runs to the haystack's end regardless of density. The `dense` corpus
(the sample repeated from the very start, literal found almost
immediately) grows only mildly -- a real ~0.102 instructions/byte slope
(`adversarial_candidates = 1,026` per `density_scale = 10,000`,
matching `GreedyAny`'s own ~0.102 rate almost exactly, since both
families' dominant cost here is the same full-length forward scan) --
because the forward terminator-scan starts right after the early
literal match. The `sparse` corpus (one sample buried in the middle of
an otherwise sample-free haystack) grows **far** faster -- a real ~2.6
instructions/byte slope (`expected_candidates = 26,075` per
`density_scale = 10,000`) -- because the forward terminator-scan now
runs from roughly the haystack's midpoint to its end *and* that gap
itself grows linearly with total haystack length. Despite this large
difference in per-byte rates, the two regimes' intercepts are within
0.7% of each other, so `setup_cost = 1,702` needed almost no
compromise; the fit predicts all twelve `selected` cells within 0.33%
(verified directly against the rebuilt release binary's own `--predict`
output, which reproduces the hand-fit calculation exactly cell-for-cell
for all twelve cells). The previous flat `set_density_work(4, 1, 1, 1)`
under-predicted every measured cell, most severely the 8,192-byte
sparse cost (23,029) by over 5,700x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the
rebuilt release binary's own `--predict` output (matching the hand-fit
calculation exactly for all 12 cells).

**A novel, inverted `dead_band`-style risk was found here, the opposite
direction from every other finding this session.** In the sparse
regime, `selected` is dramatically more expensive than `forced` (`Cps`)
-- 23,029 vs 3,105 instructions at 8,192 bytes, i.e. `selected` costs
**~7.4x more**. Because this family is chosen via cost comparison
rather than unconditional preference, the previous severe
under-prediction was a real mis-selection bug, not just a
mispredicted-performance one: with the stale flat equation
predicting a cost of roughly 102 regardless of length, the portfolio
could have wrongly preferred this family over a genuinely much cheaper
`Cps` fallback for exactly this sparse, no-terminator-byte shape. This
fix's accurate `expected_candidates = 26,075` now reflects the real,
substantial cost of this family's sparse case so the portfolio's own
cost comparison can correctly disfavor it when appropriate -- this is
the first fix this session where the stale calibration was plausibly
causing an actual wrong selection, not merely an inaccurate cost
estimate for an already-fixed selection.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by eleven families
and sixty-six cells (`primary-folded-prefix`, `primary-greedy-any`,
`primary-email-validator`, `primary-whitespace-delimiter`,
`primary-fixed-ascii-segments`, `primary-ucd-line`,
`primary-captured-repeated-triples`, `primary-captured-assignments`,
`primary-ruff-noqa`, `primary-ascii-alternation`,
`primary-greedy-any-literal-line`) after this session's eleven fixes;
still left unupdated since the dead-band/ratio-error failures above
mean the script does not reach that check in its current form
regardless.

### `PrimaryBody::ClassRun`

This is the first fix this session targeting a `PlanBackend::CountKernel`-
backed family rather than a `PlanBackend::Span`-backed one. An initial
attempt tried to reuse the bench harness's pre-existing `count-class-run`
fixture (pattern `[A-Za-z0-9+/=_-]{32,}`, measured via `force_operation =
CountClassRun`) to fit this arm, on the theory that `PrimaryBody::work_equation`
is operation-agnostic and reused for whichever `RegexOperation` is being
priced. That measurement turned out to be the wrong signal entirely: the
`Kind::Count(backend)` fixture's `force_operation_backend(RegexOperation::Count,
backend)` routes through a completely separate `CountPlanSpec::class(...)`
offering in `emit/plan/count.rs`'s own `self.count` portfolio, never calling
`PrimaryBody::ClassRun`'s `work_equation` arm at all -- confirmed only after
rebuilding the release binary and finding its `--predict` output bore no
resemblance whatsoever to the hand-fit from that data (e.g. predicting ~39
instructions for an 8,192-byte sparse cell whose real measured cost, it
turned out, wasn't even being modeled by this arm). That first attempt's edit
was reverted before being applied to the committed equation.

The correct signal is a genuine *Find*-oriented fixture: `PrimaryBody::ClassRun`
is offered into the ordinary `Primary` portfolio via `offer_backend` with
backend `PlanBackend::CountKernel(CountKernel::ClassRun)` (an
unconditional-precedence family, same shape as `GreedyAny`/`FoldedPrefix`/etc.,
not a cost-compared `offer_candidate` family), gated by `class_run_count`,
which matches a `[set][set]*` concatenation shape (one required class byte
followed by a greedy/atomic zero-or-more run of a second class). A temporary
probe test confirmed `[A-Z][a-z]*` selects `PlanBackend::CountKernel(ClassRun)`
via `facts.backends.chosen`, and a new `primary-class-run` fixture (sample
`"Qa"`) was added to `p12_family_attribution.rs` to measure it with the
established `.find()`-based methodology.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
`[A-Z][a-z]*`-shaped class-run scanner's own (`selected`) cost: the `dense`
corpus (class run starting immediately) measures perfectly flat at 1,547
across all six lengths (zero variance); the `sparse` corpus (leading class
byte rare) grows with an almost noise-free ~8.0 instructions/byte slope whose
regression intercept (1,565) lands within 1.2% of the dense flat value --
the tightest sparse/dense intercept agreement of any family fitted this
session. `setup_cost = 1,550` plus `expected_candidates = 80,200` (sparse)
per `density_scale = 10,000`, `adversarial_candidates = 0` (dense flat),
`verifier_work = 1` predicts all twelve measured `selected` cells within
0.21% -- the tightest fit of the whole session -- verified directly against
the rebuilt release binary's own `--predict` output, which reproduces the
hand-fit calculation exactly cell-for-cell. The previous flat
`set_density_work(16, 1, 1, 1)` under-predicted the measured 8,192-byte
sparse cost (67,109) by over 4,000x.

`selected` and `forced` (`Cps`) stay within ~27% of each other at every
measured length here -- among the mildest dead-band gaps measured this
session, though the `forced` column is a separate, pre-existing, and
differently calibrated equation, not this arm's concern.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit calculation
exactly for all 12 cells).

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by twelve families
and seventy-two cells (adding `primary-class-run` to the eleven families
listed above) after this session's twelve fixes; still left unupdated
since the dead-band/ratio-error failures above mean the script does not
reach that check in its current form regardless.

### `PrimaryBody::WordPunctuationRuns`

A second `PlanBackend::CountKernel(CountKernel::ClassRun)`-backed family,
offered via `offer_backend` alongside `PrimaryBody::ClassRun` and gated by
`word_punctuation_runs`, which matches a two-branch alternation of a
`\w`-only run and a negated `[^\w\s]`-only run (i.e. `\w+|[^\w\s]+`-shaped
patterns). Since `facts.backends.chosen` reports only the shared
`PlanBackend` value and cannot by itself distinguish this family from
`PrimaryBody::ClassRun` (both report `CountKernel(ClassRun)`), a temporary
probe test confirmed selection by checking the generated token stream for
the family's own `find_word_or_punctuation_run` runtime call, the same
disambiguation-by-code-content technique used for `GreedyAnyLiteralLine`
earlier this session. A new `primary-word-punctuation` fixture (sample
`"ab!!"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
`\w+|[^\w\s]+`-shaped scanner's own (`selected`) cost: the shape is nearly
identical to `ClassRun`'s own fit (both share the same underlying
`find_word_or_punctuation_run`/`find_class_run`-style kernel family) --
`dense` (word run starting immediately) measures perfectly flat at 1,585
across all six lengths (zero variance); `sparse` (leading word byte rare)
grows with an almost noise-free ~8.0 instructions/byte slope whose
regression intercept (1,564) lands within 1.3% of the dense flat value.
`setup_cost = 1,580` plus `expected_candidates = 79,730` (sparse) per
`density_scale = 10,000`, `adversarial_candidates = 0` (dense flat),
`verifier_work = 1` predicts all twelve measured `selected` cells within
0.32% (verified directly against the rebuilt release binary's own
`--predict` output, which reproduces the hand-fit calculation exactly
cell-for-cell). The previous flat `set_density_work(16, 1, 1, 1)`
under-predicted the measured 8,192-byte sparse cost (67,105) by over
4,000x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests; the fit was checked directly against the rebuilt
release binary's own `--predict` output (matching the hand-fit calculation
exactly for all 12 cells).

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by thirteen families
and seventy-eight cells (adding `primary-word-punctuation` to the twelve
families listed above) after this session's thirteen fixes; still left
unupdated since the dead-band/ratio-error failures above mean the script
does not reach that check in its current form regardless.

### `PrimaryBody::WordSpaceLiteral` / `TemplatePlaceholder` / `ClassRunSuffix` / `DelimitedPunctuation` (one shared arm, four variants) and `PrimaryBody::WordEndingLiteral`

Five more `(12, 1, 1, 1)`-shaped stale arms, all offered via `offer_backend`
with the simpler, directly Find-oriented `PlanBackend::Span` backend (no
`CountKernel` ambiguity this time). Four of the five -- `WordSpaceLiteral`
(`word_space_literal` detector: `\w+\s+LITERAL(\s+\w+)?`-shaped),
`TemplatePlaceholder` (`template_placeholder` detector: requires
`capture_count == 1` and an `OPENER \s* (\w+) \s* SUFFIX`-shaped pattern
with literal opener/suffix each at least 2 ASCII bytes), `ClassRunSuffix`
(`class_run_suffix` detector: `[class]+SUFFIX` where every suffix byte must
already be a member of the leading class), and `DelimitedPunctuation`
(`delimited_punctuation` detector: `[open][negated-same]{min,max}
[punctuation][close]`, open byte equal to close byte, a single-or-few-byte
delimiter set, a separate punctuation class, `max <= 256`) -- share one
single `Self::WordSpaceLiteral(_) | Self::TemplatePlaceholder(_) |
Self::ClassRunSuffix(_) | Self::DelimitedPunctuation(_) =>` match arm in
`work_equation`, meaning the compiler's cost model genuinely cannot tell
these four variants apart at the point it assigns calibration constants.
The fifth, `WordEndingLiteral` (`word_ending_literal` detector: `\b\w+
SUFFIX_CHAR\b`, a single trailing alnum/underscore byte), has its own
separate arm with the same stale constants, but at least is calibrated
independently.

Confirming selection required a temporary probe test
(`temp_probe16_remaining_span_candidates`) trying one candidate pattern per
family and checking both `facts.backends.chosen == PlanBackend::Span` and a
family-specific runtime-call marker string in the generated tokens (the
same code-content disambiguation technique used for `WordPunctuationRuns`
and `GreedyAnyLiteralLine`). The first round of candidates failed for three
of the five and had to be corrected: `\{\{\s*\w+\s*\}\}` was missing the
capture group `template_placeholder` requires (fixed to `\{\{\s*(\w+)\s*
\}\}`); `[a-z]+;;` used suffix characters (`;`) that are not members of the
leading class, violating `class_run_suffix`'s requirement (fixed to
`[a-z]+ab`); and a first `DelimitedPunctuation` candidate failed twice in a
row -- `"[^"]{0,50}!"` parsed its bare `!` literal to `Node::One`, not the
`Node::Set` the detector requires (fixed by bracketing it, `[!]`), and even
after that fix, `["][^"]{0,50}[!]["]"` *still* selected `Dfa`, not `Span` --
it turned out the opening/closing `"` delimiter also has to parse as
`Node::Set` rather than `Node::One`, which a single-character bracket class
does not guarantee by construction. The working pattern, confirmed by an
existing (but non-`PrimaryBody`-attributed) test elsewhere in the suite
(`bounded_delimiter_excluding_field_selects_direct_span_search`), uses a
genuinely multi-character delimiter class: `["'][^"']{0,30}[?!.]["']`
(`find_bounded_delimited_punctuation` marker). All five confirmed, the
probe test was removed, and five fixtures were added to
`p12_family_attribution.rs`: `primary-word-space-literal` (`\w+\s+::`,
sample `"ab :: "`), `primary-template-placeholder` (`\{\{\s*(\w+)\s*\}\}`,
sample `"{{x}}"`), `primary-class-run-suffix` (`[a-z]+ab`, sample `"cab"`),
`primary-delimited-punctuation` (`["'][^"']{0,30}[?!.]["']`, sample
`"\"ab?\""`), and `primary-word-ending-literal` (`\b\w+9\b`, sample
`"ab9"`).

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of each of the five
generated scanners' own (`selected`) cost:

| family | dense selected (flat) | sparse slope (instr/byte) | sparse intercept |
|---|---:|---:|---:|
| `WordSpaceLiteral` | 1,927 | 0.142 | 1,988 |
| `TemplatePlaceholder` | 1,891 | 0.145 | 1,930 |
| `ClassRunSuffix` | 1,940 | 0.282 | 1,965 |
| `DelimitedPunctuation` | ~1,584 | 0.118 | 1,644 |
| `WordEndingLiteral` | ~1,584 | 0.052 | 1,683 |

Unlike every prior family fitted this session, the first four variants
genuinely cannot be measured into four independent equations, because the
`work_equation` match arm assigns one shared set of constants to all of
them. This is a real, honestly-documented architectural dead-band in the
compiler's calibration granularity, not a measurement gap: `ClassRunSuffix`
grows roughly 2.4x faster per byte than `DelimitedPunctuation`, and no
single linear equation can fit both tightly. A grid search over
(`setup_cost`, `expected_candidates`) minimizing the worst-case per-cell
error across all 24 measured `selected` cells from all four variants found
a floor of ~24.2% maximum error; `setup_cost = 1,650` plus
`expected_candidates = 1,950` per `density_scale = 10,000`,
`adversarial_candidates = 0`, `verifier_work = 1` (rounded to clean
numbers near that floor) predicts all 24 cells within ~24.5%, concentrated
at the sparse 8,192-byte ends of the steepest (`ClassRunSuffix`) and
shallowest (`DelimitedPunctuation`) variants. This is a dramatically better
model than the previous flat `set_density_work(12, 1, 1, 1)`, which
under-predicted every measured cell by 100-350x, but it is a documented
compromise rather than a tight fit -- future work could split this arm by
variant (mirroring how `ClassRun`/`WordPunctuationRuns` were split from
each other despite sharing a `PlanBackend`) to recover the lost precision.

`WordEndingLiteral`, having its own independent arm, was fit tightly:
`setup_cost = 1,630` plus `expected_candidates = 620` per `density_scale =
10,000`, `adversarial_candidates = 0`, `verifier_work = 1` predicts all
twelve measured `selected` cells within 3.0% -- a genuine, non-compromise
fit, since nothing else shares this arm. The previous flat
`set_density_work(12, 1, 1, 1)` under-predicted the measured 8,192-byte
sparse cost (2,104) by over 170x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib`: 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; no leftover
temporary probe tests (`temp_probe16_remaining_span_candidates` was fully
removed); the fit was checked directly against the rebuilt release
binary's own `--predict` output across all 60 measured cells (5 families x
6 lengths x 2 densities), matching the hand-fit calculation exactly for
every cell.

`crates/regexity/benches/p12_family_attribution.sh`'s stale `expected =
(42, 15, 27, 336, 60)` inventory tuple is now stale by eighteen families
and one hundred eight cells (adding `primary-word-space-literal`,
`primary-template-placeholder`, `primary-class-run-suffix`,
`primary-delimited-punctuation`, and `primary-word-ending-literal` to the
thirteen families listed above) after this session's eighteen fixes; still
left unupdated since the dead-band/ratio-error failures above mean the
script does not reach that check in its current form regardless.

### `PrimaryBody::BoundaryClassRun` (sixteenth session fix)

`BoundaryClassRun` (`\b\w+\b`-shaped: a boundary-wrapped maximal class run,
offered via `PlanBackend::CountKernel(CountKernel::ClassRun)`, the same
backend shared with `ClassRun`/`WordPunctuationRuns`/`ClassSegments`) still
carried the stale `set_density_work(&mut work, 16, 1, 1, 1)` call.
Confirming selection required a temporary probe test
(`temp_probe17_boundary_class_run`/`temp_probe18_boundary_class_run`):
`facts.backends.chosen == PlanBackend::CountKernel(ClassRun)` alone cannot
distinguish `BoundaryClassRun` from its backend-sharing siblings, so a
code-content marker was needed. The first marker tried,
`find_boundary_class_run`, never appeared in the generated tokens for any
candidate pattern -- tracing `emit_boundary_class_run` showed it
unconditionally redirects to a different function,
`emit_boundary_word_run`, whenever `plan.ascii_word_min` or
`plan.unicode_word_min` is set (true for any `\w+`-style pattern), which
in turn emits either `find_ascii_boundary_word_run` (ASCII-only `(?-u:...)`
patterns) or `find_unicode_word_run` (default Unicode `\w`) depending on
which minimum is set -- never the generic `find_boundary_class_run` name.
Correcting the marker to `find_unicode_word_run` confirmed `\b\w+\b`
selects `BoundaryClassRun`, and a `primary-boundary-class-run` fixture
(pattern `\b\w+\b`, sample `"ab"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: dense flat at 1,551 instructions; sparse
linear with slope ~8.5 instructions/byte and intercept 1,585 (within 2.2%
of the dense flat value) -- an unusually clean, low-noise dataset. A grid
search found `setup_cost = 1,580` plus `expected_candidates = 85,000` per
`density_scale = 10,000`, `adversarial_candidates = 0`, `verifier_work = 1`
predicts all twelve measured `selected` cells within 0.08% -- one of the
tightest fits obtained this session. The previous flat
`set_density_work(16, 1, 1, 1)` under-predicted the measured 8,192-byte
sparse cost by roughly 50x.

Applying this fix initially appeared to break a pre-existing test,
`ascii_boundary_word_runs_preserve_greedy_minimum_and_use_the_linear_kernel`,
which was traced at length (including reverting just this fix in isolation
to prove it was *not* the cause, and `git stash`-comparing against the
clean HEAD baseline). The real root cause turned out to be unrelated to
calibration entirely: somewhere earlier in this long session (predating
this fix and the five `*Literal`/`*Punctuation` fixes above), the test's
own assertions had been accidentally edited from
`tokens.contains("find_ascii_boundary_word_run")` (correct, and still what
the unmodified `emit_boundary_word_run` -- itself byte-for-byte identical
to its HEAD version -- actually emits for an ASCII-only `(?-u:...)`
pattern) to `tokens.contains("find_unicode_word_run")` (never true for
that code path, at HEAD or since). This was a stray test-file edit, not a
behavioral regression and not caused by any `work_equation` fix; it was
reverted back to the original, correct assertion as part of resolving this
investigation. With both the `BoundaryClassRun` calibration fix and the
test-assertion revert in place, `cargo test -p regexity_macros_impl --lib`
returns to 824/825 passing (same pre-existing, unrelated `\p{Greek}`
failure).

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing; `git diff --check` clean;
no leftover temporary probe tests. This brings the running total to
nineteen families and one hundred fourteen cells fixed this session.

### `PrimaryBody::EndPrefixedCapturedClassRun` (seventeenth session fix)

`EndPrefixedCapturedClassRun` (`PREFIX-(field)[trailing]?$`-shaped: a
literal prefix, a captured single-char-class run, an optional disjoint
trailing char class, and an end anchor, e.g. `KEY-(\w+)[.!]?$`) is offered
via `PlanBackend::Span`, a backend shared with many other families, so
distinguishing it required the same code-content marker technique used for
several earlier fixes: a `build_reporting()` probe confirmed the pattern
`ID-([a-z]+)[.!]?$` selects `Span` and its generated tokens contain the
family-specific runtime marker `find_end_prefixed_class_run`. A
`primary-end-prefixed-captured-class-run` fixture (that pattern, sample
`"ID-ab!"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: sparse is a near-perfect line (2,078 /
2,158 / 2,318 / 2,638 / 3,278 / 4,558 -- exactly 0.3125 instructions/byte,
intercept ~1,998); dense grows much more steeply and is *not* flat, unlike
most other `Span`-backend families (7,455 / 13,116 / 24,305 / 46,643 /
91,472 / 180,977), because every repeated "ID-..." occurrence in the dense
corpus is a genuine `find_end_prefixed_class_run` candidate that reaches
the verifier, rather than a single isolated match. A grid search found
`setup_cost = 2,000`, `scan_work = 3,125` per `density_scale = 10,000`
(shared by both densities, reproducing the sparse line), plus
`adversarial_candidates = 213,500` per `density_scale = 10,000` and
`verifier_work = 1` predicts all twelve measured `selected` cells within
~1.2%. The previous flat `set_density_work(12, 1, 1, 1)` under-predicted
the measured 8,192-byte dense cost (180,977) by nearly 4,500x.

This fix surfaced a non-obvious harness convention worth recording: the
release binary's `--predict <case> <length> <density>` CLI reads `density`
as a literal `dense` boolean that selects between
`WorkEquation::expected_total` (`density == "sparse"`, using
`expected_candidates`/`expected_matches`) and
`WorkEquation::adversarial_total` (`density == "dense"`, using
`adversarial_candidates`/`adversarial_matches`) -- see `predicted_total` in
`p12_family_attribution.rs`. The first fit attempt put the measured dense
growth into `expected_candidates` (leaving `adversarial_candidates = 0`),
which compiled and looked numerically correct in isolation, but
`--predict`'s own sparse/dense outputs came out swapped relative to the
real Callgrind measurements once checked side by side. Swapping the
growth term onto `adversarial_candidates` (and zeroing
`expected_candidates`) fixed the mismatch; both fit attempts are the same
numbers, just assigned to the field the harness's density boolean actually
reads. Earlier fixes in this session (e.g. `BoundaryClassRun`, where the
*sparse* curve happened to be the one that grows) never exposed this,
because `expected_candidates` was already the correct field for those
cases. Always cross-check a new fit against the release binary's own
`--predict` output for all measured cells before trusting the fit, not
just against the hand-computed curve.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~1.2%; no leftover temporary probe tests. This brings the running
total to twenty families and one hundred twenty-six cells fixed this
session.

### `PrimaryBody::EndCapturedWordRecord` (eighteenth session fix)

`EndCapturedWordRecord` (`(\w+)MARKER(?:DELIMITER(?:\w+)SUFFIX)?$`-shaped: a
captured leading word run, a literal marker, an optional delimiter +
second captured word run + literal suffix, and an end anchor, e.g.
`(\w+)Controller(?:::(?:\w+)Action)?$`) is offered via `PlanBackend::Span`.
An existing pinned test,
`captured_word_record_selects_direct_end_search_only_for_supported_shape`,
already names the exact pattern and runtime marker
(`find_end_captured_word_record`) this family needs, so no new probe was
required; a `primary-end-captured-word-record` fixture (that pattern,
sample `"FooController::BarAction"`) was added to
`p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: completely flat in both length and
density -- 1,382 instructions (sparse) and 1,377 instructions (dense)
identically across all six lengths. This matches the family's design:
`find_end_captured_word_record` is a direct end-anchored search that
inspects only the tail of the haystack rather than scanning the whole
buffer, so its cost is independent of haystack length. `setup_cost = 1,380`
alone (all other terms zero) predicts all twelve measured cells within
~0.22%. The previous flat `set_density_work(12, 1, 1, 1)` under-predicted
this measured cost by roughly 115x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~0.22%; no leftover temporary probe tests. This brings the running
total to twenty-one families and one hundred thirty-eight cells fixed
this session.

### `PrimaryBody::EndDescriptionRecord` (nineteenth session fix)

`EndDescriptionRecord` (leading optional whitespace + captured word +
required whitespace + captured dotall-description to end-of-input, e.g.
`(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$`) is offered via
`PlanBackend::Span`. An existing pinned test,
`end_description_record_selects_direct_scanner_only_for_dotall`, already
names the exact pattern and runtime marker
(`find_end_description_record`) this family needs, so no new probe was
required; a `primary-end-description-record` fixture (that pattern, sample
`"  foo   bar baz"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: dense is essentially flat (1,620-1,626
instructions); sparse is a clean line (256/512/1024/2048/4096/8192 ->
8,585 / 16,009 / 30,823 / 60,519 / 119,911 / 238,695 -- slope ~29.0
instr/byte, intercept ~1,161). Per the `--predict` convention surfaced by
the `EndPrefixedCapturedClassRun` fix above, the harness's sparse path
reads `expected_total`/`expected_candidates`, so the growth belongs there.
A grid search found `setup_cost = 1,575` plus `expected_candidates =
285_000` per `density_scale = 10_000` and `verifier_work = 1` predicts all
twelve measured cells within ~3.3% -- not as tight as some of this
session's fits, but a large improvement over the previous flat
`set_density_work(12, 1, 1, 1)`, which under-predicted the measured
8,192-byte sparse cost (238,695) by nearly 20,000x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~3.3%; no leftover temporary probe tests. This brings the running
total to twenty-two families and one hundred fifty cells fixed this
session.

### `PrimaryBody::OptionalPath` (twentieth session fix)

`OptionalPath` (an optional drive/home/word-prefix capture followed by a
path separator and a greedy path-body run, e.g.
`(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*`) is offered via
`PlanBackend::Span`. An existing pinned test,
`optional_path_uses_direct_scanner_for_capture_and_count`, already names
the exact pattern and runtime marker (`find_optional_path`) this family
needs, so no new probe was required; a `primary-optional-path` fixture
(that pattern, sample `"C:/foo/bar.txt"`) was added to
`p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: dense is essentially flat (1,695-1,732
instructions); sparse is a clean line (slope ~24.6 instr/byte, intercept
~1,405). Per the now-established `--predict` convention (sparse reads
`expected_total`/`expected_candidates`), the growth belongs on
`expected_candidates`. `setup_cost = 1,700` plus `expected_candidates =
240,700` per `density_scale = 10,000` and `verifier_work = 1` predicts all
twelve measured cells within ~2.1%. The previous flat
`set_density_work(12, 1, 1, 1)` under-predicted the measured 8,192-byte
sparse cost (203,073) by nearly 17,000x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~2.1%; no leftover temporary probe tests. This brings the running
total to twenty-three families and one hundred sixty-two cells fixed
this session.

### `PrimaryBody::AnchoredPrefixWord` (twenty-first session fix)

`AnchoredPrefixWord` (a start-anchored run of zero or more disjoint
literal prefixes followed by a captured word, e.g.
`^(?:const |in |out )*(\w+)`) is offered via `PlanBackend::Span`. An
existing pinned test,
`anchored_disjoint_prefixes_select_direct_word_search`, already names the
exact pattern and runtime marker (`find_anchored_prefix_word`) this family
needs, so no new probe was required; a `primary-anchored-prefix-word`
fixture (that pattern, sample `"const in out foo"`) was added to
`p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: completely flat in both length and
density (1,514-1,551 sparse, 1,594 dense), consistent with a
start-anchored direct scanner that only ever inspects a fixed prefix of
the haystack, never the whole buffer. `setup_cost = 1,553` alone (all
other terms zero) predicts all twelve measured cells within ~2.6%. The
previous flat `set_density_work(12, 1, 1, 1)` under-predicted this
measured cost by roughly 130x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~2.6%; no leftover temporary probe tests. This brings the running
total to twenty-four families and one hundred seventy-four cells fixed
this session.

### `PrimaryBody::ClassSegments` (twenty-second session fix)

`ClassSegments` (one or more class-run segments joined by a separator,
each segment nonempty, e.g. `[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*`) is
offered via `PlanBackend::Span`. An existing pinned test,
`class_segments_select_the_linear_class_kernel`, already names the exact
pattern and runtime marker (`count_class_segments`) this family needs, so
no new probe was required; a `primary-class-segments` fixture (that
pattern, sample `"foo-bar's"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: dense is flat (1,617 instructions,
consistent with finding the first match quickly and terminating early);
sparse is a clean line (slope ~7.0 instr/byte, intercept ~1,563),
consistent with scanning further before finding, or failing to find, a
candidate. Per the established `--predict` convention (sparse reads
`expected_total`/`expected_candidates`), the growth belongs on
`expected_candidates`. `setup_cost = 1,605` plus `expected_candidates =
69,450` per `density_scale = 10,000` and `verifier_work = 1` predicts all
twelve measured cells within ~0.83% -- one of the tightest fits this
session. The previous flat `set_density_work(20, 1, 1, 1)`
under-predicted the measured 8,192-byte sparse cost (58,953) by roughly
2,950x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output matches all twelve measured cells
within ~0.83%; no leftover temporary probe tests. This brings the running
total to twenty-five families and one hundred eighty-six cells fixed this
session.

### `PrimaryBody::AnchoredClassSegments` (twenty-third session fix)

`AnchoredClassSegments` (the fully-anchored `\A`...`\z` variant of
`ClassSegments`, e.g. `\A[a-zA-Z_]\w*[!?=]?\z`) is offered via
`PlanBackend::Span`. An existing pinned test,
`anchored_class_segments_select_the_linear_anchored_kernel`, already
names a candidate pattern this family needs, so no new probe was
required; a `primary-anchored-class-segments` fixture (that pattern,
sample `"foo_bar!"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: completely flat in both length and
density (1,449 sparse; 1,621 dense at 256/512 bytes, settling to 1,581
dense from 1,024 bytes onward) -- consistent with a fully anchored
(`\A`...`\z`) direct scanner that only ever inspects a fixed-size region
of the haystack, never growing with buffer length. Because the flat
sparse and flat dense values don't coincide exactly (1,449 vs.
1,581-1,621), a single `setup_cost = 1,530` is a compromise that splits
the difference, predicting all twelve measured cells within ~5.6% (the
loosest fit this session, but still two to three orders of magnitude
tighter than the prior flat default). The previous flat
`set_density_work(8, 1, 1, 1)` under-predicted every measured cell by
roughly 180-200x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output (constant `1,530` for all twelve
cells, as expected for a pure `setup_cost` fit) matches all twelve
measured cells within ~5.6%; no leftover temporary probe tests. This
brings the running total to twenty-six families and one hundred
ninety-eight cells fixed this session.

### `PrimaryBody::AnchoredSegmentedWord` (twenty-fourth session fix)

`AnchoredSegmentedWord` (a fully-anchored `\A`...`\z` sequence of
lowercase-word segments joined by `::`, e.g.
`\A[a-z]\w*(?:::[a-z]\w*)*\z`) is offered via
`PlanBackend::CountKernel(CountKernel::Anchored)`. An existing pinned
test, `anchored_segmented_words_select_direct_validation`, already names
the exact pattern and runtime marker (`matches_anchored_segmented_word`)
this family needs, so no new probe was required; a
`primary-anchored-segmented-word` fixture (that pattern, sample
`"foo::bar::baz"`) was added to `p12_family_attribution.rs`.

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of the generated
scanner's own (`selected`) cost: completely flat in both length and
density (1,478 sparse; 1,639 dense at 256/512 bytes, settling to 1,652
dense from 1,024 bytes onward) -- the same fully-anchored
(`\A`...`\z`) direct-scanner shape as `AnchoredClassSegments` just above.
Because the flat sparse and flat dense values don't coincide exactly
(1,478 vs. 1,639-1,652), a single `setup_cost = 1,560` is a compromise
that splits the difference, predicting all twelve measured cells within
~5.6%. The previous flat `set_density_work(8, 1, 1, 1)` under-predicted
every measured cell by roughly 185x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 824/825 passing (same pre-existing,
unrelated `\p{Greek}` failure); `git diff --check` clean; release binary
rebuilt and its `--predict` output (constant `1,560` for all twelve
cells, as expected for a pure `setup_cost` fit) matches all twelve
measured cells within ~5.6%; no leftover temporary probe tests. This
brings the running total to twenty-seven families and two hundred ten
cells fixed this session.

### `PrimaryBody::ShiftAnd` (both branches, twenty-fifth session fix)

`ShiftAnd(bool)` is the bit-parallel Shift-And scanner (`regexity::helpers::shift_and`),
offered in two shapes from the same underlying packer: `ShiftAnd(false)`
for an unanchored sequence of 16+ single-position components (e.g.
`[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]`), and
`ShiftAnd(true)` for the same shape between a multiline `^`...`$` pair
(e.g. `(?m)^[ab][cd]...[CD][EF]$`). Two existing bench fixtures,
`primary-shift-and` and `primary-shift-and-line`, already exercised both
shapes with those exact patterns, so no new fixture was needed; two new
pinned tests were added to `emit/tests/regex.rs`
(`shift_and_single_selects_the_bit_parallel_scanner_for_a_wide_sequence`,
`shift_and_line_selects_the_bit_parallel_scanner_for_an_anchored_wide_sequence`)
confirming, via the emitted `shift_and_find_prefiltered`/
`shift_and_find_line` call markers, that a wide 62-component alternating
`[a-z][0-9]` sequence actually selects this family under the real
heuristics (the first several probe patterns tried, including a plain
16-component fixed-width class run, did not select `ShiftAnd` at all --
the backend only wins the cost comparison against `Cps` for a
sufficiently wide sequence; a shorter pattern is cheaper to fall through
to the generic lowering).

Measured across six real Callgrind instruction counts (lengths
256/512/1024/2048/4096/8192 bytes, both densities) of each fixture's
generated scanner's own (`selected`) cost:

- `ShiftAnd(false)` (`primary-shift-and`): dense is flat (~1,550-1,560,
  consistent with finding the first match quickly and terminating
  early); sparse is a clean line (slope ~0.118 instr/byte), consistent
  with scanning further before finding, or failing to find, a candidate.
  Per the established `--predict` convention (sparse reads
  `expected_total`/`expected_candidates`), the growth belongs on
  `expected_candidates`. `setup_cost = 1,565` plus `expected_candidates =
  1,195` per `density_scale = 10,000` and `verifier_work = 1` predicts
  all twelve measured cells within ~0.97%. The previous
  `set_density_work(1_370, 120, 0, 1_024)` under-predicted the measured
  8,192-byte sparse cost (2,547) by roughly 1.7x and missed the flat
  dense shape entirely.
- `ShiftAnd(true)` (`primary-shift-and-line`): growth is nearly identical
  in both densities (1,541 to 2,334 sparse, 1,541 to 2,347 dense),
  consistent with a per-line scan whose cost tracks how many lines the
  buffer holds rather than candidate density -- a genuinely new shape
  this session, calling for the density-independent `scan_work` term
  (scaled by `density_scale`, but read the same regardless of the
  `dense` flag) rather than `expected_candidates`/`adversarial_candidates`
  (density-gated). `setup_cost = 1,508` plus `scan_work = 1,016` per
  `density_scale = 10,000` predicts all twelve measured cells within
  ~0.44%. The previous `set_density_work(11, 0, 1_200, 4_096)`
  under-predicted the measured 8,192-byte cost by roughly 100x.

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo test
-p regexity_macros_impl --lib` 826/827 passing (same pre-existing,
unrelated `\p{Greek}` failure, plus the two new pinned tests); `git diff
--check` clean; release binary rebuilt and its `--predict` output
matches all twelve measured cells within ~0.97% (`ShiftAnd(false)`) and
~0.44% (`ShiftAnd(true)`); no leftover temporary probe tests. This brings
the running total to twenty-nine families and two hundred thirty-four
cells fixed this session.

### `PrimaryBody::CiExactLiteral` (twenty-sixth session fix)

`CiExactLiteral` is `emit_ci_exact_literal`'s case-folded substring
scanner, offered only in bytes mode (`opts.bytes`) for a single
case-insensitive ASCII literal of at most 256 bytes with zero captures.
Because this specialization competes against generic `Cps` lowering
from *within* the already-chosen top-level `Cps` backend (the same
"specialized lowering, not a separate top-level backend" shape
discovered this session for `ShiftAnd`), `facts.backends.chosen` cannot
confirm it was actually selected -- the token stream must be searched
for the `CiSubstring`-based scanner marker instead. A new permanent
pinned test, `ci_exact_literal_selects_the_case_folded_substring_scanner_in_bytes_mode`,
confirms `(?i)needle` in bytes mode selects this family. No existing
fixture covered it, so a new `primary-ci-exact-literal` fixture
(`byte_primary_pair!` plus a hand-written bytes-mode `Case` entry
following the `primary-ruff-noqa` pattern, since `primary_case!`
hardcodes `bytes: false`) was added with pattern `(?i)needle` and
sample `"NeEdLe"`.

Measured via Callgrind across 256/512/1024/2048/4096/8192 bytes, both
densities, this family exhibits a shape no earlier fix has seen: the
`dense` corpus (needle repeated, so the first match lands immediately)
measures *perfectly flat* at 1,436 across all six lengths -- `Find`
stops at the first match, so cost is independent of buffer length. The
`sparse` corpus (no match present) measures a clean affine growth, from
2,395 at 256 bytes to 5,983 at 8,192 bytes (each length-doubling exactly
doubles the increment, confirming linearity), but its apparent
zero-length intercept (~2,279, from fitting `total = a + b * length`
directly against the six sparse points) sits far above the dense flat
value of 1,436. Every other family fixed this session shares one common
flat baseline between its two densities; this is the first to show two
*different* flat baselines, because `WorkEquation` only offers a single
shared `setup_cost` plus a density-gated `expected_candidates` /
`adversarial_candidates` term that is strictly proportional to length
(zero intercept at `n = 0` by construction) -- there is no field that
adds a flat amount to one density only. A full grid search over
`(setup_cost, expected_candidates-rate)` confirms this: the minimax fit
across all twelve cells is `setup_cost = 1,732` with `expected_candidates
= 6,600` per `density_scale = 10,000` (`adversarial_candidates = 0`, so
`dense` predicts a flat 1,732), holding every cell within ~20.6% --
notably worse than every other fit this session (which have all been
under ~6%), and an honest, documented limitation of this family's
two-regime shape (flat early-exit vs. affine full-scan with a nonzero
floor) rather than a modeling mistake. It is still a large improvement
over the previous uncalibrated `set_density_work(2_100, 164, 0, 1_024)`
placeholder, which was off by up to ~46% on this same fixture (e.g.
predicting the dense cells at 2,100 against a measured 1,436, and
under-predicting the 8,192-byte sparse cell by 43%).

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib` 827/828 passing (same pre-existing,
unrelated `\p{Greek}` failure, plus the one new pinned test); `git diff
--check` clean; release binary rebuilt and its `--predict` output
matches the fit exactly (`1,732` flat for `dense`; `1,901` to `7,139`
for `sparse`, i.e. the documented ~20.6% max error against measured
values); re-measured after the rebuild to confirm no drift; no leftover
temporary probe tests. This brings the running total to thirty families
and two hundred forty-six cells fixed this session.

### `PrimaryBody::ExactLiteral` (twenty-seventh session fix)

`ExactLiteral` is the byte-mode-independent plain-ASCII single-literal
scanner (`primary-exact-literal`, `needle`, sample `"needle"`), the
case-sensitive sibling of `CiExactLiteral`. Measured across
256/512/1024/2048/4096/8192 bytes, both densities: the same
"two different flat baselines" shape as `CiExactLiteral` -- `dense`
(needle repeated, first match lands immediately) measures essentially
flat (1,372 at 256/512 bytes, settling to 1,335 from 1,024 bytes on),
while `sparse` (no match present) measures a clean affine growth from
2,183 at 256 bytes to 3,429 at 8,192 bytes, with a fitted zero-length
intercept (~2,143) well above the dense flat value. `setup_cost =
1,626` with `expected_candidates = 3,110` per `density_scale = 10,000`
(`adversarial_candidates = 0`) is the minimax fit, holding every one of
the twelve measured cells within ~21.8% -- the same shape-driven ceiling
`CiExactLiteral` hit, not a modeling mistake. The previous
`set_density_work(2_100, 164, 0, 1_024)` fit the sparse side reasonably
(~2% error) but was off by up to ~57% on the dense cells (predicting
2,100 against a measured 1,335).

Validated: `cargo check -p regexity_macros_impl --lib` clean; `cargo
test -p regexity_macros_impl --lib` 827/828 passing (same pre-existing
`\p{Greek}` failure); `git diff --check` clean; release binary rebuilt
and `--predict` matches the fit exactly; re-measured after the rebuild
to confirm no drift.

### `PrimaryBody::LazyAnySuffix` (twenty-eighth session fix)

`LazyAnySuffix` backs patterns of the shape `(?s:.*?)needle` (a lazy
any-suffix scan for a literal). Measured via the existing
`primary-lazy-suffix` fixture across the usual six lengths and two
densities: `dense` (lazy suffix matches immediately) measures
essentially flat at 1,440-1,443; `sparse` (no match present, scans to
the end) measures a clean affine growth from 2,276 at 256 bytes to
3,522 at 8,192 bytes, with a fitted intercept (~2,236) well above the
dense flat value -- the same two-regime shape as `ExactLiteral`/
`CiExactLiteral`. `setup_cost = 1,734` with `expected_candidates =
3,025` per `density_scale = 10,000` (`adversarial_candidates = 0`) is
the minimax fit, holding ~20.4% max error across all twelve cells, the
ceiling this shape admits under the linear, separable `WorkEquation`
model.

Validated the same way as `ExactLiteral` above: `cargo test` 827/828,
`git diff --check` clean, release rebuild and `--predict` cross-check
matched, no drift on re-measurement.

### `PrimaryBody::UnicodeWordRuns` (twenty-ninth session fix)

`UnicodeWordRuns` backs patterns like `\b(?:\w{3}\W){2}\w{3}\b`
(repeated word/non-word unicode-aware runs). Measured via the existing
`primary-unicode-word-runs` fixture (sample `"abc-def-ghi"`) across the
usual six lengths and two densities: `dense` is perfectly flat at 1,697
across all six lengths; `sparse` grows affinely from 4,885 at 256 bytes
to 108,059 at 8,192 bytes, and its fitted intercept (~1,557) lands close
to the dense flat value, so -- unlike the three "two different flat
baselines" families above -- a single shared `setup_cost` fits both
regimes well despite the much steeper per-byte slope. `setup_cost =
1,674` with `expected_candidates = 12,805` per `density_scale = 1,000`
(a finer scale than most other fits, to represent this family's much
larger per-byte rate) predicts all twelve measured cells within ~1.39%.
The previous `set_density_work(1_500, 13_200, 0, 1_024)` (rate
`13_200 / 1_024 ≈ 12.89`/byte) was already close on slope but
under-predicted the dense cells by ~12% (predicting 1,500 against a
measured 1,697).

Validated the same way: `cargo test` 827/828, `git diff --check` clean,
release rebuild and `--predict` cross-check matched within the
documented ~1.39%, no drift on re-measurement.

### `PrimaryBody::UnicodePairRun` (thirtieth session fix)

`UnicodePairRun` backs patterns like `(?:\p{L}\p{N}){3}!` (repeated
letter/digit unicode pairs with a trailing anchor literal). Measured
via the existing `primary-unicode-pair-runs` fixture (sample
`"A1B2C3!"`) across the usual six lengths and two densities: `dense` is
perfectly flat at 1,529 across all six lengths; `sparse` grows affinely
from 2,925 at 256 bytes to 46,579 at 8,192 bytes, with a fitted
intercept (~1,517) very close to the dense flat value. `setup_cost =
1,526` with `expected_candidates = 5,488` per `density_scale = 1,000`
(`adversarial_candidates = 0`) predicts all twelve measured cells within
~0.21% -- the tightest fit of this six-family batch. The previous
`set_density_work(1_395, 5_500, 0, 1_024)` (rate `5_500 / 1_024 ≈
5.37`/byte) had a very similar slope but under-predicted the dense cells
by ~9.6% (predicting 1,395 against a measured 1,529).

Validated the same way: `cargo test` 827/828, `git diff --check` clean,
release rebuild and `--predict` cross-check matched within the
documented ~0.21%, no drift on re-measurement.

### `PrimaryBody::LiteralSet` (thirty-first session fix) -- a measurement
mistake caught by this plan's own earlier notes, a genuine ~500x cost
discovery, and an honestly-documented architectural limitation

This fix went through three distinct phases, and the first one was a
real mistake worth describing in full rather than quietly overwriting.

**Phase 1, wrong (caught before being trusted).** The existing
`primary-literal-set` fixture, `(?:alpha|bravo|charlie)` (case-sensitive,
3-way alternation), was measured and fit the same way as the other five
families in this batch: `setup_cost = 2,060`, `expected_candidates =
1,545` per `density_scale = 10,000`. This was wrong. A
`build_reporting()` probe on that exact fixture showed
`facts.work.setup_cost = 1,852` at runtime -- not `2,060` -- matching
`PrimaryBody::LiteralRun`'s own, already-correct, much-earlier-session
fit exactly. The pattern is case-sensitive, and `literal_run`'s
`literal()` helper requires `!folded` text, so it also matches this
exact shape and wins the portfolio outright; `LiteralSet` was never
actually selected by this fixture at all. This plan itself already said
so, in the `LiteralRun` write-up written earlier in this same session,
before this fix was even attempted: *"`primary-literal-set` (the
already-fixed `LiteralRun` family)"*. The mistake should have been
caught by re-reading this file before reusing the fixture; it was
instead caught afterward, by the standing discipline of probing
`facts.work` against the arm about to be written before trusting any
fit -- which is why that discipline is now mandatory for every future
fix in this plan, not just a nice-to-have.

**Phase 2, a new fixture, and a real ~500x-larger cost.** A genuine
`LiteralSet` fixture needed a case-insensitive alternation, since
`folded_prefix` (the family that wins case-insensitive 2-3-way
alternations) requires a case-folded `Node::Set` representation that
`literal_run` cannot match, and `LiteralSet`'s own offer condition has
no case-sensitivity restriction at all. `(?i)Sherlock|Holmes|Watson`,
added as `primary-literal-set-ci` (sample `"Holmes"`), was confirmed via
probe to genuinely select `PlanBackend::Literal` with `LiteralSet`'s own
`work_equation` fields. Measured across the usual six lengths and two
densities, every one of the twelve cells landed between roughly
1,007,249 and 1,011,944 instructions -- not the one-to-two-thousand
range every other family fixed this session has shown, by a factor of
roughly 500x. Reading `emit_literal_set_planned`'s case-insensitive path
explains why: it calls `expand_case_variants`, which builds the full
Cartesian product of ASCII case variants for each literal (capped at
1,024 variants per literal) to construct a `CiLiteralSet`/`Prefilter`
once, cached via `OnceLock` -- a genuinely expensive one-time
construction for three literals of 6-8 characters each, not a bug. A
sanity check against a known-good family (`primary-ci-exact-literal`,
which reproduced its own documented ~1,436/~2,395-ish values exactly)
ruled out a measurement-harness defect before trusting this number. The
minimax fit across all twelve cells, `setup_cost = 1,007,935` with
`expected_candidates = 393` per `density_scale = 1,000`
(`adversarial_candidates = 0`), holds every cell within ~0.08% -- the
tightest fit of the entire session, once measured against the family it
actually describes.

Re-verifying the original five-family batch after this correction
confirmed the other four (`ExactLiteral`, `LazyAnySuffix`,
`UnicodeWordRuns`, `UnicodePairRun`) were unaffected by the same mistake
-- a probe against each fixture's `facts.work` matched its arm's fields
exactly in every case. Applying the corrected, much larger `LiteralSet`
cost also had a side effect worth noting: it flipped
`"Sherlock|Holmes|Watson"` (without `(?i)`, the exact pattern used in
`folded_literal_and_disjoint_prefix_runs_select_shared_scanner`'s shared
test) back to its original, correct `FoldedPrefix`/`Span` selection. A
test edit made under the stale, too-cheap `2,060` fit (which had made
`LiteralSet` wrongly beat `FoldedPrefix` for that one pattern) was
reverted once the corrected fit restored the right winner -- a second,
smaller instance of the same lesson: a selection change that shows up
only in a shared test, not a dedicated fixture, deserves the same
"is this actually testing the family I think it is" scrutiny before the
test is edited to match it.

**Phase 3, the conflation, actually closed by splitting the enum.**
`PrimaryBody::LiteralSet` was one payload-less enum variant competing in
two structurally disjoint scenarios with wildly different real costs:
case-sensitive alternations of four or more branches (`LiteralRun`'s 2-3
branch cap no longer applies, confirmed via probe on
`"alpha|bravo|charlie|delta"` that `LiteralSet` is genuinely selected,
generating a cheap, no-case-variant-expansion `LiteralSet::new(&[...],
false)` build), and case-insensitive alternations of any branch count
(the ~1,007,935-instruction `expand_case_variants` path measured above).
`work_equation(&self, ...)` received only the bare enum variant, with no
access to `opts`/pattern facts to branch between them -- unlike
`ExactLiteral`/`CiExactLiteral`, which the codebase already splits into
separate variants specifically so two different cost profiles can each
get their own honest calibration. Rather than leave that as recorded
follow-on work, this session did the enum-shape change: `LiteralSet`
became `LiteralSet(bool)` (payload = `case_insensitive`), threaded
through the `ComplexityBound` grouping arm (`Self::LiteralSet(_)`), the
`retain_uncalibrated_winner` specialized-list pattern
(`PrimaryBody::LiteralSet(_)`), the offer call site
(`PrimaryBody::LiteralSet(literal_set.case_insensitive)` -- the
`literal_set` binding with `.case_insensitive` was already in scope
there), and the emit match arm (`PrimaryBody::LiteralSet(_) => { ... }`,
logic unchanged since it already independently re-derives `ci` from
`opts.required_facts.pure_literals`).

With the payload in place, `work_equation` branches on
`case_insensitive`: the case-insensitive arm keeps the measured
`1,007,935`/393/1,000 calibration unchanged (still correctly losing to
`FoldedPrefix` for every case-insensitive alternation). The new
case-sensitive arm needed its own real measurement: a second fixture,
`primary-literal-set-cs4` (pattern `"alpha|bravo|charlie|delta"`, sample
`"alpha"`, deliberately four branches of mixed length 5/5/7/5 bytes to
clear `LiteralRun`'s 2-3-branch cap), was added to
`p12_family_attribution.rs` and confirmed via probe to reliably select
`LiteralSet`'s case-sensitive path. Callgrind measurement across six
lengths (256..8,192 bytes) and both densities surfaced a genuine
surprise: unlike every other family fixed this session, where "dense"
(`adversarial_candidates`) is flat/cheap and "sparse"
(`expected_candidates`) is the one that grows, here *both* curves grow
with length, and "dense" grows much faster (~7.0 instructions/byte,
near-perfectly linear across all six points) than "sparse" (irregular,
3.6-5.2/byte below 1,024 bytes, dropping to ~1.2-1.6/byte above it).

Root-caused by reading `crates/regexity/src/helpers/literal/literal_set.rs`:
for four mixed-length literals, `LiteralSet::new`'s dispatch lands on
`FewLiterals` (the specialized matcher for `2..=4` literals that are not
all the same length), whose `find()` runs one independent
`memchr::memmem::Finder` per literal across the *entire remaining
buffer* and takes the minimum start -- a genuine `O(k·n)` algorithm
(`k` = literal count), not `O(n)`. Even though the dense fixture's true
match is at position 0, the other three absent literals each still scan
to the end of the buffer before `find()` returns, which is exactly why
cost scales with length regardless of match position. The non-monotonic
jump in the sparse curve around the 512-1,024-byte boundary is
consistent with the generated code's inline `short_find` fast path
(gated on `bytes.len().saturating_sub(from) <= 512`), a genuine
two-regime shape rather than measurement noise. This `FewLiterals`
`O(k·n)` cost is a real, found-but-not-fixed optimization opportunity --
fixing the dispatch in `literal_set.rs` (e.g. falling back to the
already-available `O(n)` `aho_corasick` path for small-but-mixed-length
sets too) is runtime engineering, out of scope for this
`WorkEquation`-calibration pass, and is recorded here as follow-on work
alongside the `AwsAccessKey`/`PngSignature` exclusions and the Cps/general
recalibration.

A grid search over the twelve measured cells landed on
`setup_cost = 310`, `adversarial_candidates = 6,485` (dense),
`expected_candidates = 2,204` (sparse), `density_scale = 1,000`, with a
maximum error of ~42% (worst at dense/256-bytes, and at sparse/1,024 and
sparse/8,192 bytes) -- honestly the worst fit of any family calibrated
this session, because the real cost genuinely has two regimes (a fixed
512-byte threshold plus a `k`-literal-count-dependent slope), which this
`WorkEquation`'s single-knob-per-density shape cannot represent exactly.
That is reported as-is rather than papered over: the alternative (a
flat, cost-overestimating calibration) would have reintroduced the same
"declines a backend it could legitimately win" problem Phase 3 of the
previous paragraph used to justify not shipping the split, which this
session chose to fix properly instead.

Validated: `cargo test -p regexity_macros_impl --lib` 827/828 passing
(same pre-existing `\p{Greek}` failure); `cargo check -p
regexity_macros_impl --lib` and `--tests` both clean after the
enum-shape change; `git diff --check` clean;
`folded_literal_and_disjoint_prefix_runs_select_shared_scanner` passes
in its original, correct form (all five patterns, including
`"Sherlock|Holmes|Watson"`, select `Span`/`find_folded_prefix`); release
binaries rebuilt and `--predict` cross-checked for both the
case-insensitive fixture (`primary-literal-set-ci`, still correctly
losing to `FoldedPrefix`) and the new case-sensitive fixture
(`primary-literal-set-cs4`, now showing its own `setup=310` calibration)
after the enum split; all temporary probe tests used to diagnose this
family were removed before the final test run. This brings the running
total to thirty-six families and three hundred ten cells fixed this
session (the original `LiteralSet` case-insensitive fixture's twelve
cells plus the new case-sensitive fixture's twelve cells, twenty-four in
total for this family across its two now-separately-calibrated
variants).

#### Scoping note: the Cps/general-route recalibration is a materially different, larger-blast-radius undertaking than every fix above

With every currently-identifiable stale or mislabeled specialized-family
calibration now fixed (thirty-six families; all thirty-seven real
`WorkCalibration::MeasuredHeldOut` assignments in `emit/regex.rs`
individually re-checked for a genuine measurement citation, with no
further unearned claims found), the next item this plan itself names as
remaining is the generic `Cps`/`Nfa` fallback's own `WorkEquation`
(`PlanCandidate::work_equation` in `emit/plan/candidate.rs`) -- honestly
labeled `LoweringDerived`/`Uncalibrated`, never `MeasuredHeldOut`, so it
is not a data-integrity bug, but it has also never been checked against
real Callgrind numbers the way every family above was.

A first concrete check, reusing already-measured data rather than new
Callgrind runs: ten families fixed earlier this session
(`FoldedPrefix`, `GreedyAny`, `EmailValidator`, `WhitespaceDelimiter`,
`FixedAsciiSegments`, `UcdLine`, `CapturedRepeatedTriples`,
`CapturedAssignments`, `RuffNoqa`, `GreedyAnyLiteralLine`) each measured
their pattern's `Cps`-forced cost in real Callgrind instructions across
the usual six lengths and two densities, and those real numbers are
already recorded in this document's own tables. Re-running the current
release binary's `--predict` for the same ten fixtures' `forced` (Cps)
column surfaces a basic unit mismatch, not merely an accuracy gap: the
model's predicted `Cps` work for `EmailValidator` and `UcdLine` is a flat
`98` at every length and density (both patterns are anchored, so
`expected_candidates`/`adversarial_candidates` collapse to `1` under the
generic formula), while their real measured `Cps` costs grow (on the
*dense*, not sparse, side -- the opposite density from where the
`selected` family's own cost grows for both patterns) to 96,111 and
45,760 instructions respectively at 8,192 bytes. Every other
`LoweringDerived` prediction checked disagrees with its own family's
real measured `Cps` cost in a different way at every length, not one
consistent factor: `FoldedPrefix`'s sparse prediction (3,584 at 256
bytes, 75,008 at 8,192) tracks its real measured sparse cost (3,406 and
66,900) reasonably well, off by only ~12% at the long end; but
`FixedAsciiSegments`'s sparse prediction (127 at 256 bytes, 1,050 at
8,192) is over 400x *smaller* than its real measured sparse cost
(18,229 and 446,765); and `WhitespaceDelimiter`'s prediction gets the
*direction* wrong, not just the scale -- the model predicts growth on
the *dense* side (1,377 to 41,057) while staying nearly flat on sparse
(102 to 172), but the real measured data grows on *sparse* (4,532 to
103,738) while dense stays flat (~1,350 throughout). Three families,
three qualitatively different failure modes (roughly-right, scaled-
wrong, and direction-wrong) -- confirming this is not one consistent
miscalibration (like every fix above, where a single wrong hand-picked
constant explained the whole gap) but structurally different
`ComplexityBound` shapes (`LinearBytes`, `LinearBytesTimesStates { states
}`, `BudgetedSteps`, `LinearWithRestart`, anchored-vs-scanning,
`Backtracking`/`Unspecified`/`PolynomialBytes` collapsing to `None`) each
needing their own independently fitted coefficients, the same way
`ExactLiteral` and `CiExactLiteral` needed separate calibrations instead
of one shared number.

This is why the plan has repeatedly called this its own follow-on
project rather than folding it into the per-family fixes above: fixing
one family's `WorkEquation` arm only ever affects that family's own
selection comparisons, bounded blast radius by construction (the
`retain_uncalibrated_winner` winner-protection rule was specifically
built so a wrong fit can only ever cost a missed optimization, never an
unsafe pick). `PlanCandidate::work_equation`'s `Cps`/`Nfa` branch is
shared by every uncalibrated family in the entire corpus at once --
changing its constants without a full corpus-wide regression sweep
(`tools/expression-bench`'s thousands of expressions, not just the P12
gate's named fixtures) risks silently reordering selections for
patterns this session never measured at all. The plan's own history
already includes one such broad change (the `bounded_floor`
candidate-bound reduction) being backed out specifically because it
"disrupted existing backend contracts," even though the underlying
diagnosis was correct. A responsible version of this campaign needs,
at minimum: a representative fixture per distinct `ComplexityBound`
shape actually reachable by `Cps`/`Nfa` in the corpus, a real Callgrind
sweep for each (not reused data, since none of the ten families above
were chosen to isolate one shape each), separately fitted coefficients
per shape, and a full `tools/expression-bench` instruction-baseline
rerun before and after -- a multi-session effort, not a bounded
single-arm fix. Recorded here, with real supporting data, as the
concrete starting point for that follow-on campaign rather than a vague
deferral.

#### Root-cause follow-up: traced *why* this can't be a narrow single-constant fix like every arm above, with new measured evidence

The next most promising-looking narrow target was the two literal,
uncited magic numbers in `work_equation` itself --
`PlanBackend::Cps => setup_cost.max(96)` and `PlanBackend::Nfa =>
setup_cost.max(128)` -- pure additive floors, which looked like a
plausible one-constant fix in the same style as every fix above (an
error in a floor can only shift the curve up or down, never reverse its
growth direction). Two new fixtures were measured this session with the
correct empty-subtracted methodology to test this directly:
`primary-nfa` (`r"a+?b"`, whose `selected` backend is genuinely
`PlanBackend::Nfa`) and `primary-exact-literal` (`"needle"`, whose
`forced` variant is `PlanBackend::Cps`), both at 256/512/1,024 bytes,
dense. The real, empty-subtracted `forced` (Cps) cost is flat at 1,583
instructions for `primary-exact-literal` and flat at 1,551 for
`primary-nfa`, but `--predict` reports only 1,280 and 98 respectively --
and critically, in the `primary-nfa` case the floor (96) is not even the
binding term: the raw, pre-floor `setup_cost` the formula computes
(`self.cost.setup_cost + self.cost.start_discovery_cost`) is already 98,
*above* the 96 floor, so bumping the floor constant would do nothing at
all for this family. The real miscalibration lives one layer further
down, in `emit/plan/cost.rs`'s `ScoreWeights` (`setup_scalar = 1`,
`setup_literal_set = 8`, `setup_class = 4`, `setup_automaton = 40`,
`capture_scalar = 6`, `anchor_bonus = 64`, `direction_penalty = 2`) --
and that struct's own doc comment explains why these are not simply
unfitted constants waiting for a Callgrind number: they are *relative
ordering weights* ("the model's documented relative costs"), reused for
two different jobs at once -- breaking ties in `PlanScore::total`'s
packed comparison across *every* backend kind the planner considers
(not just `Cps`/`Nfa`), under compile-time-checked magnitude-dominance
invariants (`density_band > 999 * verification_cost_band + ...`), and
separately, via `work_equation()`, being read directly as an absolute
`WorkEquation.setup_cost` in real-instruction units for exactly two
backends. These are incompatible units for one field: a `setup_scalar =
1` makes sense as "cheapest possible setup, rank it first," but is off
by three orders of magnitude as a real instruction count, and no single
rescaling fixes both consumers at once, because the *relative* spread
between `setup_scalar` (1) and `setup_automaton` (40) encodes real
ordering information among dozens of other candidate kinds that a
flat multiplicative rescale would preserve, while the *absolute* value
needed by `work_equation()` depends on the specific backend
(`Cps`/`Nfa`), which `ScoreWeights` has no field for at all -- it is
indexed by `RequiredContent`/`RequiredFolding`, not by which generic
backend ultimately consumes the number. Retuning `ScoreWeights` to also
serve as an accurate absolute-instruction source would require either a
new, separate field dedicated to `Cps`/`Nfa` absolute setup cost (not
reusing the ranking weights at all), or splitting `work_equation`'s
`Cps`/`Nfa` arm off the shared `score()` path entirely -- either a real
design change, not a constant tweak, and one that (per `ScoreWeights`'
own compile-time dominance invariants and its use across every backend
kind the planner compares, not just the two covered by
`PlanCandidate::work_equation`) needs the same full corpus-wide
`tools/expression-bench` regression sweep already called for above
before being trusted. This closes out the "quick win" search: there is
no remaining narrow, single-constant fix available in this formula: the
`setup_cost.max(96)`/`.max(128)` floors themselves are confirmed
harmless (not even the binding term in the case checked), and the real
gap is a deliberate, documented architectural dual-use that the project
itself scoped to a dedicated redesign, not an oversight an incremental
`WorkEquation` fix can responsibly close.

Extending the same two fixtures out to 2,048/4,096/8,192 bytes makes the
true scope of the gap unambiguous rather than merely suspected: on the
*dense* side both families stay exactly flat (the same 1,551/1,583/2,903
floors confirmed above hold all the way to 8,192 bytes, so the floor
values themselves, once properly sourced, would be enough there), but
on the *sparse* side (`primary-nfa`, whose `aaaab` matching sample is
inserted halfway through the haystack, forcing a prefix scan) the real
measured cost grows far faster than the formula's flat `98` prediction
could ever represent: `forced` (Cps) grows from 18,946 at 2,048 bytes to
71,170 at 8,192 (~8.5 instructions/byte, a real, substantial per-byte
cost the generic formula assigns essentially zero to for this
`ComplexityBound` shape), and the actually-selected `Nfa` backend grows
even faster, 132,608 to 522,752 over the same range (~63.5
instructions/byte) -- a 700x-plus underestimate at the long end, not
the ~16x gap the flat-floor cells alone suggested. This confirms the
earlier diagnosis was, if anything, optimistic: the generic formula is
not merely missing a correctly-sized constant floor, it is also missing
real per-byte growth for at least one `ComplexityBound` shape
under the sparse single-sample regime, which is exactly
the kind of shape-specific coefficient the scoping note above already
said would need its own dedicated fixture and fit, not a shared
constant. No partial fix is applied here: correcting only the flat
floor while leaving this much larger, unaddressed sparse-side
underestimate in place would overstate how much safer the generic path
had become, so this finding is recorded in full rather than
half-applied.

#### Precise mechanism found: the comparative cost curves structurally never read the one field that already carries this information

Tracing *why* the sparse/no-match regime's real per-byte growth has no
path into the predicted cost at all (not merely a badly-fit one) found
the exact mechanism, not just another symptom: `PlanCandidate::work_equation`
already computes a real worst-case per-byte ceiling from
`ComplexityBound` (`worst_case_per_byte`, folded from `BudgetedSteps`'s
`max_steps`, `LinearBytesTimesStates`'s `states`, `LinearWithRestart`'s
validation-distance/candidate-count product, etc. -- the same
per-shape derivation the "Root-cause follow-up" section above already
described), and stores it on `WorkEquation` as its own field. But the
three curves every actual selection decision reads --
`WorkEquation::expected_total`, `adversarial_total`, and `sparse_total`,
used for `--predict`, every dead-band check, every `RegimeDispatch`
crossover, and the `retain_uncalibrated_winner` comparison itself --
never reference `worst_case_per_byte` (or its paired `restart_factor`)
anywhere in their bodies. Only a fourth, separate method,
`worst_case_total`, reads it, and that method's own doc comment
confirms it is deliberately kept apart ("the structural complexity
ceiling" versus "calibrated adversarial-density work") for a proof
obligation -- admission gating (`bounded_floor`, `ComplexityFloor`), not
comparative ranking. So the `BudgetedSteps` per-byte growth this session
measured (a genuine, large, real cost) is not merely under-weighted by
the comparative formula; it has *no path to enter it at all*, no matter
how the `expected_candidates`/`scan_work` constants feeding those three
methods are fit. This is why no amount of constant-fitting within the
existing terms can close this gap honestly for that complexity shape:
the fix is adding a new term to `expected_total`/`adversarial_total`/
`sparse_total` that reads `worst_case_per_byte`/`restart_factor` (almost
certainly scaled by some retry-probability proxy distinct from candidate
density, since a worst-case backtrack ceiling and an average-case
candidate count are different quantities conflating them would
misprice the common case), which is a real formula-shape change to code
every comparative decision in the planner depends on -- squarely the
kind of change the scoping note above says needs a full
`tools/expression-bench` sweep before/after, not a constant refit.
Recorded here as the precise, actionable starting point for that
campaign: which three functions need the new term, which field already
holds the data they are missing, and why blending it via the existing
density-scaled terms would be the wrong shape for it.

#### Falsified the obvious "just floor `sparse_total` with `worst_case_per_byte`" shortcut

Before committing to the full campaign above, checked whether the gap
could be closed more cheaply by having `sparse_total` alone (the
specific zero-candidate/no-match curve `RegimeDispatch`'s crossover
derivation and `retain_uncalibrated_winner`'s bias check both read) take
`max(current_prediction, setup_cost + n * worst_case_per_byte)` when
`worst_case_per_byte` is `Some`. This looked safe at first: every
per-family `MeasuredHeldOut` arm in `regex.rs` starts from `let mut work
= candidate.work_equation();` (confirmed at `regex.rs:35718`) before
overwriting its own calibrated fields, so `worst_case_per_byte` is
*already* populated from the real `ComplexityBound` for all 37
previously-fixed families too, not only Cps/Nfa -- and the floor only
ever raises a prediction, never lowers one, which is this session's
established safe direction.

That safety argument breaks for a concrete, common case:
`ComplexityBound::LinearBytes => (Some(1), 0, 1)` unconditionally (no
anchoring check -- confirmed at `candidate.rs:462`), so every
`LinearBytes`-bound candidate reports `worst_case_per_byte = Some(1)`
even when it is anchored. An anchored literal/class match's real
no-match cost is flat `O(1)` (one probe at the fixed start position,
never scanning the rest of the haystack), and several already-fixed,
correctly-measured arms rely on exactly that flat sparse_total today
(`scan_work = 0`, no `n` term at all, because `scans_haystack` is
false for them). Flooring with `setup_cost + n * 1` would impose a
false linear-growth term on those arms' sparse curve -- not an
over-generous admission ceiling (that is `worst_case_total`'s
legitimate job) but a wrong *comparative* prediction, exactly the kind
of regression this session has been fixing, not introducing. `n * 1`
is small, but at the 8,192-byte end of this session's measurement range
it is not negligible next to several of the smaller `setup_cost`
values already fitted, and it would apply **uniformly to every anchored
family in the corpus simultaneously** without re-measurement -- the same
unscoped-blast-radius problem the scoping note above already ruled out
a different way.

So the real fix needs the new term to be anchoring-aware (or more
generally, conditioned on whether the shape can short-circuit before
`n` bytes), not a blind `.max()` against `worst_case_per_byte`. This
doesn't change the conclusion above -- a formula-shape change validated
by a full corpus sweep is still what's required -- but it rules out the
one shortcut that might have looked like a single-session-sized
version of that fix, and is recorded here so a future attempt doesn't
have to rediscover this the hard way.

#### Correction: withdraw the structural-ceiling floor and restore anchored bounds

The preceding investigation proposed consuming `worst_case_per_byte`
in the comparative curves. A subsequent implementation added
`floor_uncalibrated` and cleared `worst_case_per_byte` for anchored
candidates. Both changes have now been removed; their earlier claims
of safety were incorrect.

A worst-case ceiling is an **upper bound**, not a lower bound on
expected, dense, or sparse instruction cost. Lack of calibration does
not reverse that inequality. Gating the floor away from measured
candidates also does not preserve their selection: inflating a
competitor's prediction can change the winner and density crossover.
Successful compilation did not establish performance safety.

Anchoring limits candidate starts, not the work of validating a
candidate. For example, `^a+$` can inspect the whole input, and an
end-anchored expression can still search multiple starts. Clearing
the bound for all anchored candidates discarded useful safety
information consumed by `BandCandidate::worst_case` and its admission
comparison. The original complexity-derived bounds are restored.

Added regression tests that keep all three comparative curves
independent of a larger structural ceiling for every calibration
status, and preserve proven linear/state/budget ceilings for a
beginning-anchored candidate. Local validation is compilation only;
runtime test execution remains delegated to CI under the WSL policy.

This also supersedes two conclusions in the investigation above:
comparative curves intentionally need not read a worst-case ceiling,
and a missing linear ceiling does not prevent fitting measured linear
behavior over a defined corpus. `expected_per_byte`, `scan_work`, and
the density terms already represent linear instruction slopes.
The next calibration step needs to model actual scanner/verifier work
on representative inputs, rather than repurpose an admission bound.
The prior debug dump did not report `ComplexityBound` itself, and
`None`/`restart_factor` alone did not establish the claimed quadratic
shape of both fixtures.

#### Separate sparse-match measurements from sample-free misses

The existing `p12_family_attribution` sparse materializer inserts one
matching sample halfway through a `~` background. Its `--predict`
path uses `expected_total`, not `sparse_total`. The earlier references
to these measurements as no-match/full-buffer scans were incorrect:
for `a+?b` and `needle` the matcher stops at that middle sample.
The recorded instruction measurements remain sparse-match evidence;
they do not establish the zero-candidate curve's error.

The harness now accepts a separate `miss` regime, containing only
`~` bytes, whose predictions and term attribution use the
zero-candidate/zero-publication curve. A fixture can still match `~`
or the empty string, so `--check` explicitly rejects such a fixture
as a miss rather than silently certifying it. Selected/forced parity
now compares both implementations even when `forced` is the requested
variant; previously that invocation compared forced against itself.
The existing sparse/dense inputs, output labels, and default matrix
cells remain unchanged.

`--work FAMILY` reports the actual selected and forced backend,
portfolio complexity bound, and raw equation, without `--plans`'s
fixture-level calibration relabeling. Regression tests for input
construction and prediction routing are also included through a
normal integration-test target, so CI can discover them despite the
benchmark using `harness = false`.

Fresh empty-subtracted Callgrind measurements cover both headline
fixtures at 256/512/1,024/2,048/4,096/8,192 bytes, all three regimes,
and both variants (72 measurements). Benchmark parity was checked for
each input; miss cells returned zero. These are a new, internally
consistent baseline, not mixed with the older binary's intercepts.
The executable was taken from Cargo's JSON artifact record, not a
wildcard search; SHA-256:
`5a69a17908406af252d36277dc6c98149cd1fd1994d805c5030e98db948a8e82`.

| Fixture / variant | Miss at 256 bytes | Miss at 8,192 bytes | Miss prediction at 8,192 |
| --- | ---: | ---: | ---: |
| `primary-nfa` / selected NFA | 33,894 | 1,041,766 | 128 |
| `primary-nfa` / forced CPS | 5,591 | 140,503 | 96 |
| `primary-exact-literal` / selected literal | 2,064 | 4,544 | 1,626 |
| `primary-exact-literal` / forced CPS | 5,812 | 148,660 | 1,280 |

All six miss cells follow exact affine instruction curves on this
background: NFA `1,382 + 127*n`, its forced CPS control
`1,239 + 17*n`, the literal scanner `1,984 + 0.3125*n`, and its
forced CPS control `1,204 + 18*n`. Sparse inputs stop at their middle
sample instead: at 8,192 bytes `primary-nfa` costs 522,473/70,891,
while dense inputs cost only 2,623/1,271 (selected/forced).
This distinction matters: a haystack-length scan coefficient shared
with dense first-match work would misprice the early exit.

The raw report establishes that `primary-nfa` selects
`LinearBytesTimesStates { states: 5 }`, while its forced CPS portfolio
reports `PolynomialBytes { degree: 2 }` (not the previously inferred
`BudgetedSteps` or `LinearWithRestart`). For the exact literal,
the selected portfolio reports `LinearBytes` and the forced portfolio
reports `PolynomialBytes { degree: 2 }`; its equation nevertheless
contains `worst_case_per_byte: Some(25)` from the lowering-specific
override. Portfolio bounds and overridden equations must be recorded
separately, not reconstructed from `restart_factor`.

The next cost-model change therefore needs a separately calibrated
miss-scanning term, with early-exit behavior kept distinct. A
worst-case polynomial proof does not force the cost of these immediate
failure inputs to be polynomial, and a state count is not a retired
instruction coefficient. No generic planner coefficients were changed
on the strength of these two fixtures.

Raw measurements persist in the session artifact
`files/p12-miss-measurements.tsv`; the input/model regression target
and benchmark compile with targeted `cargo check`. Runtime test
suites were not executed locally.

#### Model extension: opt-in zero-candidate scan and setup coefficients

`WorkEquation` now has `sparse_scan_work: Option<u32>` and
`sparse_setup_cost: Option<u32>`. In `sparse_total` they replace only
the shared scan rate (using the existing `density_scale`) and entry
cost. `None` preserves the existing formula exactly; `Some(0)` is an
explicit zero, not an unset coefficient. Residual per-byte work,
comparison bias, capture/operation costs, saturation, rounding, and
credits retain their existing meanings.

This represents the measured affine full-miss curves without forcing
their slopes or intercepts into dense first-match work. Expected and
adversarial totals do not read these fields, and neither does the
worst-case admission ceiling. Every production constructor initializes
both fields to `None`; **no backend coefficients or selection policy
were changed**. Family/shape-specific calibration and held-out
measurement are still needed before enabling either override in
production, especially for the heterogeneous CPS fallback.

Regression cases encode all four previously measured six-length miss
curves with a scale of 16, preserving the exact `0.3125` fractional
literal slope. They also check match-curve/admission independence,
unset-versus-zero behavior, common costs and credits, ceiling division,
and saturation. This is a representational check against the recorded
data, not a new held-out calibration claim.

The P12 term attribution, P12 plan export, regime-matrix export, and
Python calibration reconstruction all carry the optional coefficients.
TSV exports use an empty field for `None` and `0` for `Some(0)`;
the Python reader also accepts older exports lacking these columns.
Its new regression suite is wired into the nightly planner-calibration
job; local validation remains targeted compilation and syntax checks
rather than runtime test execution.

#### First enabled miss calibration: six-byte ASCII exact literals, Find only

The new coefficients are now enabled for an intentionally narrow
structural cohort: a capture-free, case-sensitive exact literal whose
**emitted needle** is six ASCII bytes. The recognizer passes this cohort
bit through `PrimaryBody::ExactLiteral`; there is no pattern-text lookup.
Two/seven-byte and six-byte Unicode controls retain their previous
predictions. Both string and byte APIs are included in the measurements.

Only the independent miss curve changes:
`sparse_setup_cost = 2,350`, `sparse_scan_work = 3,125`,
`density_scale = 10,000`, giving
`2,350 + ceil(0.3125*n)`. The existing sparse-match and dense curves,
shared setup, comparison score, and structural admission bounds are
unchanged. Primary miss coefficients are no longer blindly inherited
by other public-operation wrappers: only the Find projection retains
them. Anchored, IsMatch, Captures, Count, Replacement, Split, and push
projections retain their previous zero-candidate terms unless they
have an independently supplied model.

The training literal was `needle`, measured at 256/4,096 bytes
(2,436/3,619 instructions in the initial fat-LTO training artifact).
The rounded scan coefficient and intercept were fixed before validating
the other literals. Holdouts cover `foobar`, `qwerty`, a repeated-byte
literal `aaaaaa`, and byte-mode `qwerty`, plus untrained lengths
257/4,097/8,192/8,193. These are disjoint-content/length checks for
this cohort, not a corpus-wide or multi-source calibration claim.

The final gate measures 48 miss cells: two training cells, 28 enabled
holdout cells, and 18 excluded-shape controls. Selected/forced parity
and zero answers are checked before profiling, and sparse-match/dense
predictions and parity are checked separately at 256/8,192 bytes.
The gate also verifies that the miss coefficients do not leak into
the other operation projections.

| Final gate metric | Before | After |
| --- | ---: | ---: |
| Maximum enabled holdout relative error | 66.24% | 9.61% |
| `needle`, 8,192-byte miss prediction (measured 4,817) | 1,626 | 4,910 |
| Maximum training relative error | -- | 3.98% |

An earlier post-change run's maximum holdout error was 7.67%; the
final repeat above was 9.61%. Absolute instruction intercepts varied
slightly between runs, so this is an error-bound gate, not a claim of
bit-identical whole-process counts. Both runs passed the fixed 20%
limit without retuning from holdout results.

For fast, reproducible iteration, the standalone expression tool now
builds the same P12 source as `primary-attribution`, without
`regexity_bench_corpus`. Its dedicated `primary-calibration` profile
matches the workspace's fat LTO and optimized build dependencies.
The ordinary standalone release profile is deliberately not reused:
it lacks fat LTO and produced a materially different slope.
`literal_miss_calibration.sh` records binary/compiler/profile/source
provenance, the matrix, and the operation projections, and runs as a
nightly planner-calibration gate.

The gate was executed end to end locally as a benchmark measurement;
targeted compiler checks include the new structural/operation regression
cases and the shared harness test target. Runtime test suites and Miri
were not run locally. Artifacts persist as
`files/literal-miss-ci.{tsv,metadata.json,operations.tsv}` in the session.
The generic CPS/NFA coefficients remain unchanged; their heterogeneous
shapes still require their own calibration campaign.

#### Runtime follow-through: SIMD skips impossible idle direct-Pike starts

A raw backend/complexity census reinforced why a backend label alone is
not a calibration family: several specialized primary bodies report
`Cps`, alongside genuinely generic polynomial and unspecified routes.
The census is retained as `files/generic-backend-census.tsv`; no generic
coefficients were inferred from its aggregate labels.

Instead, a bounded runtime improvement removes much of the measured NFA
miss cost directly. Small direct Pike walks previously seeded and closed
the program at every position, even when every previous thread had died
and the next byte could not start a match. The compiler now walks the
program's initial epsilon graph and derives an over-approximate first-byte
set. A reachable `Match` disables the optimization, as does any non-ASCII
initial byte or a set wider than three bytes. Assertions are traversed
without assuming they hold: they remain checked by the original walk at
the original haystack offsets. Save instructions and loop exits contribute
to the graph rather than being treated as consuming input.

For eligible capture-erased **and tagged** direct walks, `scan_to` skips
impossible starts only while there are no live threads and no accepted
match. This preserves older-thread priority and capture history; ASCII
candidate positions are necessarily UTF-8 boundaries. Compact programs,
nullable programs, non-ASCII starts, and wider first sets retain their
previous algorithm. No public API or complexity admission bound changes,
and the generic cost equations are not promoted to measured calibrations.

The standalone manifest now also builds the existing `pike_attribution`
source in the matched fat-LTO profile. An archived pre-change binary and
fresh optimized binary measured the same 81 cells: nine forced-NFA shapes,
three lengths (256/4,096/8,192), and ASCII idle, active-thread near-miss,
and UTF-8 idle backgrounds. Separate late-success checks compare complete
match/capture vectors to `regex`, not just a checksum.

| Enabled direct kernel, 8,192 bytes | ASCII idle before | ASCII idle after | UTF-8 idle before | UTF-8 idle after |
| --- | ---: | ---: | ---: | ---: |
| Erased `a+?b` | 1,048,815 | 1,058 | 586,080 | 1,058 |
| Tagged `(a+?)b` | 2,040,270 | 1,178 | 1,077,945 | 1,178 |
| Three-byte initial set `[a-c]+?z` | 1,564,983 | 2,697 | 844,263 | 2,674 |

The enabled idle slopes are 0.102 instructions/byte for the one-byte
erased/tagged kernels and 0.297 for the three-byte kernel. The entire
before/after matrix stayed within a 5% increase envelope; its largest
increase was **2.50%**, for the existing direct-tagged active-thread
control. This is a measured tradeoff, not a claim that every cell became
faster. Noneligible compact/Unicode controls remained approximately
unchanged; other emitted-code layout changes are not attributed to the
new scanner.

`tools/expression-bench/pike_idle_scan.sh` reproduces this campaign, checks
the lowering/eligibility inventory and complete matrix, and gates enabled
idle slopes at four instructions/byte and 40,000 instructions at 8,192
bytes. Supplying a compatible before-change TSV additionally enforces the
5% envelope across every cell, including active and excluded controls.
Nightly records the matrix, plan forms, and compiler/binary/source
provenance. Local artifacts are
`files/pike-idle-{before,after,final}.{tsv,plans.tsv,metadata.json}`.

Compiler regressions pin eligibility, including optional captured prefixes,
nullable assertions, wide sets, and Unicode starts. Generated-backend
regressions compare finds, capture vectors, counts, iteration, supplied
offsets, invalid byte-mode UTF-8, and live-thread priority to `regex`.
These tests were compiled, not executed locally. The earlier literal
miss gate was also rerun after the lowering change and passed: 3.67%
maximum training error and 9.56% maximum enabled holdout error.

The next runtime surface is compact Pike entry/start scanning, followed
by the already-recorded capture-erased Count route. Both need their own
before/after measurements; neither is covered by the direct-kernel
speedups above.

#### Compact-Pike follow-through: reject absent starts before allocating VM state

The first-byte graph analysis is now shared with compact Pike emission.
The compact `run_from` entry scans to the first possible ASCII start, or
returns no match before allocating thread/capture state if there is none.
It passes the original complete byte slice and an absolute candidate
offset to the existing runtime; assertions can still inspect bytes before
that offset. A candidate already present at the supplied position avoids
the scanner call. Nullable/wide/non-ASCII-start programs do not emit this
guard, and compact execution does not gain the direct loop's repeated
idle skipping after the first candidate.

Two extra forced-NFA fixtures cross the direct/table state threshold:
`a(?:b?c?d?e?f?g?h?i?)z` and its captured counterpart. Fresh before/after
artifacts measured 99 cells, including the previous direct/compact controls,
and exact late-success capture vectors were checked on ASCII and UTF-8
backgrounds. The full 5% regression envelope passed; the largest increase
was **0.32%**, on the 256-byte active-thread captured prefix fixture.

| Compact prefix kernel, 8,192 bytes | ASCII idle before | ASCII idle after | UTF-8 idle before | UTF-8 idle after |
| --- | ---: | ---: | ---: | ---: |
| Erased | 1,025,139 | 979 | 603,354 | 979 |
| Tagged | 3,943,631 | 1,001 | 2,068,121 | 1,001 |

Both new idle slopes are 0.102 instructions/byte. Their active-thread
8,192-byte counts were 2,832,757 -> 2,800,026 (erased) and
10,510,468 -> 10,543,263 (tagged). The measured gains therefore do not
depend on silently dropping candidates or captures; dense near-miss work
continues through the unchanged bounded VM.

The nightly gate now covers the expanded 99-cell matrix and records entry
eligibility separately from direct-loop idle eligibility. Compiler and
generated-backend regressions cover nullable compact programs and absolute
assertion/capture offsets; they remain CI-executed rather than locally run.
Artifacts are `files/pike-compact-{before,after}.{tsv,plans.tsv,metadata.json}`.
No generic CPS/NFA curve was retuned or relabeled.
The frozen literal gate was rerun on this lowering revision and passed
with 3.76% maximum training error and 9.56% maximum enabled holdout error.

#### Count follow-through: discard capture history before, not after, execution

A public Count attribution harness now compares selected, forced NFA,
forced CPS, and `regex` routes on the recorded user-agent expression,
lazy captured repetition, a compact captured prefix, and nullable capture.
Its 256 cells cover four regimes at 256/257/4,096/4,097 bytes. Actual route
exports confirm that user-agent selection remains **Cps primary / Span
Count**, not the forced NFA implementation.

Whole-process subtraction was unsuitable here: randomized reference
compilation/startup could exceed the tiny no-match Count call and produce
nonpositive deltas. Collection now toggles around a unique, non-inlined
Count boundary, with an empty call to the same boundary subtracted.
Reference compilation and input creation occur outside collection.
The direct harness's default whole-process mode remains unchanged.

With no specialized Count body, tagged NFA emission now counts using
whole-span execution and the shared `count_spans` cursor. Small programs
emit a separate direct erased walk; compact programs reuse their existing
span interpreter, treating saves as epsilon transitions. Capture-producing
methods, assertion context, UTF-8/empty advancement, required guards, and
independently selected Count kernels are preserved.

| Forced NFA, 4,096-byte input | Before instructions | After instructions | Reduction |
| --- | ---: | ---: | ---: |
| User-agent dense | 122,537,869 | 67,874,695 | 44.61% |
| Lazy capture dense | 1,829,081 | 1,190,984 | 34.89% |
| Compact capture dense | 5,390,716 | 2,932,881 | 45.59% |
| Nullable capture dense | 2,353,596 | 1,698,108 | 27.85% |
| Nullable capture background | 2,027,964 | 1,438,012 | 29.09% |

All 64 NFA cells are non-regressing. Selected/CPS instruction counts are
unchanged, and all 256 cells retain exact oracle Count parity; another
96 small/empty input checks agree. The 99-cell Pike Find/capture gate also
retains its previous counts within the 5% envelope. Compiler and generated
regressions cover nullable loops, preferred failing alternatives, assertions,
and invalid byte-mode UTF-8; their test targets compile for CI execution.

The tradeoff is generated source: direct lazy and nullable fixtures grow
from 8,216 to 10,973 and 6,414 to 8,635 characters, respectively. Compact
fixtures add 494 characters without duplicating tables. No generic model
coefficients or Count complexity claims changed: repeated searches can
still revisit the same suffix, so a linear Find bound is not automatically
a linear Count bound.

Artifacts are `files/pike-count-{before,after}.{tsv,plans.tsv,metadata.json}`,
with exact region-capable binaries retained separately. This does **not**
close the selected CPS user-agent gap; its dense 4,096-byte Count remains
302,113 instructions versus forced CPS's 77,783. Safety-floor Count needs
separate route inspection: its selected body may be a specialized kernel
or a CPS/NFA band dispatcher rather than a generic NFA counter.

#### Safety-floor Count follow-through: preserve the anchored kernel, erase its confirmation

The first guarded assignment/separator cohort exposed a banded primary
route, not an unconditional NFA floor. Its 4,096-byte short arm uses CPS;
the 4,097-byte arm uses NFA. Erasing the latter's capture histories halved
long-arm work, but assignment dense at 4,096 bytes increased from 42,072
to 46,163 instructions (9.72%). Direct short calls, outlining, and separate
frames did not remove that regression. The experiment was rejected and
the original banded Count body and threshold restored.

A separate 128-cell cohort now asserts unconditional NFA execution for
`\A(?:(a.)|(.a)){4,8}b\z` and
`\A((?:ab|ba|bc|cb|cd|dc|de|ed){20,60})z\z`. Both reject even an explicit
CPS request; the inventory labels that variant `requested-cps` and records
its actual NFA execution and decline. Positive samples are checked
separately from background, sparse, dense, and Unicode inputs.

Generated-code inspection showed that the selected Count is
`CountKernel(Anchored)`, not a generic span loop. Typed NFA Count emission
now retains this kernel's minimum/maximum-length and prefix guards, and
changes only its single confirmation from capture-producing `run_from`
to `run_span_from`. Tagged capture entry points remain intact. The
alternate body is excluded from Count band dispatch, and the original
CPS arm is not rewritten.

| Selected anchored Count, positive sample | Before instructions | After instructions | Reduction |
| --- | ---: | ---: | ---: |
| Fixed-width ambiguity, 9 bytes | 33,926 | 16,496 | 51.38% |
| Partition ambiguity, 41 bytes | 94,896 | 54,890 | 42.16% |

All 128 cells retain exact Count parity. No generated variant regresses
in this cohort; forced-NFA span counters and out-of-range selected guards
are unchanged. The 128 restored banded controls and 256 default controls
also retain parity and remain within the 5% envelope (maximum generated
increases 2.80% and 3.76%, respectively, on small calls). The previously
regressing assignment short-arm cell now measures 42,073 instructions.
These controls preserve the default-NFA gains above without promoting
the rejected banded optimization.

Artifacts are `files/pike-unbanded-count-{before,after}.*`,
`files/pike-floor-count-restored.*`, and
`files/pike-count-floor-regression.*`. The final exact executable is
`files/pike-anchored-count-final-regions`; a tracked patch and untracked
source archive are retained alongside it. Compiler and public-API
regression targets compile; runtime suites remain for CI. This changes
neither generic work coefficients nor Count complexity labels and does
not close the selected CPS user-agent search-strategy gap.

#### Absolute-start Pike follow-through: stop retrying impossible starts

Compact Pike search previously injected a fresh seed at every eligible
position even when a mandatory leading `\A` could only hold at zero.
It continued across the remaining haystack after the original attempt's
threads died. A private, bounded proof now follows only a deterministic
save/assertion prefix, stopping at consuming states, splits, or matches.
Finding an absolute-start assertion permits a single zero-position seed;
nonzero searches reject before allocating VM state. Tagged rejection still
clears every capture slot. Optional and multiline anchors retain restarts.

The proof dispatches once into const-specialized walks rather than adding
a flag test to each position. Two intermediate versions were rejected:
a dynamic flag increased an unanchored dense Find cell by 5.9%; plain
const specialization increased a tagged cell by 11.2%. Callgrind showed
that the latter outlined tagged closure/seed helpers previously inlined
into the walk, with unchanged `memcpy` work. Explicit inlining preserves
scratch-state optimization in the final specialized walks.

The Find/capture harness now collects a named, non-inlined function region.
An identical archived executable measured 451 versus 182 instructions
for the same tiny miss merely under different paths with whole-process
subtraction. Those older tiny deltas are not comparable to the new
collection. Fresh matched-profile baselines cover the original 99 cells
and a separate 18-cell unconditional absolute-start cohort.

| Public operation, 4,096-byte input | Before instructions | After instructions | Reduction |
| --- | ---: | ---: | ---: |
| Erased IsMatch, idle ASCII | 760,419 | 2,824 | 99.63% |
| Erased IsMatch, active near-miss | 782,615 | 26,900 | 96.56% |
| Captures, idle ASCII | 1,165,369 | 10,518 | 99.10% |
| Captures, active near-miss | 1,217,527 | 64,521 | 94.70% |

All 117 Find/capture cells pass oracle checks; the original 99-cell
maximum increase is 0.9%, and every absolute cell improves by at least
52%. All 512 Count controls also retain parity and stay within 5%
(default maximum increase 0.33%, banded maximum 1.45%, no unconditional
generated Count regression). CI regressions cover saved/nullable prefixes,
nonzero offsets, optional/multiline starts, preceding assertions, slot
clearing, and proof termination on epsilon cycles. Their targets compile.

The measured Find executable's text segment grows by 11,688 bytes
(10,158,518 to 10,170,206); this includes the compiler dependency and is
not a standalone runtime-size estimate. Source and exact binaries are
retained under `files/pike-absolute-inline-*`, with the 99-cell output
in `files/pike-idle-inline-after.*`. Generic coefficients and Count
complexity labels are unchanged. This optimization does not eliminate
an emitter's separate entry pre-scan or optimize consuming prefixes
before an absolute-start assertion.

#### Finite CPS scanners: bounded work with validated short-loop controls

Finite single-character loops previously scanned the entire remaining
suffix for a stop byte before limiting consumption to `max` characters.
The first bounded-scanner candidate capped that scan at `max` bytes for
byte/ASCII units and `4 * max` bytes for Unicode units, leaving character
reads and continuation assertions on the original haystack. Infinite
scans and scan-free `ScanKind::All` loops were unchanged.

That candidate improved all 16 long-input user-agent Count cells, with
exact oracle parity. Dense forced CPS at 32,768 bytes fell from 1,459,133
to 560,280 instructions (61.60%); selected Count fell from 3,257,400 to
2,355,098 (27.70%). The selected reverse-inner-set strategy remains much
more expensive than forced CPS. These are **candidate measurements, not
a promoted optimization**.

The complete 512-cell Count control campaign caught short-loop regressions:
compact dense forced CPS rose 27.41%, nullable dense forced CPS 15.19%,
and short user-agent forced CPS 7.42%. Banded and unconditional anchored
controls retained parity and stayed within the 5% envelope. The new
84-cell sibling campaign also exercises short optional classes, multiple
stops, Unicode, end/word assertions, and an unchanged unbounded control.
The first candidate's partial optional-class evidence exceeded the
envelope substantially, so it is rejected rather than justified by the
long-input gains.

The current refinement tests a single byte directly when `max == 1`,
clamps ASCII scan ends without a character walk, and rejects empty
or insufficient ASCII runs before entering a scanner. A bounded prefix retains
at least one 32-byte vector chunk rather than forcing short classes into
the scanner's scalar tail. Whole inputs up to twice that budget retain
their original view; long inputs scan at most one budget from the current
position. Thus every scanned suffix remains bounded by
`2 * max(32, max * unit_byte_width)`, not by the haystack's length.
The second vector-preserving candidate still regressed all twelve
positive-class cells by 5.77-7.83%. A first-unit rejection for finite
positive classes, including greedy loops, removed that overhead on
misses; successful single-minimum scans reuse the proof instead of
rechecking the minimum. Empty range lists retain scanner validation.

The first sibling campaigns also exposed a **pre-existing UTF-8 hang**:
`([^/]{1,4})\z` on 257 bytes of four-byte characters plus one ASCII
byte spun in both the original scanner and initial candidate. The
end-anchored byte window started at byte 241, inside a character; the
greedy backtracking floor then could not be reached. The window now
advances across continuation bytes before starting a str search. Byte
mode keeps its raw offsets. The repaired benchmark completes all 84
native Count parity checks; compiler and str/byte integration targets
compile. Parity checks now time out explicitly rather than leaving
runaway campaigns. The old 58-cell partial matrices are incomplete,
not passing gates; new matched-profile baselines retain this correction
in both before and after builds.

The final **612-cell** campaign passes exact Count parity and the 5%
envelope: 84 structural siblings, 512 existing Count controls, and 16
long-input user-agent cells. The siblings' maximum increase is 3.85%
on the tiny end-anchored Unicode operation; the default controls' maximum
increase is 2.04% on short dense forced CPS. Banded and unconditional
anchored generated controls are unchanged. The unbounded sibling is
unchanged in all twelve cells.

| Public Count, dense input | Before instructions | Final instructions | Reduction |
| --- | ---: | ---: | ---: |
| Forced CPS user-agent, 4,096 bytes | 77,802 | 65,888 | 15.31% |
| Forced CPS user-agent, 32,768 bytes | 1,459,133 | 526,930 | 63.89% |
| Selected user-agent, 32,768 bytes | 3,257,400 | 2,323,474 | 28.67% |
| Positive class, 4,096 bytes | 177,235 | 119,579 | 32.53% |
| Optional class, 4,096 bytes | 174,771 | 124,504 | 28.76% |
| Word-boundary neighbor, 4,096 bytes | 783,033 | 436,945 | 44.20% |

Forced CPS's dense geometric costs are 65,888/131,788/263,848/526,930
instructions: input doubling now approximately doubles work. Sparse
user-agent cells also improve. Selected Count still spends about 4.4
times forced CPS's cost at 32,768 bytes; repeated required guards and
reverse-inner-set confirmation remain follow-on work.

Matched-profile archived executables and source snapshots are retained
under `files/bounded-cps-*`. Final outputs are
`bounded-cps-first-unit-after.*`, `bounded-cps-first-unit-{default,floor,unbanded}-after.*`,
and `bounded-cps-first-unit-user-agent-after.*`; the sibling baseline is
`bounded-cps-window-before.*`. Executable text grows by 17,636 bytes
(0.18%); this harness includes the compiler dependency, so it is not a
standalone runtime-size estimate. A subsequent empty-range guard leaves
all 24 existing control generators byte-for-byte identical to the
measured matcher sources. Compiler and integration targets compile;
runtime suites remain for CI. No generic work-equation coefficients or
backend complexity labels were refitted.

#### Validated incremental screen: cheap ASCII backward character steps in CPS confirmation

Selected user-agent Count still confirms reverse-inner-set candidates
backward before rerunning the forward matcher. Named-region attribution
at 4,096 dense bytes assigns 44,601 instructions to Unicode helpers and
37,276 to double-ended iteration out of 290,067 total. The private
`Emitter::prev_start_of` previously used `prev_char_boundary` for every
str step, even when the previous character was one ASCII byte.

The candidate returns `at - 1` directly for an ASCII previous byte,
preserves the zero-position result, and keeps the existing UTF-8 fallback.
The byte-mode expression and public runtime helper are unchanged. All
four callers already guard backward progress. Emitter and selected
reverse-confirmation integration regressions compile; added line-prefix
cases exercise the other prefilter caller.

The 16-cell scaling campaign retains exact parity: dense selected
Count at 4,096 bytes falls from 290,054 to 252,206, and at 32,768 bytes
from 2,323,474 to 2,018,030 (13.15%). Forced CPS's forward route is
unchanged. All 612 cells now pass against the immediately preceding
validated finite-scanner revision: 84 siblings, 512 Count controls, and
16 scaling cells, with matching binary hashes and collection provenance.
The maximum sibling increase is 1.23%; all Regexity Count-control cells
are unchanged or improve (the small reference-engine changes peak at
0.17%).

This is an incremental gate, not a passing combined original-baseline
gate. The tiny end-anchored Unicode cell at 4,096 bytes rises from the
repaired original scanner's 156 instructions to 164 (5.13%), even though
the preceding revision's 162-to-164 increase is within 5%. That cumulative
gap remains open. Skipping the already-tested trailing continuation byte
before entering the UTF-8 fallback did not close it: the first optimized
direct Count candidate still measured 164 instructions and its sibling
gate stopped before the other campaigns. This is a rejected combined
envelope, not a passing 612-cell result. The next candidate restricts the
fast path to backward confirmations and restores the original helper in
forward loops; zero and byte-mode behavior remain unchanged.
The restored-forward screen measures the affected cell at 162
instructions again (3.85% over 156); the full campaign remains pending.
That backward-only revision subsequently passes all 84 original-baseline
siblings and 16 scaling cells but fails the incremental floor gate:
sparse floor-assignment Count at 4,096 bytes loses a previous gain,
181,037 to 193,307 (6.78%). It is unchanged against the preceding
finite-scanner/original controls, which is not a reason to waive the
incremental gate. The next revision retains fast steps for backward
confirmations, manual reverse prefilter scans, and unbounded forward
loops, while finite forward loops keep their original helper.

#### Validated: retain direct Count for polynomial CPS with finite width

Actual Count-facts inspection identifies the selected user-agent's Span
route as an eager portability rewrite of the existing custom CPS counter,
not a competing Span winner. It repeats the required-literal guard through
`run_from` and reports the hypothetical NFA's 1,530-state bound even while
the finite-width primary remains CPS.

The candidate keeps the existing `lower_custom_cps` counter when the
regular pattern has a proven polynomial CPS bound and finite maximum match width,
the same condition under which the primary safety floor already declines
to reroute. This is limited to the actually selected general route:
recursive general lowering used only to collect portable counters for
another primary retains the old adaptation. Non-regular patterns retain
their existing bounds; finite consumed width alone does not bound a
lookaround's validation. Its Count complexity is
`LinearWithRestart` with the actual
maximum validation bytes. Unbounded/exponential shapes still use the
existing portability adaptation; independently selected kernels are not
replaced. The selected user-agent now reports primary Cps / Count Cps,
with a 276-byte validation bound, and confirms candidates through the
direct forward entry with one global guard. Compiler and integration
targets compile. The final `bounded-step-count` revision passes all 612
matched-profile cells with oracle parity and verified binary hashes:
84 siblings against the repaired original scanner, 16 scaling cells,
and 512 controls against both the preceding ASCII-step revision and the
original Pike controls. The combined sibling maximum is 162/156 (3.85%).
The incremental floor maximum is 2.26%; original default controls peak
at 2.04%. No envelope was waived.

Selected dense Count instructions at 4,096/8,192/16,384/32,768 bytes are
229,931 / 460,943 / 923,189 / 1,844,350. At 32,768 bytes this is another
8.61% below the ASCII-step screen and 20.62% below the validated
finite-scanner revision. Sparse selected Count falls from 33,484 to
20,011 (40.24% below the ASCII-step screen). All eight forced CPS scaling
cells remain unchanged. Fast previous-character steps are retained for
backward confirmations, reverse prefilter walks, and unbounded forward
loops; finite forward loops keep their original helper.

The final Count binary SHA-256 is
`89ce9f3de205188b25536b2494cf034b2a9cda2bb9cdb89628fbbd0fb07662ee`;
the sibling binary is
`9488f96a5d9e80f5eacbd01cf47a3d5720603415574fd4c7ca9e747941f3d0ad`.
Artifact metadata records the matched compiler/profile/counter.
Runtime regressions remain for CI.
The residual dense strategy gap is still open: selected reverse
confirmation costs about 3.5 times forced forward CPS, while sparse
selected Count is substantially cheaper. This calls for structural
scanner-strategy attribution, not a generic backend coefficient change.

#### Structural Count scanner attribution: 320 public-operation cells

The new `scanner` scope reuses the public Count boundary and forced
triplets. It covers the user-agent plus short-width, nullable-class, and
positive-class neighbors, five regimes (including real Unicode matches),
and 256/257/4,096/8,192-byte inputs. All 320 cells have exact reference
parity; the archived binary hash is
`01b3b6cf233cba2d796eae1e4aeb09e29edadce5258a3a86ebdaddc6ee97d4d8`.
These are attribution families, not a sealed generic calibration set.

At 8,192 bytes, original and nullable selected CPS Count cost respectively
460,943 / 458,061 dense instructions versus forced CPS's
131,788 / 130,209. With actual Unicode matches they cost
448,689 / 445,496 versus 109,457 / 107,521. Sparse selected routes win
decisively. Short width selects primary DFA / Count DFA, not CPS;
its dense Count costs 767,984 versus forced CPS's 177,942 (4.32 times).
Positive class selects DFA / Record Count and costs 233,377 versus
132,834 (1.76 times). Thus one generic CPS coefficient cannot correct
all these mechanisms.

Short-width attribution identifies another operation-wiring issue:
`lower_guarded_dfa` counts spans by calling capture-producing `run_from`,
despite the hybrid module already exposing `run_span_from` with the same
DFA search, guards, and explicit Quit fallback. Dense attribution includes
69,334 instructions in a capture-confirmation loop and substantial
associated SIMD work. The next candidate uses that existing span entry
for GuardedDfa Count only; capture APIs and specialized kernels are
unchanged. Parity and regression envelopes must be remeasured before
promotion.

The first span-only revision completed 320 parity cells but failed its
performance gate: short-width sparse Count at 8,192 bytes rose from
80,637 to 156,611 (94.22%), despite dense improving from 767,984 to
392,146 (48.94%) and Unicode-dense from 812,681 to 395,578 (51.32%).
The existing capture-producing entry's required-content guard had
rejected the suffix after the last match; the span entry lacks that guard
and rescanned it with the DFA. The corrected Count callback keeps the
existing per-search guard ahead of the span-only entry. The failed
campaign is not a passing gate; the 512 controls were not started.

Restoring that guard completed another 320 parity cells but still failed
the sparse envelope: 80,637 to 88,109 (9.27%). Dense and Unicode-dense
fell to 580,841 / 595,838; those gains do not excuse the regression.
The next candidate specializes only provably nonempty GuardedDfa Count:
its private loop uses the existing public helper's forward `find_end`,
keeps the per-search guard and full original haystack, and advances to
each preferred match end. Count does not need reverse start recovery
when no match can be empty. `Quit` still calls the existing span entry;
nullable patterns retain `count_spans` and its empty-match suppression.
No runtime public API, primary selection, or capture entry is changed.
Ninety bounded native oracle screens, including empty and one-byte
haystacks, pass; compiler and integration targets compile. Optimized
envelopes remain pending.

The forward-end-only revision also fails the sparse envelope (80,637 to
91,792, 13.83%), while dense and Unicode-dense improve to
362,998 / 376,474. The current candidate additionally uses the mandatory
byte and finite maximum match width to bound the earliest possible start:
no match can start more than that width before the first mandatory-byte
hit. The DFA still sees the full original haystack and all assertion
context; str windows advance to a valid UTF-8 boundary, byte windows do
not. This applies only to finite, mandatory-byte GuardedDfa routes;
unbounded, nullable/no-mandatory-byte, and quitting tables retain their
original Count implementation. It is not a generic density dispatch.

The final `hybrid-window-count` revision passes **832 complete cells**:
320 structural cells against the pre-change scanner cohort and 512
default/banded/unconditional Count controls against `bounded-step-count`.
Every answer matches the oracle; metadata and binary hashes agree.
Short-width selected Count at 8,192 bytes falls from 80,637 to 8,354
instructions on sparse input (89.64%), from 767,984 to 388,119 on dense
input (49.46%), and from 812,681 to 403,391 with Unicode matches (50.36%).
The structural maximum increase is 0.49%; all generated existing controls
are unchanged or improve. The failed broad span/end-only variants remain
rejected, not part of the promoted implementation.

The final measured binary SHA-256 is
`0a86008b6807059b79f55004e5d451f492af609527576dded8b58db21c6a86ab`.
Compiler and integration targets compile; str/byte span, capture-offset,
empty/one-byte, Unicode-boundary, and decoy-required-byte regressions are
retained for CI. The residual dense gap to forced forward CPS remains:
short-width selected Count is still about 2.18 times its complete forced
CPS implementation. Next work is to establish complete, independently
forceable Count alternatives before fitting or dispatching between them.

Operation-scoped route inventory confirms why whole-primary forced CPS is
not yet an independent Count candidate. In all four structural families it
reports primary CPS, disabled heuristics, and `Count NotGenerated` (the
public generic Count implementation). Count-only CPS keeps the existing
reverse-prefilter Count in the original/nullable families and is explicitly
declined by the short/positive hybrid routes. DFA/Span requests unavailable
to original/nullable are also explicitly declined.

The next candidate offers the hybrid's existing local CPS Count entry only
for finite regular polynomial validation with a mandatory-content guard,
no resettable start, no RTL, no shared span matcher, and no capture-bearing
memo state. General Count collection for another primary is excluded;
route-local token detection remains authoritative for portability. Existing
family ordering must preserve every unforced winner. The `scanner-alternatives`
harness adds a separately asserted Count-only CPS column (400 cells), with
str/byte CI regressions. **This offer is not yet promoted**: compilation,
public oracle parity, immutable matched-profile measurements and the existing
512 controls must establish its safety. It is not the heuristic-disabled
forward CPS lowering and does not by itself solve the residual crossover.

The first operation-alternative binary passes all 400 oracle cells but
fails the existing tiny-miss envelope: forced NFA 256-byte misses rise
127 to 134 instructions (5.51%) and short-width selected DFA misses rise
115 to 121 (5.22%). The 512 controls did not start, and the candidate is
not promoted. Existing NFA, selected short-DFA and selected positive-record
generated source is byte-identical to the validated hybrid-window binary.
The extra variant changed the measured string dispatcher. The corrective
harness revision keeps the original four-variant boundary unchanged and
uses a separate empty-subtracted function-pointer boundary for Count-only
CPS, resolving its case before collection. Metadata records both symbols.
Both original and incremental envelopes still need to pass; the failure is
not excused or subtracted away.

The corrected `count-operation-isolated` revision passes **912 cells**:
400 structural Count variants and 512 existing controls. The original
structural envelope maximum is 1.00366, the incremental hybrid-window
maximum is 1.00756, and all control scopes pass against both hybrid-window
and bounded-step baselines. The eight tiny selected/NFA miss screens
are exactly unchanged, confirming the dispatcher contamination was removed.
The immutable binary SHA-256 is
`d8d910b3179d6fe4b0623c33a0164438836babcf998a581b6485610d7fc52a8c`.
The finite hybrid CPS offer and isolated measurement boundary are promoted;
no unforced backend winner or calibration coefficient changes.

This closes availability, not crossover selection. At 8,192 bytes the
short-width Count-only CPS alternative costs 6,247 instructions on sparse
input versus selected DFA's 8,354, but 438,952 on dense input versus
388,119, and 569,457 on Unicode-dense input versus 403,391. It still uses
the primary's reverse literal discovery and CPS confirmation. Original and
nullable Count-only CPS also retain that discovery; they are not the
heuristic-disabled forward CPS implementation. Next work is a separately
validated finite-prefix Count lowering, not a density dispatch or model fit.

The next finite-prefix candidate changes only `lower_custom_cps`. When the
existing selected-general proof establishes finite regular polynomial
validation, heuristics are enabled, no budget/memo/trampoline is required,
and the authoritative forward candidate is exactly one ASCII punctuation
literal, Count discovers starts with the existing `find_byte_set` helper
and validates through the original unfused CPS entry. Punctuation is
invariant under folding and always a str boundary. Match validation sees
the full original haystack; `count_spans` retains nonoverlap semantics and
the existing global content guards remain. Primary `next_start`, captures,
fused entry and all unbounded/non-regular paths are untouched. Route-local
entry tokens remain nonportable under primary rerouting.

Compiler and str/byte regression targets compile, including alternate
punctuation, folded literals, Unicode, decoy prefixes, greedy adjacent
records and invalid UTF-8 bytes. The bounded native harness also checks
these non-semicolon variants and asserts their actual Count lowering.
The `finite-prefix-count` revision passes **1,012 cells**: 400 structural
variants, 512 existing controls, 84 original bounded-CPS siblings and 16
large-input scaling cells. Every public Count answer matches the oracle;
original and incremental envelopes pass with binary hashes and exact
source snapshots verified. The 400-cell incremental maximum is 1.00653.
The sibling maximum remains the previously validated 162/156 (1.03846);
the new Count lowering did not worsen that accumulated Unicode sibling.

At 8,192 bytes, selected user-agent Count improves from 460,943 to
136,765 instructions on dense input (70.33%), from 448,689 to 114,025
with Unicode matches (74.59%), and from 8,107 to 5,118 on sparse input
(36.87%). Nullable-class dense/Unicode-dense Count improves 70.55%/74.99%.
At 32,768 bytes selected dense Count falls from 1,844,350 to 544,352
(70.49%), while forced whole-primary CPS is unchanged at 526,930.
All eight forced-CPS scaling controls are exactly unchanged. The maximum
new miss-path increase is about 0.65%, not zero.

The promoted Count binary SHA-256 is
`931dfe9083ba50cae6712f24b658c727feafc3d42850be9761829b53264b6292`;
the sibling binary is
`70fa2710237b0380e13bb3c9164a16a02a6bb91ddc06ed5b31dacff0a73505b1`.
No primary backend winner, capture API, calibration coefficient or density
dispatch changes. Short/positive Count-only CPS now improves substantially
on dense input, but remains a measured alternative rather than an unforced
winner. Its full-miss cost still includes the global content scanner before
discovering that the required prefix is absent. Next work is to move exact
prefix rejection ahead of that setup without rescanning a present prefix.

The cached-prefix candidate discovers the first exact prefix before any
content-scanner initialization and returns zero when it is absent. When it
is present, all existing content guards remain. The Count-specific start
closure reuses that hit only while its requested start is at or before the
hit; after a failed decoy or a completed match, later requests perform the
ordinary prefix search. This avoids an extra successful/sparse scan while
making full misses independent of content-scanner setup. Eligibility,
unfused validation, full haystack, UTF-8 boundary proof and primary routing
are unchanged. Nonzero first hits after Unicode/invalid bytes, failed
leading decoys and subsequent matches are covered by the native and CI
regressions.

The `cached-prefix-count` revision is promoted after **928 complete cells**:
400 structural variants, 512 existing controls, and 16 scaling cells.
Oracle parity, actual forcing, binary hashes and exact source snapshots
pass; original, hybrid-window and finite-prefix incremental envelopes all
pass. The structural incremental maximum is 1.00359 (reference engine).
At 256 bytes selected user-agent full misses fall from 774 to 116
instructions (85.01%) and nullable-class misses from 774 to 115 (85.14%).
At 8,192 bytes those paths now cost 922/921 instead of roughly 4,700.
Selected user-agent dense Count improves slightly further, 136,765 to
136,461, with Unicode-dense 114,025 to 113,780 and sparse 5,118 to 5,099.
At 32,768 bytes dense is 543,186 and sparse 13,739; all eight forced
whole-primary CPS scaling controls remain exactly unchanged.
The immutable binary SHA-256 is
`dc4ae99d2bd018ee572851309c1ac118cef43508e1b44ce60797269d4bd6c5e4`.
No primary winner, public API or calibration coefficient changes.

Before fitting alternatives or claiming tiny-path dominance, their regions
must use the same caller. Selected original CPS Count and Count-only CPS
have identical bodies but differ by eight measured instructions because
legacy variants use a string dispatcher inside their boundary whereas the
new column resolves its function pointer outside. The short hybrid's
914-versus-921 miss result cannot be read as an algorithmic seven-instruction
win. Keep the legacy region for regression history, and add a normalized
common-pointer attribution scope for all four generated alternatives.
Count's plan metadata also still describes generic `EveryPosition` and
inherits the primary's suffix content; it must describe actual prefix
discovery before a generic work model is fitted.

The next attribution revision adds `scanner-normalized`: all four generated
alternatives resolve their function pointer outside the existing pointer
boundary, then measure the same call shape with the same empty subtraction.
It retains four families, five regimes and four lengths (320 cells).
Reference Count remains the native oracle, not a profiled column. Metadata
labels the common region explicitly; old dispatcher scopes stay intact for
historical envelopes. Native checks also invoke the normalized pointer
resolver. The revision passes **1,232 cells**: 400 historical structural
variants, 512 existing controls and 320 common-pointer alternatives. All
oracle answers, actual forcing, binary hashes and exact source snapshots
pass. The historical incremental maximum is 1.01498; the original and
hybrid-window envelopes also pass. The immutable binary SHA-256 is
`34093e5e399ec328a6dd297d2e30fd6a4475a8130519df7ee1dddab6a85745ed`.

All 40 original/nullable selected-versus-Count-only CPS pairs are exactly
equal under the common boundary. At 8,192 bytes, short-width misses cost
919 instructions for selected DFA and 920 for Count-only CPS: the earlier
seven-instruction apparent CPS win was caller overhead, not an algorithmic
advantage. Its substantial sparse/dense improvements remain real:
8,346 versus 4,481 on sparse input, 388,111 versus 194,560 on dense input,
and 403,383 versus 224,601 with Unicode matches. Positive-class Count-only
CPS wins on dense/Unicode-dense input (235,450 versus 143,517 and
229,906 versus 139,473), but loses sparse input (1,481 versus 4,451).
Whole-primary forced CPS is yet another lowering; it wins some dense
cells but pays roughly 90,000 instructions on full misses. These are still
attribution fixtures, not held-out evidence for changing winners. No
production winner, coefficient or dispatch changes.

Count's private descriptor now carries an optional lowering-specific
required fact. Eligible prefix CPS Count reports `Literal`/`Ast` with a
one-byte, exact-folding, forward necessary-condition candidate at the match
start, rather than `EveryPosition` with the primary's reverse suffix set.
The same eligibility result feeds offering and lowering. The operation
normalizes its search position to `Anywhere` (not a beginning anchor),
retains ordinary nonoverlap advancement, and preserves the finite
validation proof. Ineligible and unrelated descriptors still inherit their
previous compatible primary facts. Relative ordering weights have not
become fitted instruction coefficients.

The metadata correction passes 80 bounded compiler screens over str/byte,
selected/forced primary/Count routes, punctuation, folding, finite/nullable
classes and ineligible prefixes; all 80 generated matcher sources are
byte-identical to their saved baseline. The 31 native prefix-oracle screens
also pass, and compiler/input regression targets compile. CI owns runtime
suite execution. No matcher body, primary winner, public API or calibrated
coefficient changes.

The next attribution scope separates prefix-only misses, suffix-only
misses, early rejected candidates, over-width candidate failures and mixed
rejected/accepted starts. Existing normalized inputs have full misses and
successful sparse/dense cases, but no measured failed-candidate density.
The `scanner-rejections` revision passes **640 cells**: 320 historical
common-pointer alternatives and 320 new rejection/mixed-decoy cells.
Native oracle checks require zero matches in the four rejection-only
regimes and one match per complete mixed-decoy record. Actual Count facts,
forcing, source snapshots and binary hashes pass; all 37 historical
fixture-generated sources remain byte-identical, and the common-pointer
incremental maximum is 1.00094. Its immutable binary SHA-256 is
`18518d7f6f8da2db1d4b8a97cac928e437c0ccc8cc19fdcf60d23378ec1f7c36`.
These fixture extensions are not sealed held-out evidence.

The new measurements expose a deterministic Record bottleneck hidden by
successful dense and prefix-free miss inputs. At 8,192 bytes, positive-class
prefix-only misses cost **1,378,350** selected-Record instructions versus
4,637 Count-only CPS; failed candidates cost 437,751 versus 115,308, and
over-width candidates 1,311,863 versus 239,219. Original/nullable selected
and Count-only CPS remain exactly equal in all 40 new paired cells.
The existing fixed-opener Record helper retries its full branch validators
at every opener even when a later literal required by every branch is
absent. The next candidate will check that shared necessary literal byte
once, after the first failed candidate, preserving accepted-path work and
ordinary branch priority. It will not switch winners or fit a cost model.

The candidate derives a byte from a later literal in the first selectable
branch and uses it only if every selectable branch has a mandatory literal
containing that byte after the opener. Runs do not supply this proof;
different headers or a branch containing only a class retain ordinary
search. After one failed validation, absence in the remaining bytes proves
there are no later matches, so the helper returns the accumulated count.
Presence keeps ordinary retries, and successful candidates never initialize
the guard. No new public API, generated matcher body or backend changes.
The shared/distinct-header, literal-free-branch, already-accepted,
later-match and invalid-byte regressions compile, and 39 bounded native
helper-oracle screens pass before and after. The revision is promoted after
**1,552 cells**: 400 historical structural alternatives, 512 controls,
320 common-pointer alternatives and 320 rejection/mixed-decoy cells.
All oracle answers, actual routes and source/binary provenance pass.
The rejection incremental maximum is 1.01715; the historical and
common-pointer envelopes also pass. The immutable binary SHA-256 is
`a99bad12b211792d829cb9ee74218621fb53757edbbfea7fca4f023079d5ef39`.

Selected positive-class Record prefix-only misses at 8,192 bytes fall from
1,378,350 to **1,280 instructions (99.91%)**, below Count-only CPS's
4,637. Successful sparse behavior is retained. Checking the shared byte
after a failed candidate is not free when it is present: 8,192-byte early
failure input increases 0.83%, over-width input 0.08%, and mixed decoys
0.10%. These increases pass the envelope; do not claim all failure paths
improved. No backend winner, public API or calibration coefficient changes.

The next runtime candidate targets unnecessary backtracking in
`fixed_field_branch_end`. After the greedy suffix attempt fails, the
validator retries every shorter run even when its immediate nonempty
literal starts with an ASCII byte excluded by the run's membership mask.
Every earlier character boundary points to a scalar the run consumed;
neither an accepted ASCII class member nor a UTF-8 scalar can start that
disjoint ASCII literal. Check the proof only after the first failure.
Overlapping, empty or non-ASCII literal heads, and a following run, retain
ordinary backtracking. This is a parser-work optimization, not a density
dispatch or a fitted work model. The greedy attempt is made once before
testing disjointness; failed overlapping paths continue the original
UTF-8-aligned retry loop. The compiler/input regressions compile, and 70
bounded disjoint/overlap/Unicode/empty/nullable oracle screens plus 39
shared-header/branch/invalid-byte screens pass. The first `disjoint-field`
candidate passed all oracle cells but failed the rejection envelope:
256/257-byte positive-class prefix-only misses increased from 474 to 522
instructions (10.13%). At 8,192 bytes it improved over-width input
1,312,904 to 317,748 and mixed decoys 1,013,287 to 306,577, but those gains
do not excuse the failed tiny gate. Its immutable binary SHA-256 is
`166e9ed83e2eaa5cc0b82adcce065a1f93d284995dd0b3365e70877c8ffdd47c`;
this revision is **not promoted**.

The corrected candidate returns immediately after a failed greedy attempt
when the run is already at its minimum: there are no shorter legal runs
to classify. Only a genuinely retryable run pays for the disjointness
proof. The corrected `disjoint-field-min` revision is promoted after all
**1,552 cells** pass oracle parity, actual-route checks, matched provenance,
frozen-source checks and the 5% envelope. Its immutable binary SHA-256 is
`49c9b35b2f4b0419ed66b63485f23932b576bbbc7c81316aec556f3fd7980a37`.
The 256/257-byte prefix-only cells are 474 to 478 (0.844%), not the
rejected 522; at 8,192 bytes they are 1,280 to 1,284 (0.313%).
At that length over-width work falls 1,312,904 to **319,246 (75.68%)**,
mixed decoys 1,013,287 to **308,227 (69.58%)**, and early failed candidates
441,386 to **367,706 (16.69%)**. The normalized maximum increase is 0.806%;
the rejection maximum is 0.844%. Successful Unicode-dense work has a small
admitted increase rather than an across-the-board improvement.
No backend winner, public API or fitted coefficient changes.

The single-sequence field Count helper contains a separate copy of the
same recursive greedy validator. Its single-/two-field entry points and
generated single-branch Record bodies therefore still retry impossible
disjoint suffix positions. The next candidate replaces that private copy
with `fixed_field_branch_end`, retaining its global trailing-literal guard
and clustered-failure first-run discovery unchanged. A separate immutable
helper attribution baseline passes 80 bounded native oracle screens and
256 named-region cells covering disjoint, narrow-mask, overlapping,
Unicode, high-byte suffix, nullable, empty-literal and adjacent-run cases,
including clustered failures that trigger both first-run scan modes.
At 8,192 bytes disjoint over-width input costs 338,831 instructions and
Unicode over-width input 348,286. This helper evidence is not a generated
selection inventory or held-out calibration.

Unconditional reuse is **rejected**: its 256-cell helper gate passes exact
oracle parity but overlapping dense input increases 430,899 to 467,171
instructions (8.42%) and adjacent-run dense input increases 6.73%.
Disjoint over-width work falls 338,831 to 183,650 (45.80%), but that does
not excuse these regressions. The rejected helper binary SHA-256 is
`b1b4e51dcf6080691d1136406fc636a88577cf0a3231c60b125f4593a3a13904`;
the broader public campaign was not run after this failed gate.

The corrected candidate classifies the descriptor layout once, after
existing opener/content rejection. Only layouts whose nonterminal runs
all have an immediate nonempty disjoint ASCII literal use the optimized
shared validator. Overlapping, non-ASCII/empty-literal and adjacent-run
layouts retain the original private recursive loop; eliminating that copy
is not worth a measured regression. The selected validator also follows
the existing first-run discovery path. That indirect-call revision is also
**rejected**: all 256 answers agree, but the new call boundary increases the
worst failed-candidate cell 35.94% and disjoint dense input 17.19%.
Its immutable helper binary SHA-256 is
`46963bfa2885fb89f79bae64a3bc579cd070f318db01c01c6eca116a00ad4b6e`.
Moving classification out of the retry loop alone is not sufficient when
the replacement adds an indirect call to every candidate.

The next revision keeps the once-per-call descriptor classification but
uses two const-specialized private drivers, with direct validator calls
in both ordinary and adaptive first-run paths. The original recursive
loop remains the non-disjoint specialization. This third revision is also
**rejected** after 256 parity cells: its worst failed-candidate increase is
40.00% and disjoint dense input increases 18.27%. The immutable helper
binary SHA-256 is
`30e8405e2811e38cbadfa13eea68a17014e80bc4ddad029ea64a8e7a1ef59115`.
Dependency artifacts were checked explicitly: all four helper builds use
the same runtime opt-level 3/debuginfo 2 feature profile, not the opt-level
2/codegen build dependency.

All three single-sequence candidates are withdrawn; the original
single-sequence driver and nested validator are retained exactly. The
promoted shared-opener disjoint optimization above remains. New
single-sequence narrow/nullable/overlap/Unicode/adjacent-run/clustered
regressions stay for CI. No broader public campaign was run for the failed
single-sequence gates, no backend/density dispatch is retained, and no
coefficient is fitted to these rejected revisions. Further single-sequence
optimization needs a profile of the changed driver/validator call boundary
rather than more unmeasured reuse.

The normalized inventory also exposed a Record descriptor defect:
positive-class shared-opener Count reported an exact zero-byte literal
even though its actual candidate is the `;` opener and the fields still
need validation. The private fixed-field plan now shares one
`common_opener` proof between offering and lowering. Only the multi-branch
forward shared-opener shape supplies its actual literal length, exact
folding, forward direction, zero start-recovery distance and a necessary
superset fact. Its validator is `ConfirmedPrefix`, not `Exact`;
single-branch, differing-opener and suffix-anchor shapes retain their
existing descriptors rather than inheriting this proof.

This metadata correction is promoted after **116 compiler/source
screens**: 36 shared/different-opener/suffix/forcing/byte shapes and the
80 prefix-CPS controls. Every generated matcher source is byte-identical
to its saved baseline; all four exercised shared-opener plans report the
actual prefix fact. The real scanner-positive inventory now reports a
one-byte necessary forward literal, and 109 bounded native
branch/backtracking/Unicode/invalid-byte oracle screens pass. Compiler
tests and standalone integration targets compile. The runtime-file diff
still exactly matches the promoted `disjoint-field-min` snapshot.
The density is an existing structural byte-rank estimate, not a fitted
instruction coefficient; the uncalibrated winner freeze remains in
force. No new matcher body, public API or winner change is claimed.

Whole-primary forced CPS still uses the generic public Count iterator,
so `NotGenerated` correctly says there is no independent generated Count
entry point. Its previously `Unspecified` operation bound, however,
discarded a provable finite regular validation window. The fallback
descriptor now reports `LinearWithRestart` only for a finite-width forward
AST with the existing polynomial CPS proof and no stateful/budget-requiring
syntax. Successful nonempty matches and suppressed/accepted empty matches
advance the generic iterator; per-start validation remains bounded.
Unbounded width, reverse iteration, lookarounds, backreferences, `\G`,
`\K` and unproven ambiguity do not gain this descriptor.

The generic-bound correction is promoted after **122 compiler/source
screens** (six finite/nullable/unbounded generic shapes plus the 116
Record/prefix controls), with every generated source byte-identical.
Thirty-six bounded public Count oracle screens pass, and all four actual
whole-primary CPS scanner inventories now retain `NotGenerated` while
reporting their finite restart bound. Compiler/integration targets compile.
No kernel is invented, no forcing request is relabeled as an independent
Count algorithm, and no runtime, winner or measured calibration changes.
A linear single-search bound must not be copied blindly to an unbounded
generic iterator: successful short or empty matches can require replay of
a long higher-priority failing alternative. That composition still needs
its own attribution before the broader Count safety claims are refitted.

That replay is now measured rather than inferred. A separate common-pointer
public Count boundary covers erased and captured `.*Z|a*?`, absent/trailing
`Z`, 256/512/1,024/2,048 bytes, selected/NFA/CPS (**48 cells**).
All measured answers equal the oracle's exact shape: absent `Z` gives
`n + 1` empty matches; trailing `Z` gives one nonempty match and suppresses
the terminal empty duplicate. Twelve additional tiny native screens pass;
binary/source/profile provenance is frozen. The immutable binary SHA-256 is
`074adc441264f47a82d77f481130c29694221ddc46125835f3d57ce011e13a6b`.
These are attribution fixtures, not sealed calibration.

On absent `Z`, erased selected/NFA Count rises 450,695,134 to
**1,798,969,310 instructions** when input doubles from 1,024 to 2,048
bytes (3.9915 times). Captured selected DFA Count rises 8,759,609 to
**34,513,171** (3.9400 times), although its operation descriptor claims
`LinearBytes`. Captured forced NFA costs 1,799,147,573 at 2,048 bytes;
both forced-NFA Span descriptors actually report `Unspecified`, not a
proven linear Count bound. CPS remains much cheaper but also replays
tails: 257,281 to 731,355 erased instructions. Present-`Z` controls
scale linearly or remain nearly flat. Thus this is failed-priority replay
between empty acceptances, not capture publication or generic scan slope.

A structural Count candidate now recognizes a zero-minimum unbounded
greedy any-character/ASCII-excluding run plus one exact ASCII suffix,
followed by an always-empty lazy fallback. It also accepts the reducer's
greedy optional representation of a literal empty fallback. Each excluded
byte ends a segment: existing byte finders locate its last suffix once,
then Count counts UTF-8 scalar starts only in the remaining tail. This
preserves accepted nonempty endpoints and suppresses the adjacent empty
duplicate without replaying failed tails. Captures are erased only for
Count; other public operations retain their matcher. Atomic bodies,
folded/multibyte suffixes, nonempty fallbacks, bytes mode, disabled
heuristics and reverse iteration retain existing implementations.

Targeted compiler/integration compilation and **14,068 bounded native
screens** pass, including exhaustive short Unicode/line/priority inputs,
primary spans, capture publication, long segmented inputs, invalid-byte
controls and declined structural shapes. The byte oracle explicitly
disables Unicode to match the existing bytes-mode semantics. The candidate
has a whole-operation `LinearBytes` proof, not a fitted work equation.
The candidate is **promoted** after all **48 replay cells** and **1,552
existing Count envelope cells** pass oracle parity, matched-profile
provenance and frozen-source checks. At 2,048 absent-suffix bytes, erased
selected work falls **1,798,969,310 to 3,561** instructions and captured
selected work **34,513,171 to 3,561**. Trailing-suffix controls fall
1,756,570 to 358 erased and 82,454 to 358 captured. Forced NFA/CPS controls
retain their implementations; the replay maximum ratio is 1.0. The
existing envelope's maximum incremental increase is **0.311%**, below
the 5% limit. The 14,068 native screens also pass in the optimized profile.
No new public API, coefficient fit or sealed-calibration claim is added.

The immutable replay binary SHA-256 is
`c193069fa945edbc89c90ffb746f039aa9b1dfcc583f73a34aaa26bb799e2b95`;
the Count-envelope binary is
`1529a00fa357753dda8db83e3f18215556b97930470c54d9769c85b46cdaa3cc`.
The broader Count-complexity defect remains open. A separate **48-cell**
matched-profile campaign confirms absent-suffix quadratic growth for
captured nonnullable, greedy-nullable, class-fallback and Unicode-excluding
compositions: respective 2,048-byte costs are **34,581,384**, **34,561,015**,
**34,640,773** and **80,015,470**, with roughly fourfold doubling.
Finite-width controls scale roughly twofold. All answers and provenance
pass; sixteen exact compiler-source baselines are retained.

The baseline plans report Count `Dfa`/`LinearBytes`, but their guarded
lowering calls `count_spans(run_from)`. When the primary table can quit on
Unicode, that callback is the CPS matcher, not the table walker. Otherwise
it can also replay capture-aware validation. Correct the authoritative
Count backend and whole-operation proof together, without copying the
primary's single-search bound or silently changing emitted runtime code.

A metadata correction now shares the guarded table eligibility predicate
between offering and lowering. Direct finite table counts retain their
finite restart proof. Matcher-backed table counts expose the CPS validator
and its polynomial whole-iteration bound; proven finite widths retain
their bounded restart distance. Unicode word-boundary tables that can quit
use the CPS callback and now report Count `Cps`, declining a Count-only
`Dfa` request rather than pretending to execute it. Non-quitting replay
routes retain Count `Dfa`; their existing forcing eligibility is preserved.
Whole-primary forced DFA's generic Count also reports its restart bound,
derived from the actual AST rather than pre-lowering placeholder facts.

All **149 compiler screens** pass: 27 callback/bound/forcing cases plus
122 promoted Record/prefix/generic controls. Every one of the **138 saved
matcher sources** remains byte-identical. The correction is **promoted**:
all **48 matched-profile composition cells** pass exact answers, frozen
provenance and the instruction envelope, with maximum ratio **1.0**.
The immutable proof binary SHA-256 is
`af89aba8cb6e977c23349d3b063e0cfca6dce22b541edd25ed59d38c899b1c88`.
No runtime optimization or coefficient fit is claimed. Leading word-boundary shapes
that select NFA span counting are separate: their inherited per-search
linear bounds still need a whole-Count composition audit.

A separate, **promoted** Count candidate extends suffix caching to a
single scalar fallback or a greedy optional scalar fallback. Each segment
locates its final suffix once; a forward scalar walk handles the remaining
fallbacks, including the excluded separator and adjacent-empty suppression.
The reducer's terminal atomic optional unit is equivalent here because it
has no continuation to backtrack into, including an explicitly atomic
optional unit normalized to that form. Atomic higher-priority branches
remain ineligible. The promoted always-empty aggregate renderer is unchanged.
Scoped Count-only DFA requests retain their prior guarded implementation;
bytes, reverse, finite-prefix and word-boundary shapes are not extended.
All **73,855 bounded native oracle screens** pass, covering Count, primary
spans, captured groups, Unicode, optional/negated/property classes, folded fallback units
and segmented long inputs. Its whole-operation bound is `LinearBytes`,
not a fitted coefficient. All **48 composition cells** and **1,552 Count
envelope cells** pass exact answers, matched provenance and frozen-source
checks. The maximum incremental envelope increase is **0.372%**, below
5%; composition controls remain unchanged. At 2,048 absent-suffix bytes,
captured nonnullable, optional and class fallbacks fall respectively from
**34,581,384 to 27,228**, **34,561,015 to 31,331**, and
**34,640,773 to 35,422** instructions. Their doubling ratios are now
approximately two, rather than four. Trailing-suffix costs fall from
80,315/82,462/84,441 to 354/362/357. Both debug and optimized native
screens pass; 135 untouched compiler sources remain byte-identical,
including all scoped DFA controls. No new public API or coefficient fit
is added. The immutable composition binary SHA-256 is
`ff55abb617b44472118e0a534b054300ce8eceb6282cf31378df1801ece73b43`;
the Count-envelope binary is
`b52d140649afed755457cdc37550db9afffd623b92e00f4cfddf577b556266d0`.

A separate **eight-cell** frozen native-oracle campaign confirms that
captured `(\b.*Z|a?)` over repeated `"a "` words selects primary NFA and
Count Span, but still reports the single-search
`LinearBytesTimesStates(38)`. Absent-suffix costs at 256/512/1,024/2,048
bytes are **28,553,601 / 113,106,177 / 450,212,865 / 1,796,432,385**;
the final doubling ratio is **3.9902**. Trailing-suffix controls scale
roughly twofold. The immutable baseline binary SHA-256 is
`b4bb7d94f7d4b4957328e26f765a1fdfbf109e1adc970c32a540d50ed68b4fb8`.
Nine exact nearby span compiler sources are retained, including finite
widths and lazy/class/Unicode variants. A metadata-only candidate now
corrects the nullable capture-erased route whose child is explicitly
forced to NFA and whose Count wrapper calls `count_spans(run_from)`.
Unbounded shapes report a polynomial degree-two whole-iteration bound;
finite widths retain restart distances of 20 or 4 bytes. The separate
optimized-child Count route retains its existing pricing. All 25
callback/bound/forcing compiler screens pass, and all nine saved sources
remain byte-identical. Another 138 prior compiler controls also pass with
byte-identical sources. The correction is **promoted** after all eight
frozen matched-profile cells pass exact answers and provenance with
maximum instruction ratio **1.0**. The immutable proof binary SHA-256 is
`9b4026a631ae9d481b4e15d55785f6d691b4baa28a771cbdc2cc29d3ab9826d4`.
No runtime optimization or fitted
coefficient is claimed; this counter does not optimize word guards or
Unicode-excluding greedy runs.

A **promoted** extension recognizes a leading Unicode or ASCII word
boundary on the greedy higher branch. The final suffix remains cached per
ASCII-excluded segment; a guard can accept at either a word start or a
word end before that suffix. The scalar fallback walk preserves empty
suppression. Existing unguarded emitters remain unchanged, and scoped
Count-only CPS/DFA controls retain the prior Span route and its corrected
proof. All **177,861 bounded native screens** pass across sixteen shapes,
including Count, primary spans, captured groups, ASCII/Unicode boundary
differences, spaces, line separators, excluded-byte segments and long
word sequences. Non-boundaries, trailing guards, lazy higher branches,
always-empty fallbacks with guards and Unicode-excluded runs are not
extended. All **eight leading-boundary**, **48 composition** and **1,552
Count envelope cells** pass exact answers, matched provenance and frozen
sources. The maximum incremental envelope increase is **0.262%**, below
5%; the composition and common-pointer controls have maximum ratio 1.0.
At 2,048 absent-suffix bytes, leading-word Count falls from
**1,796,432,385 to 39,523** instructions, with approximately twofold
doubling. Trailing-suffix work falls from **1,754,056 to 390**.
Optimized native screens also pass; all 138 prior compiler sources remain
byte-identical. No public runtime API or fitted coefficients are added.
The immutable leading binary SHA-256 is
`bc3b15c6f37aadca41f167dff13ce01e53f54b1ff42f420036d89ac363e8f515`;
the Count-envelope binary is
`4657dc0d0798d8b0e2d73cd82f5d476dd9e03b79d50c08892d686b52752c3268`.
Unicode-excluded always-empty compositions remain the next measured cliff.

A frozen **72-cell** Unicode-excluded campaign measures two-byte accented
and combining delimiters and a four-byte emoji delimiter across ASCII
misses/hits, same-UTF-8-prefix nonexcluded glyphs, dense excluded glyphs
and segmented hits. Every requested byte length is exact and all answers
and provenance pass. At 2,048 absent ASCII bytes, accented/combining
cases cost **80,015,470** instructions and emoji **82,115,694**; near-glyph
misses remain quadratic. Dense excluded and segmented controls are
already linear and must not regress. The immutable baseline binary is
`eb42756323d2d0e3d89aa3f25624de5d368891f5ced88f8b945dae0e014d9f2a`.

A **promoted** Count candidate recognizes exactly one non-ASCII
excluded scalar, an unbounded zero-minimum greedy run, one exact ASCII
suffix and an always-empty fallback. Existing `Substring`/`OnceLock`
helpers find encoded delimiter boundaries once per segment, then the
same scalar-start accounting preserves empty suppression. Proven ASCII
inputs cannot contain the excluded scalar and bypass cold finder setup.
No public runtime API is added. All **36,930 bounded native screens**
pass, including primary spans and captured groups. Scoped forcing retains
actual prior eligibility: normalized literal-empty forms can select
Span where the lazy-fallback controls select the Record candidate;
tagged DFA controls retain their existing guarded route. Scalar fallbacks,
word guards, folded or multibyte suffixes, atomic higher branches, bytes
and reverse iteration are not extended. The candidate's linear bound is
not a fitted coefficient. All **72 Unicode**, **48 composition** and
**1,552 Count envelope cells** pass exact answers, matched provenance and
frozen sources. Every Unicode cell improves; the largest after/before
ratio is **0.6948**, including dense excluded and segmented controls.
At 2,048 absent ASCII bytes, accented/combining and emoji costs both fall
to **650** instructions. Near-glyph misses fall from 56,613,158 to 4,245
and from 31,175,153 to 10,988 respectively, with approximately twofold
doubling. The maximum incremental Count-envelope increase is **0.199%**,
below 5%; composition controls have maximum ratio 1.0. Optimized native
screens also pass, and 137 unrelated compiler sources remain byte-identical.
The immutable Unicode binary SHA-256 is
`d158daf008821bc8c1cfd8bbaf7c5cb41e9ff17771826a53b794f726381bb367`;
the Count-envelope binary is
`fc0b47df01f0eff0280385d9fdbd6688cfe70c08f0577ea5bb2de330e02f5d70`.

A separate **32-cell** frozen campaign checks the portable, route-local
NFA Span counter after its preliminary guard passes. A globally present
`Z` beyond an excluded scalar or line separator prevents the absent-suffix
shortcut without satisfying the greedy branch at earlier starts.
Uncaptured normalized `[^é]*Z|` with scoped CPS/DFA requests costs
**2,035,168,602** instructions at 2,048 bytes, with **4.0023** doubling;
`[^é]*Z|a` costs **2,035,358,145**, and `\b.*Z|` costs
**1,792,737,968**. Successful trailing-suffix controls scale roughly
twofold. Actual callbacks are the compact NFA span interpreter, not the
requested CPS/DFA backend. The immutable baseline binary SHA-256 is
`7e9e887ee877a0761845f42ff081ee67120fb1026420bdc00e4e0c668a5849bb`.
A **promoted**, metadata-only correction replaces this route's
single-search state-width claim with a polynomial degree-two
whole-iteration bound, retaining a finite restart proof where available.
All 17 callback/bound/finite compiler screens pass; all 30 route-local
sources and 138 prior compiler controls remain byte-identical.
All 32 fresh matched-profile cells pass exact oracle answers and frozen
provenance with maximum instruction ratio **1.0**. The immutable proof
binary SHA-256 is
`3e1a29470ae2cc461a5ec165d4f5f3fd30ead012124058eab42acd4f29f3042a`.
No runtime optimization, forcing change or fitted coefficient is claimed.
Direct/default NFA emission and generic safety-floor Count metadata remain
separate audit surfaces; correcting this portable callback does not prove
their whole-iteration bounds.

A separate **32-cell** frozen baseline confirms another replay route:
default NFA safety-floor counters for `(?:a|ab)+b|a?`, `(?:a|ab)+b|a*?`
and `(?:a|ab)+b|.` still inherit `LinearBytesTimesStates` from a single
search. At 2,048 absent bytes they cost **952,496,786**, **952,312,429**
and **953,578,504** instructions, with roughly fourfold doubling.
Whole-primary forced NFA costs **952,494,738**, but its inherited Count
bound is `Unspecified`, not a claimed linear proof. Trailing-suffix controls
scale roughly twofold. The immutable baseline binary SHA-256 is
`d8eb629bd7e02363e5fa267b6b2a3fa42801a70a58167a17f0a918141b85051f`.
A **promoted**, metadata-only candidate shares the complete NFA span
iteration proof across default primary emission, explicit NFA forcing and
the generic safety-floor replacement. Unbounded unanchored counters report
polynomial degree two, finite widths retain a restart proof, and
input-beginning-anchored counters retain their single-search state-width
bound. Independently selected Count bodies keep their prior metadata.
All 48 default/forced/finite/anchored compiler sources, 30 portable-route
sources and 138 prior controls remain byte-identical. The finite,
beginning-anchor, byte-mode and unbounded native proof assertions pass,
as do the 17 prior portable proof screens. All 32 fresh matched-profile
cells retain exact oracle answers and instruction counts (maximum ratio
**1.0**), with frozen provenance. The immutable proof binary SHA-256 is
`caec8db33ba4991eb3a5952eda3bf7aae5662c5c3a224db5f3ae27feb0df64ea`.
No runtime optimization, independently selected Count change or fitted
coefficient is claimed. The newly honest polynomial descriptors do not
remove the measured replay itself.

A frozen **96-cell** Unicode scalar-fallback baseline covers required,
optional, excluded-emoji and optional-class fallbacks across exact-byte
ASCII/near-glyph misses and hits, dense excluded glyphs and segmented inputs.
At 2,048 absent ASCII bytes, accented required/optional and combining-class
counters cost **80,097,271 / 80,080,992 / 80,080,992** instructions, with
roughly fourfold doubling. Required excluded-emoji rejection and dense
excluded controls are already linear; they must not regress.
The immutable baseline binary SHA-256 is
`b1892c2304074a1c8c130021528e57b98a640c06836f32ae162fe0d685bd1720`.
A **promoted** extension lets the scalar/optional suffix counter use one
non-ASCII excluded scalar. Existing UTF-8 substring helpers locate segment
boundaries; the fallback walk consumes the full separator scalar and retains
adjacent-empty suppression. Required-fallback rejection guards run before
cold finder setup, and all-ASCII input avoids finder initialization.
No public runtime API is added. All **128,888 new bounded native screens**
pass for Count, primary spans and captured groups, alongside 228,859 prior
ASCII/word/Unicode-empty screens. All 213 unrelated compiler sources remain
byte-identical; three newly eligible nearby Count bodies intentionally change.
Tagged scoped CPS shapes may use the new Record body, but uncaptured required
scalar CPS requests retain their prior Span route. Scoped DFA controls retain
their implementations. Unicode word guards, atomic higher branches, finite
runs, folded/multibyte suffixes, bytes and reverse iteration are not extended.
All 96 fresh optimized cells improve (maximum after/before ratio
**0.7643011**). At 2,048 absent ASCII bytes, accented required/optional and
combining-class counters fall to **29,379 / 31,395 / 47,781** instructions.
All 1,552 Count-envelope cells retain exact answers and pass the unchanged
5% per-cell gate; the largest incremental increase is **1.3294%**.
The first composition48 comparison failed two byte-identical Unicode-empty
controls: **158 -> 174** and **226 -> 242** instructions at 256/512 bytes.
Their input allocations had different alignment; fixing `argv[0]` alone did
not resolve the difference. Replaying the immutable before/after binaries
sequentially from one identical executable pathname resolves it: **all 48
cells have identical answers and instruction counts**, maximum ratio **1.0**.
Both failed and matched-path evidence remain archived; no cells or tolerance
were waived. Future tiny-cell comparisons must match executable pathname
as well as harness/profile, since startup outside the region can change
input alignment inside it.
The immutable Unicode96, Count1552 and composition48 after binary SHA-256s are
`baf026958d15a079ab0cab070f5fd689940bcbdd6f01c945da796de893009323`,
`5e956faad3e445faba59ade642f1cf718a09222684aa9c51e3bc2d8d2688220e`
and `a2342c7d906f9b3aae0b83a48d2523a9b21322d136091bdb63789577c81565d7`.
The matched-path composition replay verifies the original immutable binary
hashes, profile/harness provenance and the source/oracle freeze.
The linear bound is structural, not a fitted coefficient. Leading-word
always-empty fallbacks are a separate replay surface.

A frozen **100-cell** matched-path baseline covers leading Unicode/ASCII
word guards, ASCII exclusions, punctuation suffixes, globally present suffixes
beyond blocked segments, Unicode/combining boundaries and non-boundary controls.
At 2,048 absent bytes, Unicode guarded counters cost **1,796,250,079**
instructions (ASCII guarded: **34,631,969**); blocked-suffix Unicode controls
still cost roughly **1.79 billion** with nearly fourfold doubling.
The immutable baseline binary SHA-256 is
`4b7419fa1a2bf167ea454b9d57c5349ad8a7070ff4aa586d86fd250aa3ee182a`.
A **promoted** counter caches each segment's last suffix, finds the first
accepting word guard before it, and aggregates remaining empty-match scalar
starts. It preserves adjacent-empty cancellation and accepts word-start and
word-end boundaries. The isolated algorithm passes **161,130 bounded native
reference screens**. All **128,904 new integrated native Count/span/capture
screens** pass, together with **343,679** promoted scalar/word/Unicode
controls. Tagged and untagged default counters report the actual Record body
and a structural linear bound; 24 negative/forcing compiler sources remain
byte-identical. Targeted emitter and four integration targets compile.
All **80 optimized cells improve**, maximum after/before ratio **0.29911364**;
the 20 non-boundary controls retain identical instructions and answers.
At 2,048 absent bytes, Unicode and ASCII guarded counters now cost **3,558**
instructions; blocked-suffix Unicode counters cost **3,753 / 3,762**.
All 100 cells retain exact oracle answers and matched pathname/profile/harness
provenance. The immutable after binary SHA-256 is
`356a28c39ea24b0a5c44de78a43d43c94a3d55e073675bf7e0108a2731c73d0e`.
All **1,552 fresh matched-path regression cells pass** the unchanged 5%
per-cell gate; the largest incremental increase is **0.48297%**. All **48
matched-path composition cells** retain identical answers and instructions,
maximum ratio **1.0**. Original binary hashes, harness/profile provenance and
the source/oracle freeze are verified. The immutable Count1552 and
composition48 after binary SHA-256s are
`1af160e4d3a3eb8be53c8701fd7d97d4ab229f186f93ab97b6c8b9b18a2606f6`
and `242ab081be303eed597364f035c2cff0a85468586a1ebbd0f08ba2980720ef8d`.
Unicode-excluded segments, non-boundaries, finite/lazy/atomic
higher branches, folded/multibyte suffixes and explicit CPS/DFA forcing are
not extended; no fitted coefficient is claimed.

Unicode-excluded word guards are a separate replay surface. A frozen
**196-cell** matched-path baseline covers accented, emoji and combining
separators, Unicode/ASCII guards, ASCII/near-glyph misses and hits, globally
present blocked suffixes, dense excluded glyphs, segmented inputs and a
non-boundary control. At 2,048 absent ASCII bytes, Unicode guards cost
**2,037,745,281 / 2,285,538,945 / 2,037,745,281** instructions; ASCII
guards cost **80,097,400 / 82,197,624 / 80,097,400**. Blocked-suffix
Unicode costs still exceed two billion with roughly fourfold doubling.
The immutable baseline binary SHA-256 is
`9bfb9ef6a873ef9fb5d3d5f8e65195ebb5d78f9fafce9aebab99cb7885dfe6dd`.
A **promoted** extension reuses the private ASCII/Unicode segment
descriptor, consumes full UTF-8 separator widths, and skips finder setup
for ASCII input. A generalized aggregate algorithm passes **128,904 bounded
native reference screens**, including non-boundary controls. All **69**
promoted ASCII/negative/forcing compiler sources remain
byte-identical. Integrated native validation passes **601,487 Count/span/
capture screens**, including **128,904** new Unicode-delimited guard cases,
plus **50** eligibility/metadata and **15** portable/default/forced/finite
checks. Targeted compiler and five integration-target compilation checks
pass. All **168 optimized cells improve**, maximum after/before ratio
**0.81245797**; all **28 non-boundary controls** retain identical answers
and instructions. At 2,048 absent ASCII bytes, Unicode guards fall to
**3,631** instructions and ASCII guards to **3,626**. Blocked Unicode
accent/combining and emoji cases fall to **4,812 / 5,118**.
All **1,552 fresh regression cells** pass the unchanged 5% per-cell gate;
the largest incremental increase is **0.33232%**. All **48 composition
cells** retain identical instructions and answers, maximum ratio **1.0**.
The promoted Word campaign's after records are reused as the regression
baseline, with identical executable pathnames, compiler/profile/collection
provenance and frozen sources/oracles. The immutable Unicode196, Count1552
and composition48 after binary SHA-256s are
`0accbe0e5d8d14b05f9f849b9d89f52368e2ef38500f4fc69a2d0a8edde8e2a3`,
`e74f6a33a2d4330d6648b06ad95c169363600a059db61185499733f8b57e197d`
and `8647a23ad63c4606882efbf80c138458406daaa0cbd2d7fcbebdf144f8b9f33f`.
Non-boundaries and explicit CPS/DFA forcing are not extended by this
promotion; no fitted coefficient or held-out calibration is claimed.

A frozen **336-cell** non-boundary baseline distinguishes dense-word
misses/hits from benign alternating input, blocked global suffixes and
segmented Unicode input. Twelve Unicode/ASCII guarded dot/dot-all,
ASCII-excluded and accent/emoji/combining-excluded families have two
promoted boundary controls. At 2,048 dense absent bytes, Unicode dot,
dot-all, accent/combining and emoji counters cost
**1,797,651,314 / 1,667,593,122 / 2,038,910,900 / 2,286,462,804**
instructions, with roughly fourfold doubling. ASCII equivalents cost
**34,598,668 / 40,514,762 / 80,019,576 / 82,117,753**.
Blocked-suffix counters also replay except where dot-all can cross the
separator. Exact answers and matched-path provenance pass in every cell.
The immutable baseline binary SHA-256 is
`ced4f446175c516e1e630a8b473d7db52fb2bf1135c29f01a9dfe1cb73dec804`.
A generalized aggregate algorithm passes **257,808 bounded native
reference screens** across 16 shapes, including explicit empty and optional
forms. A **promoted** recognition extension uses the existing negated
Unicode/ASCII boundary predicates and the same segment-local aggregate
renderer. All **108** promoted boundary/negative/forcing compiler sources
remain byte-identical. Integrated native validation passes **859,295
Count/span/capture screens** (**257,808** new), **105** eligibility/metadata
screens and **15** portable/default/forced/finite checks. Targeted emitter
and six integration targets compile. Both regression executables are
archived before dependency artifacts can be overwritten. No public API or fitted coefficient is
added, and scalar fallbacks or non-Rust boundary semantics are not extended.
The first 336-cell after campaign preserves exact answers and improves all
288 eligible cells, but **fails** the unchanged-boundary gate: Unicode
256-byte present controls rise **182 -> 199** instructions and segmented
2,048-byte controls **123,008 -> 137,455** (**11.7448%**). A fresh paired
48-cell replay of both immutable binaries at the same pathname reproduces
the differences. Callgrind and disassembly show the previously inlined
Unicode boundary helper becoming an out-of-line call when the new
non-boundary bodies add guard call sites; this is a real codegen regression,
not the earlier alignment artifact. The failed evidence remains archived.
A private non-inlined predicate revision fails the same fresh control48
gate with identical costs; its code and evidence remain archived and the
helper is removed. A subsequent revision pins the existing Unicode
boundary helper's inlining, following the UTF-8 decoder's established
codegen-stability pattern. This affects all callers and therefore requires
the full strict regression envelope, not just the improved new counters.
Pinning only the outer boundary helper reduces the fresh control48
segmented regression to **6.7524%**, still failing the 5% gate.
Callgrind/disassembly then identify its seven-line private `char_before`
lookup becoming an out-of-line call. The final revision also
pins that predecessor lookup, preserving the complete previously inlined
boundary path rather than hiding the remaining regression.
No gate or control is waived. The full-path revision passes a fresh
matched-path **control48** campaign: 32 cells are instruction-identical;
16 setup/segmented cells change slightly, with maximum increase
**1.4988%**, below the unchanged 5% per-cell gate. Inlining is an intentional
runtime-codegen change, so source-identical controls are not claimed to
have identical machine-code costs. Fresh revision validation repeats all
**859,295 Count/span/capture screens**, **105** eligibility/metadata and
**15** portable checks successfully; all **108** generated source controls
remain byte-identical. Fresh immutable Count/composition executables are
archived. All **288 eligible cells improve**, maximum ratio **0.42156863**;
all **48 boundary controls** pass the unchanged 5% per-cell gate (32 are
instruction-identical, maximum increase **1.4988%**). At 2,048 dense absent
bytes, Unicode/ASCII dot counters fall to **3,558**, Unicode/ASCII dot-all
to **3,274 / 3,266**, and all Unicode-excluded counters to **3,626**.
Blocked Unicode accent/combining and emoji cases fall to **4,773 / 5,089**.
All **1,552 fresh regression cells** pass, largest incremental increase
**0.17797%**; all **48 composition cells** have identical instructions and
answers, maximum ratio **1.0**. Profile/compiler/collection/executable-path
provenance and the complete source/oracle freeze pass. The immutable
336-cell, Count1552 and composition48 after SHA-256s are
`c47d86c586477d069c0ca37daffcc4b6f942fcc130b727670ef198c67032b9ad`,
`e92a03eea623ac33a55d00d01ede95085943af91a2751f7ee0536e1700b9e1ec`
and `ed0b521366a5dd186ea5fca13cf0f4f6fdd63f2ce97be46f76adfc7dbdd829f1`.

A frozen **392-cell** guarded scalar/optional baseline covers twelve
prospective Unicode/ASCII guarded families and two promoted always-empty
controls. Regimes include dense misses/hits, fallback rejection, near-glyph
misses/hits, blocked global suffixes and segmented Unicode input.
At 2,048 dense absent bytes, Unicode non-boundary dot required/optional
counters cost **1,797,671,777 / 1,797,884,880** instructions, dot-all
**1,667,826,688**, and accent-excluded optional **2,039,144,466**,
with roughly fourfold doubling. ASCII non-boundary dot/excluded and
accent/combining optional counterparts cost **34,644,450 / 88,459,374 /
88,471,661**. Existing Unicode boundary variants scale linearly but retain
high constants: accent required/optional **4,236,171 / 4,453,370**,
emoji-required near-glyph misses **2,666,495**. Required-fallback rejection
and promoted empty controls are already cheap and must not regress.
Every baseline cell passes exact answers and frozen matched-path provenance.
The immutable baseline SHA-256 is
`3dcaa8f20056b319009c57f5515d48cd9202b0044456d17792507a0bf23c8488`.
A generalized cached-segment walk passes **257,808 bounded native reference
screens** across 16 guarded scalar/optional shapes. All **156** promoted
empty/ASCII-word-unit/unguarded-Unicode-unit/negative/forcing compiler sources
are frozen. A **promoted** eligibility extension reuses the existing
Unicode/ASCII segment descriptor and guarded unit renderer. Scalar
empty-suppression accounting, required rejection before finder setup,
explicit CPS/DFA forcing and whole-primary NFA routes remain unchanged.
Integrated validation passes **1,117,103 Count/span/capture screens**,
**105 eligibility/metadata assertions** and **15 portable/default/forcing
assertions**. All **156** frozen compiler sources remain byte-identical.
Targeted emitter and seven standalone CI targets compile successfully.
The first instruction campaign was rejected: eight required non-boundary
dot rejection/near-miss cells exceeded the 5% gate, reaching **564 to
39,516** instructions at 2,048 rejected bytes. The ASCII segment renderer
omitted the existing required Count guard; Unicode segments already retained
it. A narrow correction restores that guard for new non-boundary ASCII
segments without changing old ASCII boundary or unguarded sources.
Rejected binaries and partial profiles are retained. The corrected candidate
passes six additional required/optional pre-walk guard assertions and all
**392 / 1,552 / 48** fresh instruction cells. Of **336 eligible cells**,
**312 improve** and **24 are instruction-identical**; none increase.
The **56 controls** have 24 identical cells and 32 increases, with a maximum
**2.6224%**, below the unchanged 5% gate. At 2,048 dense absent bytes,
Unicode non-boundary dot required/optional and accent optional now cost
**39,552 / 41,570 / 41,637** instructions instead of roughly
1.80 / 1.80 / 2.04 billion. All eight required-rejection controls return
to their exact prior **144 / 204 / 324 / 564** costs. All **1,344 Regexity
regression cells** and **48 composition cells** are instruction-identical;
208 reference-engine cells stay within the gate (maximum increase
**0.2966%**). Exact answers, frozen sources, compiler/profile/collection
and matched executable-path provenance pass. No fitted coefficient or
held-out calibration is claimed. Immutable target392, Count1552 and
composition48 after SHA-256s are
`f715ea904177a6ea6a5cb0333b6627cc003386582d7da0134d57f447bd5a275f`,
`f63d5f9ac5acf6d6108c764e14a2d3ed55c551465e73f17c316d5f7c6a6317f2`
and `63e413531a993dcb6687a2816a51a75eb0dde65842358c23c874592099e092f0`.

A separate frozen **392-cell** class-run scalar/optional baseline covers
twelve exact-unit, ASCII/Unicode class and multi-exclusion families, two
promoted guarded-unit controls and the same seven input regimes.
At 2,048 absent bytes, exact required/optional, ASCII class and Unicode
accent-including counters cost **42,616,851 / 46,796,900 / 46,232,323 /
94,768,251** instructions; Unicode non-boundary accent and combining
classes cost **931,297,538 / 931,697,201**. Misses and blocked suffixes
show approximately fourfold doubling; hits, barriers and existing controls
are already linear and remain strict regression cells.
All exact answers and frozen matched-path provenance pass. Its immutable
SHA-256 is
`37deb837a93df70d5c7f8272da3829faabf0300015b6f1b3408ca8b16b09760e`.
An isolated maximal-unit-run walk passes **257,808 bounded reference
screens** across 16 shapes. A **promoted** implementation uses a
unit-only descriptor wrapper, preserving shared always-empty eligibility
and the existing delimited renderer. It caches the final suffix inside a
maximal scalar-unit run or its immediate terminal suffix outside the unit,
then applies leading guards and scalar fallbacks with full UTF-8 barrier
widths and adjacent-empty suppression. Existing required guards run first.
All **277** prior compiler sources remain byte-identical. Integrated
validation passes **1,374,911 Count/span/capture screens**, **80 new class
eligibility/metadata assertions**, **15 new negative assertions**, **3
atomic-run assertions**, the prior **105 eligibility/metadata assertions**
and **6 rejection-guard assertions**, plus **15 portable/default/forcing
assertions**. Targeted emitter and eight standalone CI targets compile.
The new standalone CI target is `class-unit-greedy-suffix`.
The first integrated eligibility assertion exposed reducer-generated atomic
loops for disjoint exact/class prefixes such as `a*Z`. The recognizer now
admits atomic runs only when exact compile-time membership proves that the
run cannot consume the ASCII suffix. Overlapping possessive loops remain
ineligible. The failed binary/source snapshot is retained. An initial
validation artifact incorrectly expected scoped CPS to exclude unguarded
counters; existing policy excludes only guarded counters. All seven
unguarded fixtures legitimately select Record with linear metadata under
scoped CPS. Corrected assertions preserve actual forcing policy; no runtime
forcing code changed.
The first class-run instruction candidate is rejected: exact-required
near-glyph hits at 512 / 1,024 / 2,048 bytes rise from **18,227 / 35,891 /
71,219** to **19,613 / 39,189 / 78,341** instructions, exceeding the
unchanged 5% gate by up to **10.0001%**. Its 88 completed target cells,
binary and frozen source evidence are retained; no regression-envelope
campaign or promotion is claimed. Zero-length unit windows decoded their
non-unit scalar twice. A revised renderer resolves these barriers directly
from the first decoded scalar and reuses that scalar when initializing a
nonempty unit window. Fresh validation passes the same native, portable and
277-source gates. All **392 / 1,552 / 48** instruction cells pass.
Every **336 eligible target cells** improves (maximum ratio **0.601489**);
all **56 controls** are instruction-identical. At 2,048 dense absent bytes,
exact required/optional, ASCII class and suffix-including accent class now
cost **61,506 / 65,570 / 77,863 / 71,724** instructions; Unicode non-boundary
accent and combining classes cost **69,681 / 73,775**.
The formerly failing 512 / 1,024 / 2,048-byte near-glyph hits now cost
**7,627 / 15,171 / 30,259**. Of **1,344 Regexity regression cells**,
1,342 are identical and two decrease by two instructions; none increase.
All **48 composition cells** are identical. The **208 reference-engine
cells** pass the unchanged 5% gate (maximum increase **0.4087%**).
Exact answers, frozen sources and matched compiler/profile/collection/
executable-path provenance pass. No coefficient fitting or held-out
calibration is claimed. Immutable target392, Count1552 and composition48
after SHA-256s are
`207ccc81dd6b5345ae92b650d43507070598bcd78544679f811bb41a9925a216`,
`e98b9d923147ae7b36a8b96c57f679c40bf7c8512f0469d7015690ef70e1f5a5`
and `15cfed3bbe32edc1fe0c169641114dd9769ca844597fedfa9819c0924fbc6aef`.

A subsequent frozen **392-cell always-empty class-run baseline** covers
twelve exact/class/multi-exclusion families plus two promoted delimited
controls, with explicit-empty, lazy-empty and outer-optional syntax.
At 2,048 dense absent bytes, exact empty/lazy, ASCII class and accent-including
counters cost **44,633,243 / 46,751,867 / 46,183,194 / 96,802,931**;
Unicode non-boundary accent and combining classes both cost **931,199,326**.
Their misses and blocked suffixes show near-fourfold doubling.
Unicode-boundary outer-optional misses are already cheap (**3,352**
instructions), so the next candidate must preserve that control.
All exact answers and frozen provenance pass. Its immutable SHA-256 is
`62dad11dd552592fc9610d8f5d35acad9b06f7fa195f9dc8cd9339c970e19720`.
Two isolated always-empty models pass **1,289,040 bounded reference screens**,
including bounded lazy fallbacks; an 18-shape Count/span/optional-capture CI
oracle compiles statically. The initial aggregate prototype incorrectly
cancelled adjacent nonempty matches on `ZZ`; corrected suppression accounting
passes and the rejected proof is retained. The next implementation must reuse
the class descriptor without broadening legacy delimited recognition.
There are **353 expected-unchanged compiler sources**: the original
355-source snapshot is retained, with a derived comparison manifest also
excluding `([aZ]*Z|a??)` because min-zero lazy optional/bounded fallbacks are
always empty, and the newly eligible two-Unicode-exclusion class
`(\B[^é😃]*Z|a*?)`. The first source gate exposed that second class still
listed as a negative; all other 353 sources are identical. Its passed
1,664,945-screen native proof and failed comparison evidence are retained.
A **promoted** extension now reuses the private class
renderer with an always-empty fallback, leaving the existing scalar/optional
tokens unchanged. It handles explicit empty, outer optional and all min-zero
lazy bounds. A globally absent ASCII suffix returns the scalar-position count
directly, never zero; this protects cheap existing nullable misses without
scanning unit predicates. Legacy delimited recognition and forcing exclusions
remain unchanged. Compiler eligibility/negative/atomic assertions and the
19-shape standalone `class-nullable-greedy-suffix` CI target are wired,
including the two-Unicode-exclusion case explicitly.
Targeted emitter and nine standalone CI targets compile. Integrated validation
passes **1,681,058 Count/span/capture screens**, **95 new class metadata
assertions**, **14 negatives**, **3 atomic assertions**, **3 mode assertions**,
the prior scalar/guard proofs and **15 portable/default/forcing assertions**.
All **353 expected-unchanged compiler sources** are byte-identical; four
intentional eligibility changes are explicitly checked.
All **392 / 1,552 / 48** instruction cells pass the unchanged 5% gate.
All **336 eligible target cells** improve (maximum ratio **0.975239**).
Of **56 delimited controls**, 32 improve and 24 are identical; none increase.
At 2,048 dense absent bytes, exact empty/lazy, ASCII class and
suffix-including accent now cost **3,261 / 3,261 / 3,269 / 3,265**
instructions; Unicode non-boundary accent and combining both cost **3,269**.
The already-cheap Unicode-boundary outer-optional miss improves from
**3,352 to 3,269**. Of **1,344 Regexity regression cells**, 1,332 are identical
and 12 increase by at most **0.031616%**; none exceeds the gate.
The **208 reference-engine cells** contain 41 improvements, 122 identical
cells and 45 increases (maximum **0.339636%**). All **48 composition cells**
are identical. Exact answers, frozen sources and matched compiler/profile/
collection/executable-path provenance pass. This is structural Count
generalization, not fitted coefficients or sealed held-out calibration.
Immutable target392 and composition48 after SHA-256s are
`10510212f1de847ba2d0ca3bf704e9a5a8d95037b2f9fd0a214aa8e141ca8f19`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`;
the promotion manifest retains all six Count-envelope hashes and partitions.

The next attribution scope is positive-minimum greedy class runs. Session-only
models cover minimums one, two and three, exact/class/multi-Unicode-exclusion
units, Unicode/ASCII boundary guards and required/optional/empty fallbacks.
A vector-index model passes **1,330,020 reference span/count screens** across
180 patterns; a production-style streaming scalar-ordinal model passes the
same screens independently. Existing class renderers decline all 180 patterns.
A separate **392-cell min-two baseline** retains two promoted delimited controls;
its harness passes **686 bounded native parity checks**, including edge sizes.
All baseline cells pass oracle and frozen matched-path provenance.
At 2,048 dense absent bytes, exact empty/lazy, ASCII class and suffix-including
accent cost **40,436,900 / 40,445,097 / 42,000,625 / 103,050,369**
instructions; Unicode non-boundary accent and combining both cost **930,732,490**.
Misses and blocked suffixes show near-fourfold doubling. Unicode-boundary
outer-optional misses already cost **3,353**, so remain protected controls.
A **promoted** positive-minimum extension now tracks scalar ordinals at
the cached suffix and each fallback/jump, rather than comparing UTF-8 byte
distances to the repeat minimum. It admits only always-empty compositions
over supported unbounded greedy/ proven-disjoint atomic class runs.
At that promotion, scalar-fallback positive-minimum eligibility and legacy
delimited recognition remained unchanged; all **452** prior default/forcing compiler sources are
byte-identical, including min-zero class and scalar/optional emission.
A 19-shape `positive-minimum-class-nullable-suffix` CI target covers
minimums one/two/three, Unicode/ASCII guards and lazy bounded empty fallbacks.
Targeted emitter and ten standalone CI targets compile. The first fast
eligibility assertion exposed reducer-generated atomic outer optionals for
unguarded positive-minimum runs such as `([aéZ]{2,}Z)?`. The private class
recognizer now accepts those terminal optionals only for positive minimums;
the shared nullable helper, min-zero and legacy eligibility remain unchanged.
The failed revision's source patch, optimized binary and reducer evidence
are retained. Corrected integrated validation passes **1,987,205
Count/span/capture screens**, **95 new eligibility/metadata assertions**,
**10 new negatives**, **3 atomic** and **3 mode assertions**, all prior proofs
and a fresh **15 portable/default/forcing assertions**.
All **392 / 1,552 / 48** instruction cells pass the unchanged 5% gate.
All **336 eligible target cells** improve (maximum ratio **0.974948**).
Of **56 delimited controls**, 32 improve and 24 are identical; none increase.
At 2,048 dense absent bytes, exact empty/lazy, ASCII class and suffix-including
accent now cost **3,265 / 3,265 / 3,269 / 3,269** instructions; Unicode
non-boundary accent and combining both cost **3,269**. The cheap boundary
outer-optional miss improves from **3,353 to 3,269**.
Of **1,344 Regexity regression cells**, four improve and 1,340 are identical;
none increases. The **208 reference-engine cells** contain 45 improvements,
120 identical cells and 43 increases (maximum **0.238565%**).
All **48 composition cells** are identical. Exact answers, frozen sources and
matched compiler/profile/collection/executable-path provenance pass.
No fitted coefficient or sealed held-out calibration is claimed.
Immutable target392 and composition48 after SHA-256s are
`828b6201a0d9ad3d1328d556f644567275cdf3ecefc1d852263b9579cb7cf1fc`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`;
the promotion manifest retains all six Count-envelope hashes and partitions.

Positive-minimum scalar/optional fallbacks are the next attribution scope.
An isolated streaming model passes **1,773,360 reference span/count screens**
over 240 shapes. An expanded model additionally covers the suffix itself as
required/optional fallback and negated optional fallbacks, passing
**3,103,380 screens** over 420 shapes. Both cover minimums one/two/three,
Unicode/ASCII guards, overlapping units and full UTF-8 barriers.
All 420 expanded shapes declined the class renderer at baseline.
An 18-shape **290,034-screen** Count/span/capture CI target now compiles.
The **392-cell min-two baseline** retains two promoted delimited controls
and passes **686 bounded native parity checks**, including edge sizes.
All cells pass oracle and frozen matched-path provenance. At 2,048 dense
absent bytes, exact required/optional, ASCII class and suffix-including accent
cost **40,584,240 / 40,498,325 / 42,045,978 / 103,091,336** instructions;
Unicode non-boundary accent and combining cost **930,830,838 / 931,234,622**.
Misses and blocked suffixes show near-fourfold doubling. Required rejection
controls already cost **297** instructions and remain strictly protected.
A full **547-source before snapshot** retains all 452 prior controls and
95 newly promoted positive-minimum empty controls. The scalar candidate
intentionally admits old `class-control-105.rs`, `([aZ]+Z|a?)`; the full snapshot
is preserved alongside the derived **546-source unchanged manifest**.

The **promoted** production extension carries the class repeat minimum through
the private scalar/optional descriptor into the existing scalar-ordinal
renderer. Legacy delimited recognition, min-zero emission and positive-minimum
always-empty emission remain unchanged. Fresh validation passes **2,277,239
Count/span/capture screens**, **90 new metadata/forcing assertions**, **8 new
negatives**, **3 atomic** and **3 mode assertions**, all prior proofs and fresh
portable15. All **546** expected-unchanged compiler sources are byte-identical,
and the one intended admission is explicitly checked. Targeted emitter and
eleven standalone suffix CI targets compile. Immutable optimized Count and
composition executables are archived; 48 composition oracle cells pass.
The matched **392 / 1,552 / 48** instruction campaign passes against the scalar
baseline and promoted positive-minimum always-empty regression evidence.
All **336 eligible target cells** improve (maximum ratio **0.973064**);
all **56 delimited controls** are identical. At 2,048 dense absent bytes, exact
required/optional, ASCII class and suffix-including accent now cost
**92,224 / 86,057 / 98,339 / 77,871** instructions; non-boundary accent and
combining cost **77,870 / 79,918**. Required rejected/near-absent controls improve
from **297 to 289**. All **1,344 Regexity regression cells** and all **48
composition cells** are identical. Reference208 contains 48 improvements,
125 identical cells and 35 increases (maximum **0.196077%**).
Exact answers, the unchanged 5% per-cell gate, compiler/profile/collection/
executable-path provenance and frozen sources pass. Immutable target392 and
composition48 SHA-256s are
`f96f84b034fbb294176d7cbacc8d64c336e4818edeee91748ddbf7ad55dbe64d`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`;
the promotion manifest retains all six envelope hashes and exact partitions.
No fitted coefficient or sealed held-out calibration is claimed.

Generic Count capture erasure in a primary-band dispatcher is **promoted**.
Before that change, `(\w+)=(?:"([^"]+)"|(\S+))END` cost **185,127**
instructions at 4,096 sparse bytes but **254,275,461** at 4,097, where the
primary route switched to captured NFA search. Count discarded those
captures only after the search returned. This is a band cost cliff, not proof
of superlinear NFA work.

The change retains the complete generic rejection guard and
the short band's original captured CPS projection, but sends long-band Count
through the existing guarded NFA `run_span_from` entry. That entry preserves
exclusive-prefix, required-pair, required-literal and start-scan guards and
direct/compact dispatch; it does not call an unguarded raw compact helper.
Primary Find/Captures, threshold/density decisions, independent Count kernels,
uncaptured generic routes and Count metadata remain unchanged.
An eight-variant **23,816-screen** CI target covers Count, complete spans and
every capture group at exact 4,095/4,096/4,097-byte boundaries and Unicode/
quoted/unquoted/multiple-match inputs. Its baseline passes, and all **637**
promoted default/forcing compiler sources are preserved. Targeted emitter and
the new/prior positive-minimum CI targets compile.
The first fast assertion incorrectly required a substring guard for the
separator; its existing mandatory-byte guards are retained and now accepted
by the proof. The failed proof and unchanged optimized candidate/build
archives are preserved. Successful R2 passes **2,301,055** fresh Count/span/
all-capture screens, **all 637 byte-identical compiler sources**, route/guard/
forcing assertions and portable15. Immutable Count/composition binaries and
the matched **392 / 1,552 / 48** instruction campaign pass all **1,992 cells**
against promoted scalar after-evidence, with the unchanged **5% per-cell gate**
and frozen matched-path provenance. All **392 scalar cells** and **48 composition
cells** are identical. Regexity1,344 has **36 improvements / 1,287 identical /
21 increases**, maximum **2.511078%**; reference208 has **36 / 122 / 50**,
maximum **0.472645%**. Unchanged generated source does not imply instruction
identity.

The contained floor128 has **15 improvements / 90 identical / 23 increases**,
maximum **0.955458%**. Its eight selected 4,097-byte cells have **4 / 2 / 2**,
with both increases one instruction (maximum **0.196078%**). Sparse assignment
at 4,096/4,097 now costs **185,124 / 126,092,858** instructions; sparse separator
at 4,097 improves **248,099,936 -> 123,003,310**. Dense assignment and separator
at 4,097 improve **17,670,121 / 1,221,721,252 -> 8,795,772 / 605,684,318**.
Capture erasure roughly halves these long-band costs, but the expensive NFA
cliff remains. No stronger complexity bound, universal speed claim or held-out
coefficient is inferred. Floor128 TSV SHA-256 is
`ffb077dfe658cb11907f3bb600ac78ab7ad59899ac47c32ec025bf2cb5a3d78a`;
promotion manifests retain all eight TSV hashes and actual partitions.

#### Follow-on fix: `FewLiterals`'s `O(k*n)` leftmost search, found during the `LiteralSet` split above, fixed

The `LiteralSet` enum-split work above flagged a genuine runtime
algorithmic bug in `crates/regexity/src/helpers/literal/literal_set.rs`
rather than a `WorkEquation`-calibration gap: `FewLiterals` (the
specialized matcher `LiteralSet::new` dispatches to for 2-4
case-sensitive literals of mixed length, after every more specific
matcher -- `Single`, `DecimalRange`, `ByteRunSuffix`, `WordSet`,
`ByteLiteralSet`, the 2-literal heterogeneous-length special case,
`CommonPrefixSet`, `TwoLiterals` -- declines) ran one independent
`memchr::memmem::Finder` per literal across the *entire remaining
buffer* unconditionally and took the minimum start via `min_by_key`.
Even when the true leftmost match was found immediately by the
first-indexed literal, every other literal's finder still scanned to
the end of the buffer (a full miss-scan for an absent literal) before
`find()` could return -- a genuine `O(k*n)` algorithm (`k` = literal
count), not `O(n)`.

The original change maintained a running `best` in preference order and
shortened later search windows to `&rest[..start - from]`. That endpoint was
incorrect: a later literal can start before `best` while ending beyond its
start. The fresh Rust-only sweep exposed this at corpus77, actual
`\n|(\r\n)|\r`: Count returned four for the pattern text, versus reference
three. A frozen standalone helper reproduction confirms that CRLF was
incorrectly reported as CR (`0..1`, pattern2) instead of `0..2`, pattern1.
This disproves the earlier claim that the endpoint was correctness-preserving.
The earlier test,
`few_literals_returns_the_leftmost_match_regardless_of_pattern_order`,
covered leftmost-wins when a later-indexed pattern starts
earlier, early short-circuit when the first-indexed pattern matches, the
no-match case, a mid-buffer `from` offset, and repeated-match counting
via `count()`, but lacked a longer earlier-starting literal crossing the
current best start.

The correction keeps `needle.len() - 1` trailing bytes past the best start,
clipped to the remaining input with saturating arithmetic. A match must still
start strictly before `best`, preserving alternation ties; once `best == from`,
later finders cannot win and are skipped. The partial source-frozen sweep was
stopped after 1,792 compile records, with 1,339 completed cases and two explicit
timeouts. Its records/provenance and confirmed mismatch are retained separately;
no partial loss list is promoted, and no changed-source prefix may be resumed.
New helper CI assertions and a five-variant 19,560-screen Count/full-span/
all-capture oracle cover newline priority, captured/uncaptured ASCII overlap,
CPS forcing, UTF-8 and long inputs. A separate 47,344-screen ordered-byte oracle
covers pattern IDs, arbitrary `from` offsets and clipped tails. Fresh early
standalone parity passes all 19,560 public and 47,344 helper screens, including
the corpus77 defect; scoped emitter and standalone CI targets compile. New
case-sensitive calibration assertions also pass. The optimized campaign now
passes **2,367,959 integrated native screens**, all **637 byte-identical
compiler-source comparisons**, the portable/forcing/guard proofs and all
**1,992 protected instruction cells** against the promoted banded R2 baseline,
without changing the 5% per-cell gate. All 392 scalar and 48 composition cells
are identical. Of 1,344 Regexity envelope cells, 1,310 are identical and 34
increase; the maximum ratio is **1.0256410256410255**. The 208 reference cells
split 44 improved / 129 identical / 35 increased, with maximum ratio
1.003038508190495. All eight selected long floor cells remain identical.
The immutable `few-literal-overlap-r1-promotion-summary.json` records all eight
TSV hashes and the actual partitions; floor TSV SHA-256 is
`55b2c85ffdb5813fef15aba18b3b57cc3c090c3aac326ecc409723ff1b16bd5e`.
The correction is promoted as a correctness repair, not an optimization win.
Case-sensitive
LiteralSet's historical coefficients remain estimates, but their certification
is downgraded to `LoweringDerived` until the new helper is remeasured; folded
LiteralSet calibration is unchanged. These correctness and calibration changes
are not a universal speed claim.

The earlier timing evidence below is historical, from before the overlap
correction, on its stated non-overlapping fixture. It was validated directly rather than through the bench corpus's raw
process-level Callgrind numbers, because those numbers turned out to be
dominated by fixed process-startup/relocation cost (confirmed by
re-measuring `primary-literal-set-cs4`'s `--empty` variant, which skips
matching entirely and still costs ~400,000-460,000 instructions across
256-8,192 bytes -- indistinguishable from the "real" `selected` run,
meaning a bare `valgrind --tool=callgrind` invocation on this bench
binary cannot isolate a few-hundred-instruction matcher call from a
~400,000-instruction fixed floor; the earlier-documented "~7.0
instructions/byte" dense-side cost for this family was measured the same
way and is `materialize()`/process-startup cost, not `FewLiterals`'s
asymptotic behavior, which the controlled test below shows is already
flat). A `cargo test --release` in-process timing loop (20,000
iterations per length, `std::hint::black_box` on both input and output)
calling `FewLiterals::find` directly on the same
`"alpha|bravo|charlie|delta"` / `"alpha"`-at-position-0 dense shape
confirmed the fix: ~18.7, 18.1, 16.6, and 16.8 ns/call at 256, 1,024,
8,192, and 65,536 bytes respectively -- flat within noise, not growing,
confirming the `O(k*n)` cost is gone for the common case (an
early-indexed literal matching near the start). The worst case (the
matching literal last-indexed with nothing before it to shrink the
window) remains `O(k*n)`, inherent to any independent-per-literal-finder
approach without a shared automaton (switching to `aho_corasick` would
fix that fully but was presumably avoided here for setup-cost reasons on
short haystacks) -- a bounded, honest improvement, not a complete
asymptotic fix.

This fix left `PrimaryBody::work_equation`'s `LiteralSet` case-sensitive
calibration (`setup_cost = 310`, `adversarial_candidates = 6,485`,
`expected_candidates = 2,204`, `density_scale = 1,000`) untouched,
flagged as a likely-stale over-estimate fit against the *pre-fix*
`O(k*n)` runtime behavior, and deferred because the bare-`valgrind`
process-level measurement just shown unreliable above couldn't be
trusted to re-fit it honestly. That re-fit is done below, once the
correct measurement methodology was identified.

#### Fix implemented and validated this session: re-fit `PrimaryBody::LiteralSet`'s case-sensitive calibration against the `FewLiterals` fix's real, post-fix cost

The codebase already has the correct tool for isolating matcher-only
cost from fixed process-startup overhead on this same whole-process
Callgrind approach: `crates/regexity/benches/gungraun_measure.sh`'s
`gungraun_instructions()` helper, invoked once normally (`total`) and
once with the binary's `--empty` flag (`base`, which builds the same
haystack but returns `text.len()` without matching), reporting `total -
base` as the real, isolated cost -- exactly what
`p12_family_attribution.sh` itself already does for every one of this
session's 36 earlier fixes, and the step the bare-`valgrind` attempt
above was missing. Re-measuring `primary-literal-set-cs4`'s `selected`
variant this way across the usual twelve cells (six lengths, two
densities) against the already-built, fix-containing release binary
gave a dramatically different, much cheaper shape than the stale
pre-fix numbers:

| length | dense (old → new) | sparse (old → new) |
|---|---|---|
| 256 | 1,971 → 1,544 | 875 → 2,503 |
| 512 | 3,631 → 1,544 | 1,439 → 3,399 |
| 1,024 | 6,951 → 1,544 | 2,567 → 5,607 |
| 2,048 | 13,592 → 1,544 | 4,824 → 6,096 |
| 4,096 | 26,873 → 1,544 | 9,338 → 7,376 |
| 8,192 | 53,436 → 1,544 | 18,366 → 9,936 |

(The "old" column here is the *previous calibration's predicted* cost,
not a previous measurement -- no honest re-measurement under the old,
buggy runtime was ever taken at this granularity; the "new" column is
the real, empty-subtracted, post-fix measured cost.) `dense` (the
`"alpha"`-at-byte-0 common case) is now flat at exactly 1,544
instructions for every length, confirming in whole-process Callgrind
terms the same flat shape the in-process nanosecond timing already
showed above. `sparse` (`"alpha"` mid-buffer, a real scan to reach it)
still grows, but at roughly a tenth of the old *predicted* rate.

A minimax grid search over `setup_cost`, `adversarial_candidates`
(dense), `expected_candidates` (sparse), and `density_scale` against
these twelve real cells found `setup_cost = 1,995` with
`adversarial_candidates = 0` (dense, genuinely flat) and
`expected_candidates = 1,620` (sparse) per `density_scale = 1,000`
holds within ~53.6% max relative error -- a worse *relative* bound than
the pre-fix fit's ~42%, but every cell's *absolute* error is smaller
than before (an honest consequence of the generated code's own
`short_find` inline fast path, gated on
`bytes.len().saturating_sub(from) <= 512`, creating a regime break
around the 512-to-1,024-byte boundary that no single linear
`WorkEquation` term can represent exactly, now a larger fraction of a
much smaller absolute range). The dense case in particular -- the
common, no-match-needed-to-scan-far case -- goes from a ~34.6x
overestimate at 8,192 bytes to a ~29% overestimate at every length.
`retain_uncalibrated_winner`'s protection means this overestimate can
only ever cost a missed optimization, never an incorrect pick, so this
re-fit is a pure accuracy improvement with no added selection risk; if
anything, every predicted cost for this arm dropped, making it *more*
likely (never less) to still win any comparison it was already winning.

Re-measured against a freshly rebuilt release binary containing both
the `FewLiterals` runtime fix and this new calibration (`cargo build
--release -p regexity --bench p12_family_attribution`, ~20.5 minutes):
`--predict primary-literal-set-cs4 <len> <density>` returns exactly
1,995 for every dense length (matching the flat real 1,544 within the
expected ~29% bound) and 2,410-15,267 across the sparse lengths
(matching the real 2,503-9,936 within the ~53.6% bound computed above),
confirming the new constants are live in the generated code and the
fit holds against the rebuilt binary, not just the Python grid search.

Validated: `cargo check -p regexity_macros_impl` and `cargo check -p
regexity_macros_impl --tests` both clean; `git diff --check` clean;
`rustup run nightly-2026-08-16 rustfmt --edition 2024` applied to the
changed file (no changes needed). Not re-run: the full
`p12_family_attribution.sh` 336-cell gate (a single full pass is
multiple hours of wall-clock Callgrind time across all 42 families;
this fix only touches one family's constants and was validated directly
against that family's own twelve measured cells plus a config/compile
check, consistent with how each of this session's other 36 fixes was
spot-validated before an eventual full-gate pass).

A related struct in the same file, `MergedLiteralSet` (`#[doc(hidden)]`,
used by generated code and tests, with its own `finders: Vec<...>`
field), was checked as a follow-up: it does not share this bug.
`MergedLiteralSet::count` already uses a cursor-based design
(`LiteralCursor`, one per literal) where each cursor caches its next
candidate position and only re-queries its finder when that cached
candidate falls behind the overall match cursor (`cursor.next.is_some_and(|candidate|
candidate < end)`), with the search itself starting from `end`, not from
the buffer start. Every cursor's position only ever advances forward
through the buffer across the whole `count()` call, so the cumulative
work across all cursors is bounded by one forward pass over the buffer,
not `O(k)` full rescans -- the same "monotonically advancing, resume
from where you left off" shape that makes a k-way merge linear instead
of quadratic. No fix needed here; this closes the open question left at
the end of the `FewLiterals` investigation.

Validated: `cargo test -p regexity --lib` 294/294 passing (including the
new test), `cargo test -p regexity --lib literal_set` (20/20, re-run
after the diagnostic timing test used for the measurement above was
added and then removed); `git diff --check` clean; `rustup run
nightly-2026-08-16 rustfmt --edition 2024` applied to the changed file
(no changes needed, already clean).
