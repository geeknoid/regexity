# TODO

Outstanding work on `regexity`. This file answers exactly one question: what is
still worth doing to this codebase? Work that is finished and work that was
considered and rejected are both **deleted** — they live in the git history, and
if a rejection needs to be remembered it belongs in
[DESIGN.md](DESIGN.md), not here. Everything below is actionable.

## Contents

### Performance

- [P17](#p17) — Close the remaining numeric and version Count deficits
- [P18](#p18) — Extend restart-scaling protection beyond Count
- [P19](#p19) — Select the forced-backend instruction lower envelope

### Competitive feature gaps

- [CFG1](#cfg1) — Add one-pass multi-pattern match iteration with pattern IDs and spans

### Features

- [F1](#f1) — Expose the remaining pattern diagnostics through the reporting API

### Documentation

- [D1](#d1) — Document downstream `build-override` / `opt-level = 2` profile guidance for `regexity_macros_impl`

### Benchmarks

- [B1](#b1) — Attribute generator and generated-Rust compilation costs separately
- [B9](#b9) — Benchmark downstream proc-macro wall time at `opt-level = 0` and real `proc_macro` bridge mode
- [B10](#b10) — Isolate and attribute the `codegen_facts()` overhead and recorded `email`/`deep_nest`/`folded_memo_warm` jumps

## Performance

<a id="p17"></a>
### P17 — Close the remaining numeric and version Count deficits

**Area:** default matcher, backend selection and long-haystack scans · **Priority:** Critical · **Effort:** Large
**Evidence:** Documented · **Expected impact:** close remaining Count deficits of 1.64 times the reference instructions for failed numeric-version boundaries and 1.18 times for mixed-width ASCII numeric alternation. The achievable reduction and the share of application work remain unknown.
**Risk:** preserve Unicode classes, leftmost-first selection, captures, and fallback budgets. An ASCII fast route needs a correct Unicode fallback. No unsafe is required.
**Scope:** two numeric/version expressions, sampled from the approved partial baseline.

ASCII numeric alternation uses 2,751 instructions on mixed digit widths,
against 2,340 for the reference.
Its row-offset Count walker retains candidate runs that the proven short-word
filter cannot reject.
Profile residual candidate validation and traversal of long failed words
before changing the shared scanner.

- `perf_baselines/runs/valid-alternation-restarts-ir-verified-2026-11-29/reports/matcher_loss_families.json` — current mixed-width and numeric-version boundary deficits
- `crates/regexity_macros_impl/src/emit/nfa.rs` — ASCII Count selects the row walker independently of the primary matcher
- `crates/regexity_macros_impl/src/emit/ascii_row_count.rs` — row-offset Count walk preserves preferred ends and restart context

The numeric-version boundary-near workload uses 47,192 instructions against
28,702 for the reference, a 1.64-times deficit.
These are sampled Count deficits, not evidence about application-wide cost.

- `crates/regexity_macros_impl/src/emit/segmented_scalar_count.rs` — class-run Count retains Unicode handling and failed-word skipping
- `crates/regexity/benches/matcher_loss_families.rs` — exact compact workloads

Compare eligible candidate-filtered routes for the remaining
mixed-width ASCII alternation loss.
For segmented numeric versions, profile the residual failed-boundary work after SIMD word-run skipping.
Evaluate selective candidate prefilters and reverse confirmation before
micro-optimizing the state walk. If no competitive route exists, assess an
ASCII fast route with Unicode fallback or cheaper class-closure traversal.
Do not silently replace Unicode `\d` or `\w` with ASCII classes.
Preserve the alternation's actual escaping rather than rewriting it as
ordinary dotted-version syntax.
Drive P19 selection with measured instruction costs and retain held-out cases.

The pinned reference is `regex` 1.13.1 with `regex-automata` 0.4.18.
The current `Cargo.lock` checksum matches the partial baseline.
Its selector tries literal-only shortcuts, builds shared core engines, then
tries reverse-end, reverse-suffix, and reverse-inner strategies in that order.
That is a composition policy, not a universal instruction-cost optimizer.
Do not copy its offer order into our calibrated portfolio.

Regexity already extracts required inner literals, including a literal at the
head of a required repeated group. It also has forward-end-only nonempty DFA
Count and operation-specific capture-erased DFA construction.
Those are not missing features.
Trace whether the selected Count route retains them after lowering.
The bounded floor installs native NFA code after selection and retains portable
Count bodies or mandatory-literal guards. A whole-input presence guard is not
equivalent to searching each literal candidate and confirming its prefix.
Current ordinary operation reports cover the six expressions.
Forced-backend comparisons and held-out calibration remain incomplete.

- [Pinned upstream selector:81](https://github.com/rust-lang/regex/blob/e6ad938198e68339a593f85d228f2d44cb54718f/regex-automata/src/meta/strategy.rs#L81) — literal extraction and ordered strategy composition
- [Pinned upstream reverse-inner proof:1606](https://github.com/rust-lang/regex/blob/e6ad938198e68339a593f85d228f2d44cb54718f/regex-automata/src/meta/strategy.rs#L1606) — requires a proof that confirmation cannot hide an earlier match
- `crates/regexity_macros_impl/src/emit/heuristics.rs:60` — extracts the leading literal of a required loop body
- `crates/regexity_macros_impl/src/emit/plan/required.rs:484` — offers a `RequiredCandidate::ReverseLiteral`
- `crates/regexity_macros_impl/src/emit/regex.rs:10078` — nonempty Count needs only the forward match end
- `crates/regexity_macros_impl/src/emit/regex.rs:48974` — filters selected Count bodies for portability during NFA rerouting
- `crates/regexity_macros_impl/src/emit/regex.rs:49088` — full bounded-floor reroute names NFA as the chosen backend

**Done when:** retained instruction profiles and operation-specific availability
reports reproduce and minimize these losses. Resolve each candidate
by landing an instruction reduction with unchanged semantics and no new
greater-than-1% regressions, or close the proposed direction with numbers
showing no worthwhile gain. Classify residual losses as selection errors or
missing competitive kernels. A partial sweep must not claim full-corpus
dominance.

**See also:** P19

---

<a id="p18"></a>
### P18 — Extend restart-scaling protection beyond Count

**Area:** size-adaptive dispatch and long-haystack handoff · **Priority:** Critical · **Effort:** Large
**Evidence:** Documented · **Expected impact:** remove excessive restart work from the remaining Find/Captures fallback paths. Their achievable reduction and application share remain unknown.
**Risk:** preserve alternation priority, case folding, word boundaries, and complexity floors. Whole-run skipping is valid only when every branch permits it. No unsafe is required.
**Scope:** one error-detector expression across three captured miss regimes, sampled.

The native partial baseline records 604,549,373 instructions for error detector
`d1f4f4ae997d344d` on 4,096 `a` bytes and 154,627,932,413 on 65,536.
A 16-times input increase causes 255.77-times instruction growth.
The reference grows only 15.85 times.
On the large input, `sloop_77` and `sloop_88` each consume
77,311,639,552 instructions. They also dominate `literal_sparse`.
The pattern's two `[A-Za-z]+Error\b` and `[A-Za-z]+Exception\b` branches
are the likely sources: greedy consumption and suffix failure are repeated
at successive candidate starts.

Primary Find and Captures retain their existing hybrid/CPS fallback.
Their Unicode fallback and held-out restart shapes still need instruction
profiles and geometric checks.
The sampled Count results do not establish bounds for these operations.

- `perf_baselines/runs/error-unicode-ir-verified-2026-11-28/reports/matcher_loss_families.json` — operation-specific Count evidence, not a Find/Captures bound

Inspect routing, complexity attribution, and memoization exemptions for the
remaining operations rather than assuming that Count bounds every public method.
Prefer a linear state search or branch-specific suffix candidate filtering.
Reuse failed-run skipping only with its subset proof for the complete
alternation. The unanchored `caused by` branch can match inside a letter run,
so blindly skipping the whole run after another branch fails is invalid.

The reference's reverse-inner strategy also refuses unsafe early-return
ordering and retries through its core engine when candidate verification
overlaps previously scanned regions. Its safety policy bounds the combined
candidate and verification work, not only an individual matcher invocation.
Use that distinction when checking our memoization and Count work bounds.

- [Pinned upstream overlap retry:1677](https://github.com/rust-lang/regex/blob/e6ad938198e68339a593f85d228f2d44cb54718f/regex-automata/src/meta/strategy.rs#L1677) — repeated candidate verification triggers a quadratic-work retry
- `perf_baselines/snapshots/initial-2026-11-26-partial/reports/expressions_go_alternation_unicode_anchored_000.json` — recorded counters and retained raw-profile references
- `crates/regexity/benches/expressions/expressions_go_alternation_unicode_anchored_000.rs:37` — Rust error-detector declaration
- `crates/regexity_macros_impl/src/emit/emitter/loops.rs:225` — greedy loop first consumes characters to its end
- `crates/regexity_macros_impl/src/emit/emitter/loops.rs:233` — suffix continuation is retried while moving backward
- `crates/regexity/src/helpers/search.rs:122` — `start = step_forward(bytes, start, utf8)` retries after failure
- `crates/regexity/src/helpers/search.rs:131` — failed-leading-run skipping requires a strict-subset proof
- `crates/regexity_macros_impl/src/emit/regex.rs:48956` — a memoized polynomial route exempts the primary complexity floor
- `crates/regexity/benches/expressions/haystacks.rs` — retained geometric `a-run` inputs

**Done when:** the repeated-start cause is resolved on minimized and held-out
expressions. Land a measured instruction reduction without semantic or
greater-than-1% instruction regressions, or close a proposed technique with
results showing no gain. Promoted families stay within their declared work
bounds and show no unexplained greater-than-20-times instruction growth over
a 16-times input increase, including both sides of dispatch thresholds.

**See also:** P17, P19

---

<a id="p19"></a>
### P19 — Select the forced-backend instruction lower envelope

**Area:** operation portfolios, planner cost model and adaptive dispatch · **Priority:** Critical · **Effort:** Large
**Evidence:** Reconstructed · **Expected impact:** close selected-route instruction deficits where an eligible cheaper route exists. Reconcile the historical 540 closed / 316 open ledger with surviving reports before certifying those totals. Eligibility and achievable savings remain unmeasured.
**Risk:** preserve operation semantics, Unicode fallback, and backend budgets. Do not infer availability or a selection defect from a reference-engine strategy alone.
**Scope:** all 856 original loss identities from the stopped 202-group baseline, including 53 forced-backend controls. The historical ledger reported 316 open cases; its deleted evidence chain needs reconstruction.

Use every open loss from `arch-overhaul-full-ir-2026-12-09`, not only the
original six loss families.
The stopped run covers 202 of 635 benchmark groups.
The open targets span 87 benchmark executables.
Maintain the full identities, instruction counts, report hashes, source
revisions, and measurement status in the saved campaign state.
Use `optimization-burndown.json`, `optimization-current-state.json`, and
`optimization-open-targets.csv` in the current session's files as the
reconstructed inventory. All 856 baseline identities are recovered.
Keep fresh measurements separate from historical reports and conversation
recollections. Follow `optimization-current-state.json` to the retained
snapshot and verify its source archive against its paired `source-records.json`
before restoring code.

Baseline counts describe frozen code.
Measure newly added cases on the retained optimization source before
treating them as current losses.
Keep unmeasured cases open.
Keep candidate wins open until their full verification passes.
Keep forced-backend controls in a separate lane and preserve their explicit
backend restrictions.
Do not treat the historical 159 confirmed / 157 unmeasured split as current
evidence. The recovered inventory has 351 fresh wins, 286 historical wins,
219 fresh losses, and no cases needing an initial measurement.
Reconcile the remaining single-case gap against the remembered closure total,
including the two validated but unpublished short-input fixes, before
claiming the historical closure set is fully recovered.
Two additional measured losses outside the original 856 identities remain
open in `optimization-burndown.json`: the dense literal input for
`275c16a2c32de408` and the pattern-text input for `b44e9c09c6b65d35`.
Keep their parent measurements and discovery evidence separate from the
original-case totals.

Expression origin labels do not identify comparison engines.
Every paired reference in this inventory is Rust `regex`.

Use the 17 syntax cohorts in `optimization-batches.json` to organize the
initial traces.
These cohorts do not establish shared root causes.
After profiling, combine independent general-purpose changes into one
source revision.
Build their affected benchmark executables together, then run one bounded
verification batch.
Measure every input for each targeted expression and the affected winning
controls, not only the inputs that previously lost.
Require identical reference counts between each fresh parent and candidate
capture. Require every optimized case to beat both the original and current
`regex` counts. Record historical reference differences without relaxing
the previous-win or regression checks.
Do not restart the full baseline or automatically recapture all 109
executables to refresh the burndown.

- `perf_baselines/runs/arch-overhaul-full-ir-2026-12-09/manifest.json`: completed capture identities, report hashes, and frozen source
- `perf_baselines/runs/arch-overhaul-full-ir-2026-12-09/reports/`: all captured instruction comparisons
- `target/optimization-campaign/perf_baselines/runs/reverse-class-run-outlined-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-campaign/perf_baselines/runs/batch14-scalar-survivors-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-campaign/perf_baselines/runs/batch16-independent-end-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-campaign/perf_baselines/runs/batch20-scan-frame-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch23-anchored-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch25-disjoint-2026-12-11/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch28-prefix-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch30-paired-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch35-literals-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch37-terminal-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch42-independent-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch44-class-literals-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch45-fused-probe-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch48-short-kernels-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch51-byte-openers-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch53-count-guards-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch55-class-starts-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch61-short-window-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch67-four-changes-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch75-context-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch80-context-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch81-context-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch82-context-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch85-context-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch88-record-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch89-guards-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch90-fixed-runs-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch91-reverse-prefix-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch92-class-sets-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch93-short-suffix-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch95-checked-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch96-cleaned-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch97-checked-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch98-recheck-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch100-verify-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch101-verify-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch102-verify-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch103-verify-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch104-2probe-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch105-verify-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch106-probed-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch107-boundx-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch108-sparse-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch109-boundr-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch110-numtok-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch111-caches-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch112-numctx-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch113-optail-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch114-record-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch115-keyalt-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch116-fields-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch117-logrec-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch118-links2-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch119-openrs-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch120-numrec-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch121-numfld-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch122-mixnum-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch123-numtok-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch124-fieldp-0000-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch125-boundp-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch126-fields-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch127-upfxdf-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch129-uclass-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch130-mincls-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch132-altlit-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch134-prefcl-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch136-altlin-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch138-clslin-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch139-ranger-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch143-opener-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch145-litrun-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch146-fldprb-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch147-tripls-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch148-opnprb-main-2026-12-12/manifest.json`: retained comparison control for open-case measurements
- `target/optimization-next/perf_baselines/runs/batch149-prftal-main-2026-12-12/manifest.json`: retained comparison control for open-case measurements
- `target/optimization-next/perf_baselines/runs/batch150-wrdprb-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch151-lblrun-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch152-gnupg1-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch153-punct1-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch155-keywd1-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch156-record-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch157-marker-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch158-suffix-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch159-narwin-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch160-linpar-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch161-tagdfa-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch162-seppar-main-2026-12-12/manifest.json`: retained controls carried into the current reconciliation
- `target/optimization-next/perf_baselines/runs/batch163-fenced-main-2026-12-12/manifest.json`: latest retained optimization source and affected-target measurements
- `target/optimization-next/perf_baselines/runs/check158-wave08-0000-2026-12-12/manifest.json`: current retained-source measurements for Go anchored ASCII alternation
- `target/optimization-next/perf_baselines/runs/check158-wave08-0001-2026-12-12/manifest.json`: current retained-source measurements for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check159-keywd1-0000-2026-12-12/manifest.json`: retained parent control for JavaScript anchored ASCII alternation
- `target/optimization-next/perf_baselines/runs/check160-record-0000-2026-12-12/manifest.json`: retained parent control for Go anchored Unicode records
- `target/optimization-next/perf_baselines/runs/check160-record-0001-2026-12-12/manifest.json`: retained parent control for Go anchored Unicode field repetitions
- `target/optimization-next/perf_baselines/runs/check161-java08-0000-2026-12-12/manifest.json`: current retained-source measurements for Java anchored ASCII repetition
- `target/optimization-next/perf_baselines/runs/check161-java08-0001-2026-12-12/manifest.json`: retained parent control for Java anchored Unicode repetition
- `target/optimization-next/perf_baselines/runs/check162-marker-0000-2026-12-12/manifest.json`: retained parent control for Go anchored Unicode field repetitions
- `target/optimization-next/perf_baselines/runs/check163-wave09-0000-2026-12-12/manifest.json`: retained parent control for Go anchored Unicode repetition
- `target/optimization-next/perf_baselines/runs/check163-wave09-0001-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check165-suffix-0000-2026-12-12/manifest.json`: current retained-source measurements for .NET-origin anchored ASCII repetition
- `target/optimization-next/perf_baselines/runs/check166-wave10-0000-2026-12-12/manifest.json`: retained parent control for Go anchored Unicode repetition
- `target/optimization-next/perf_baselines/runs/check166-wave10-0001-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check167-pipe01-0000-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check168-flddfa-0000-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check169-wave11-0000-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check169-wave11-0001-2026-12-12/manifest.json`: current retained-source measurements for Go anchored Unicode nested repetition
- `target/optimization-next/perf_baselines/runs/check170-fenced-0000-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check170-fenced-0001-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check170-fenced-0002-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check171-shortg-0000-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check171-shortg-0001-2026-12-12/manifest.json`: retained parent control for Go Unicode repetition
- `target/optimization-next/perf_baselines/runs/check153-wave04-0000-2026-12-12/manifest.json`: bounded retained-source measurement of JavaScript anchored alternation cases
- `target/optimization-next/perf_baselines/runs/check153-wave04-0001-2026-12-12/manifest.json`: bounded retained-source measurement of Go anchored repetition cases
- `target/optimization-next/perf_baselines/runs/check154-wave05-0000-2026-12-12/manifest.json`: bounded retained-source measurement of Go anchored nested repetition cases
- `target/optimization-next/perf_baselines/runs/check154-wave05-0001-2026-12-12/manifest.json`: bounded retained-source measurement of Go anchored Unicode repetition cases
- `target/optimization-next/perf_baselines/runs/check155-wave06-0000-2026-12-12/manifest.json`: bounded retained-source measurement of Go Unicode repetition cases
- `target/optimization-next/perf_baselines/runs/check155-wave06-0001-2026-12-12/manifest.json`: bounded retained-source measurement of further Go Unicode repetition cases
- `target/optimization-next/perf_baselines/runs/check156-wave07-0000-2026-12-12/manifest.json`: bounded retained-source measurement of Java Unicode repetition cases
- `target/optimization-next/perf_baselines/runs/check156-wave07-0001-2026-12-12/manifest.json`: bounded retained-source measurement of Go Unicode repetition cases
- `target/optimization-next/perf_baselines/runs/check149-wave03-0000-2026-12-12/manifest.json`: bounded retained-source measurement of Go repetition cases
- `target/optimization-next/perf_baselines/runs/check149-wave03-0001-2026-12-12/manifest.json`: bounded retained-source measurement of JavaScript alternation cases
- `target/optimization-next/perf_baselines/runs/measure99-fresh-0000-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure99-fresh-0001-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure89-current-0001-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure89-current-0002-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure89-current-0004-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure89-current-0005-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure89-current-0006-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure92-current-0001-2026-12-14/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/measure92-confirm-0000-2026-12-14/manifest.json`: independently repeated measurements on retained source
- `target/optimization-next/perf_baselines/runs/check116-fields-0000-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check116-fields-0001-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check128-wave01-0000-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check128-wave01-0001-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check129-wave02-0000-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check129-wave02-0001-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check135-altlit-0000-2026-12-12/manifest.json`: source-identical retained measurements
- `target/optimization-next/perf_baselines/runs/check135-altlit-0001-2026-12-12/manifest.json`: source-identical retained measurements

For each pattern, operation and haystack regime, compare the instruction costs
of semantically eligible backends. The ordinary planner must select the lowest
achievable cost rather
than a backend that merely satisfies a complexity floor. A losing selected
plan when another Regexity backend wins is a planner or calibration defect; a
cell where every Regexity backend loses is an implementation gap, not a planner defect.

Optimize the planner lexicographically: first eliminate the number of losing
cells, then the worst absolute instruction deficit, then total deficit, and
only then improve already-winning cells. Generate a bounded length or density
dispatch only where different forced backends win different regimes and its
own instruction cost is recovered.

Use the existing callable operation portfolios and `emit/plan/lower.rs`.
Distinguish unavailable candidates, mispriced available winners, and public
methods that bypass the selected kernel. Keep semantic, resource-budget, and
lowering refusals separate. An absolute-end single result does not by itself
prove linear work to find it.

Use held-out end-anchored Unicode patterns and both sides of their dispatch
thresholds. The original `\b\d{4}\b$` homogeneous miss now uses bounded
suffix rejection, so its historical input-proportional Count path is no
longer an unresolved selection defect.
Compare valid suffixes and Unicode fallbacks before generalizing that route
to other end-anchored patterns.
For P17's version patterns, assess the reference's required-inner-literal
strategy separately from an end-anchored reverse route.

The existing reverse engine accepts eager or lazy byte programs only when
`quit_non_ascii` is false, then falls back to a mirrored native program.
The reference can use Unicode-boundary DFA search conditionally and retry
when the search encounters unsupported input.
For `\b\d{4}\b$`, compare bounded Unicode-aware suffix rejection with that
conditional reverse strategy. A whole-haystack ASCII proof still scans the
input and cannot produce the reference's constant-work rejection.
Do not assume that compiling a reverse program means Count selects it.

Our nonempty DFA Count already finds only match ends.
The reference's iterator also overrides `count()` to use half-matches.
Do not add a duplicate end-only interface.
Measure whether the ordinary method reaches that existing lowering, and
whether the NFA fallback preserves useful candidate filtering.

- `perf_baselines/snapshots/initial-2026-11-26-partial/reports/expressions_dotnet_repeat_unicode_anchored_003.json` — fixed end-anchored digit counters and retained raw-profile references
- `crates/regexity_macros_impl/src/dfa/reverse.rs:6` — reverse backend starts from an exact end anchor
- `crates/regexity_macros_impl/src/backend_programs.rs:373` — reverse eager tables require `!compiled.quit_non_ascii`
- [Pinned upstream reverse-end selection:916](https://github.com/rust-lang/regex/blob/e6ad938198e68339a593f85d228f2d44cb54718f/regex-automata/src/meta/strategy.rs#L916) — chooses reverse search for an end-anchored expression when a DFA exists
- [Pinned upstream Count:2120](https://github.com/rust-lang/regex/blob/e6ad938198e68339a593f85d228f2d44cb54718f/regex-automata/src/meta/regex.rs#L2120) — iterator counts forward half-matches rather than finding every span
- `crates/regexity_macros_impl/src/emit/regex.rs` — operation portfolios and generated dispatch
- `crates/regexity_macros_impl/src/emit/plan/select.rs` — count-plan selection
- `crates/regexity_macros_impl/src/emit/plan/calibration.rs` — fitted planner coefficients

**Done when:** every held-out calibration cell selects the minimum-instruction eligible
Regexity backend or a measured dispatch over tied regime winners; no planner
choice loses to another eligible Regexity backend; every residual loss to
`regex` is automatically classified as an implementation gap; and a change
cannot improve aggregate instructions by introducing a new losing cell or
worsening the current maximum deficit.
Every inventory target must strictly beat both its saved and fresh `regex`
instruction counts without expression-specific production paths.
Keep a case open if it remains slower, ties the reference, or lacks a
comparable current measurement.
An implementation gap remains unfinished work, not a closed target.

**See also:** P17, P18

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

- `crates/regexity/src/regex_set.rs` — documents the membership-only contract
- `crates/regexity_macros_impl/src/emit/set.rs` — emits the shared set matcher and its two query paths

**Done when:** regexity can execute all three corpus multi-pattern workloads with
one combined scan, returns pattern IDs and spans matching the
`regex-automata` oracle, has targeted tests for ordering, overlaps, empty
matches, Unicode and arbitrary byte haystacks, and includes fresh Criterion and
Gungraun comparisons against `rust/regex`.

---

## Features

<a id="f1"></a>
### F1 — Expose the remaining pattern diagnostics through the reporting API

**Area:** `RegexBuilder`, `CodegenFacts` · **Priority:** Medium · **Effort:** Medium

The public reporting API already exposes strategies, operation plans, backend
decline reasons, cost equations, function counts, and code-size estimates.
Do not add a second reporting system for those facts.

The remaining gap is a caller-facing explanation of literal extraction and
build cost. `RequiredContent::Literal` reports a width, not the literal value.
Expose extracted prefix, suffix, and inner-literal values, reasons for their
absence, minimum subject length, and actual generated-source size. Keep
measured facts separate from estimated selectivity or cost judgments.

- `crates/regexity_macros_impl/src/regex_builder.rs` — `codegen_facts` and `build_reporting`
- `crates/regexity_macros_impl/src/emit/codegen_facts.rs` — existing public reporting record
- `crates/regexity_macros_impl/src/emit/plan/ir.rs` — public required-content summaries
- `crates/regexity_macros_impl/src/emit/plan/required.rs` — compiler-side literal values

**Done when:** the documented reporting API supplies those missing facts and
tests detect missing literal values, incorrect absence reasons, wrong minimum
lengths, and incorrect generated-source sizes.

---

## Documentation

<a id="d1"></a>
### D1 — Document downstream `build-override` / `opt-level = 2` profile guidance for `regexity_macros_impl`

**Area:** `crates/regexity/README.md`, `crates/regexity_macros/README.md` · **Priority:** Medium · **Effort:** Trivial

Root `Cargo.toml:119-128` sets `[profile.dev.build-override] opt-level = 2` and `[profile.release.build-override] opt-level = 2`, explicitly noting that Cargo otherwise builds proc-macro dependencies at `opt-level = 0` and makes exhausting the DFA work budget roughly twelve times slower. Cargo ignores workspace `[profile.*]` tables for downstream crates, and none of the published crate READMEs inform downstream users that adding `[profile.dev.package.regexity_macros_impl] opt-level = 2` (or `build-override`) avoids that slowdown.

- `Cargo.toml:119-128` — workspace `build-override` comment recording ~12× slower budget exhaustion at `opt-level = 0`
- `crates/regexity/README.md` — no downstream compile-time profile guidance
- `crates/regexity_macros/README.md` — no downstream compile-time profile guidance

**Done when:** `crates/regexity/README.md` (and `crates/regexity_macros/README.md` if appropriate) documents the optional `[profile.dev.package.regexity_macros_impl] opt-level = 2` / `build-override` setting and when downstream users benefit from it.

**See also:** B9

---

## Benchmarks

<a id="b1"></a>
### B1 — Attribute generator and generated-Rust compilation costs separately

**Area:** compiler measurement · **Priority:** High · **Effort:** Medium
**Evidence:** Structural · **Purpose:** Improve

The existing compiler targets measure whole-builder Callgrind instruction counts
(`Ir`). They return tokens rather than compiling the generated Rust.
Individual compiler phases and downstream Rust compilation costs remain
unattributed.

- `crates/regexity/benches/codegen.rs` — whole-builder workload
- `crates/regexity/benches/compiler_optimization.rs` — operation, batch, class, and cache workloads
- `crates/regexity/benches/batch_economics.rs` — generated consumer programs

Attribute instruction counts to parsing, reduction, intrinsic facts, class
preparation, determinization, one-pass proof, compaction, lowering, and rendering.
Attribute downstream rustc, LLVM/LTO, and linking instructions separately.
Keep inclusive and exclusive counts distinct so nested phases are not counted
twice. Do not introduce time, allocation, or memory measurements.

Use representative hard compiler cases and generated consumers with 1, 16, and
64 matchers. Preserve toolchain, build configuration, cache state, workload,
and measurement environment. Use the phase results to assess deeper tree or
artifact representations and earlier DFA refusal checks.

For shared-helper extraction, compare 1, 16, and 64 independent invocations as
well as batches. Separate generator, rustc front-end, and LLVM/LTO instruction
counts. Include both first-build and cached-library consumers so moving work
into the library does not conceal its initial compilation cost.
Check whether generic instantiation or LTO inlining recreates the removed work.

**Gate:** initially reporting-only. Whole-builder comparisons retain the 1%
instruction threshold. Introduce phase gates only after their measurement scope
is reproducible.

**Done when:** representative workloads have reproducible instruction
attribution for generator phases and downstream Rust compilation, with retained
environment metadata sufficient to assess further changes.

---

<a id="b9"></a>
### B9 — Benchmark downstream proc-macro wall time at `opt-level = 0` and real `proc_macro` bridge mode

**Area:** downstream compile-time measurement · **Priority:** Medium · **Effort:** Medium
**Evidence:** Structural · **Purpose:** Improve

`codegen.rs` and `compiler_optimization.rs` invoke `regexity_macros_impl` as a normal `--release` library using `proc-macro2`'s fallback implementation. Real downstream builds compile `regexity_macros_impl` at `opt-level = 0` (Cargo ignores workspace `[profile.*.build-override]` in `Cargo.toml:119-128`), expand through `rustc`'s `proc_macro` IPC bridge, and pay cold dependency build costs (`unicode-properties` adds optional `regex-syntax` tables). `B1` explicitly excludes wall time, leaving build-time and dependency-graph items without an end-to-end denominator for Amdahl's law.

- **Path:** `crates/regexity/benches/codegen.rs:50-75`, `crates/regexity/benches/batch_economics.rs`, `Cargo.toml:119-128`, `crates/regexity/Cargo.toml:61-65`
- **Dimension:** cold and incremental end-to-end wall-clock build time (`cargo build --timings`) split by dependency compilation, proc-macro expansion, and downstream `rustc`/LLVM codegen.
- **Input:** standalone consumer crates outside the workspace (no inherited `build-override`) with 1, 16, and 64 patterns covering typical patterns, `properties_16`, `dfa_size_decline`, `nested_groups`, `set-wide-160`, and `unicode-properties` enabled vs disabled.
- **Unblocks:** `D1`.
- **Gate:** reporting-only baseline initially (wall-clock variance is too high for a tight PR gate); enforce crate-count / dependency-tree diff checks on `Cargo.toml` changes.

**Done when:** a reproducible script captures cold and incremental downstream `cargo build --timings` results (at default `opt-level = 0` and with `opt-level = 2` override, with and without `unicode-properties`) and records a baseline sufficient to decide `D1`.

**See also:** B1, D1

---

<a id="b10"></a>
### B10 — Isolate and attribute the `codegen_facts()` overhead and recorded `email`/`deep_nest`/`folded_memo_warm` jumps

**Area:** compiler attribution and determinism verification · **Priority:** Medium · **Effort:** Small
**Evidence:** Documented (`perf_baselines/runs/arch-overhaul-full-ir-2026-12-09/reports/{codegen,compiler_optimization}.json` vs `optimized-full-ir-2026-11-29`) · **Purpose:** Improve

Two concrete anomalies in the recorded compiler baselines cannot be explained statically:
1. `codegen_facts()` costs *more* Callgrind `Ir` than full `build()` on matched triplets (`nfa_facts` 2.74M vs `nfa_build` 2.13M; `onepass_facts` 5.07M vs `onepass_build` 3.59M; `reverse_facts` 1.71M vs `reverse_build` 1.56M) even though `assemble = false` skips final token assembly.
2. Between 2026-11-29 and 2026-12-09, `email` jumped 11× (to 11.0M `Ir`), `deep_nest` jumped 4.85× (to 39.9M `Ir`), and `folded_memo_warm` jumped 3.06× (24.8M to 75.9M `Ir`).
Additionally, `crates/regexity/tests/compiler_code_size.rs:25-34` (`codegen_is_deterministic`) currently compares only `to_string().len()`, which would miss nondeterministic equal-length token changes introduced during compiler optimization.

- **Path:** `crates/regexity/benches/compiler_optimization.rs:185-187,220-232`, `crates/regexity_macros_impl/src/emit/regex/dispatch.rs:4538`, `crates/regexity/tests/compiler_code_size.rs:25-34`
- **Dimension:** inclusive and exclusive Callgrind `Ir` callgraph attribution per compiler stage, plus exact token-string determinism check.
- **Input:** matched `(build, build_reporting, codegen_facts)` triplets for NFA/onepass/reverse, plus `email`, `deep_nest`, and `folded_memo_warm`.
- **Unblocks:** verifying why facts-only queries exceed full builds.
- **Gate:** reporting-only attribution to identify root causes; once `codegen_facts()` overhead is fixed, add a baseline assertion that `*_facts` `Ir` does not exceed `*_build` `Ir`, and upgrade `codegen_is_deterministic` to assert exact string equality.

**Done when:** Callgrind callgraph attribution explains both the `*_facts > *_build` inversion and the `email`/`deep_nest`/`folded_memo_warm` jumps, and `codegen_is_deterministic` checks exact generated-token equality across `CODEGEN_CASES`.

**See also:** B1
