# Regexity Performance Report

## Code generator instruction baseline

The current compiler measurements use Callgrind instruction counts (`Ir`) only.
They do not measure elapsed time, allocations, or memory.
Callgrind counts the instructions that each benchmark executes.

The before baseline is `perf_baselines/runs/compiler-ir-before-2026-11-26`.
The final candidate is `perf_baselines/runs/compiler-ir-verified-2026-11-26`.
Their comparison passes all 68 cases at the existing 1% instruction growth limit.
Both captures use the same toolchain, build configuration, measurement environment, and benchmark inputs.

| Target | Cases | Median instruction reduction | Geometric mean reduction |
|---|---:|---:|---:|
| `codegen` | 23 | 42.36% | 36.16% |
| `compiler_optimization` | 45 | 42.95% | 40.99% |

The combined changes reduce instructions in 62 cases.
Six cases increase, with a largest increase of 0.85%.
The 16-member duplicate batch decreases by 86.05%.
The DFA size-decline case decreases by 79.55%.
The 16-repetition Unicode property case decreases by 63.09%.
These results measure the combined changes, not each change separately.
The cases are different workloads, so their sum does not represent a typical application.

The changes remove discarded token assembly and unreachable native support.
They reuse compiler facts, batch artifacts, class encodings, and ordered subsets.
They also replace repeated tree copies, range scans, and byte-alphabet hashing with bounded or borrowed operations.
The new `compiler_optimization` target includes build, reporting, facts, batch, folding, cache, and automata workloads.
Its Criterion callback rejects timing measurements.

The larger tree-arena and flat-program redesigns are not included.
Parsed roots use shared ownership, and Pike compaction constructs its output directly.
Token sharing caches decomposition and identity keys, but does not introduce a new typed artifact representation.
Facts consumers skip final rendering, but still perform shared semantic lowering.
Compatible DFA attempts reuse results, but construction does not enforce an early remaining-table budget.
One-pass previous-byte context merging was removed because it changed backend admission.
The safe closure and write-copy improvements remain.

The borrowed ASCII parser experiment reduced median instructions by only 0.026% against the optimized compiler.
That result did not justify the extra cursor dispatch and ten-file parser change.
The prototype was removed.
Parallel batch analysis was not implemented because its proposal offered elapsed-time savings, not instruction savings.
Compiler phase attribution, additional workload dimensions, and an automatic gate remain in the benchmark backlog.

The final runtime capture is `perf_baselines/runs/matcher-ir-verified-2026-11-26`.
Its `runtime-ir-comparison.json` compares 782 cases against `initial-2026-11-26-partial`, using only `Ir`.
No runtime case increases its instruction count.
All 14 backend-attribution cases remain identical.
The original benchmark files match the historical workload hash exactly.
Only the new `compiler_optimization.rs` file is excluded from that historical hash comparison.
The toolchain, build configuration, measurement environment, and features also match.
The historical capture includes another engine, so this is an explicit instruction-only comparison, not a compatible full-profile comparison.
The approved historical baseline remains unchanged.

An initial runtime check found seven small increases in libc's short `memcmp` path.
Generated matcher code remained unchanged, but the libc path depends on operand addresses.
Safe overlapping word comparisons remove that sensitivity for prefix and suffix needles up to 16 bytes.
The affected asset cases decrease from 6,134 to 5,693 instructions.
The affected vendor case decreases from 2,440 to 2,425 instructions.

Compiler tests cover 1,534 distinct all-feature cases and 969 minimal-feature unit cases.
Another 509 generated matcher cases pass.
After the runtime helper change, all 225 library tests and 29 count tests pass.
The no-std consumer check, formatting, and normal Clippy checks also pass.
Strict Clippy remains blocked by existing warnings outside the new changes.

## Matcher routing instruction results

The verified, unpromoted run is
`perf_baselines/runs/matcher-routing-ir-verified-2026-11-27`.
It retains before and after reports, raw Callgrind profiles, Cargo build
records, source hashes, operation reports, comparison tools, and test logs.
The approved partial baseline and its pointer remain unchanged.

These measurements use only Callgrind `Ir`.
All builds use `--features codegen` and `-C target-cpu=x86-64-v3`.
The comparisons require matching toolchain, host, flags, features, and Cargo
profile. They reject missing cases, extra metrics, invalid counters, and
instruction increases above 1%.
The comparison tools also test deliberate regressions and incompatible inputs.
Historical manifests prove the package and requested features.
Their resolved features and bench profile use the frozen same-package build
as a reference. No missing historical target build record is fabricated.

All 18 frozen matcher-loss cases reduce their instruction counts.
The complete matcher capture contains 46 cases, including regex references
and large ASCII and Unicode checks.
The following rows show representative Count results.

| Workload | Before Ir | After Ir |
|---|---:|---:|
| Numeric alternation, dense input | 76,226,970 | 173,407 |
| Numeric alternation, empty input | 158,728 | 33 |
| End-anchored digits, 65,536-byte miss | 720,930 | 40 |
| Error detector, 1,024-byte miss | 37,891,306 | 21,994 |
| Integer, sparse input | 4,065,811 | 4,138 |
| Semantic version, ASCII prose | 67,594,443 | 177,801 |
| Numeric version, ASCII prose | 69,471,171 | 507,485 |
| Numeric version, Unicode input | 302,909 | 260,278 |

Guarded ASCII DFA Count replaces the large native walks for eligible ordinary
numeric and version patterns. Unicode subjects retain native matching.
The error detector gets an independent bounded Count route without replacing
its primary hybrid/CPS Find and Captures fallback.
Its ASCII miss uses 21,994 instructions at 1,024 bytes and 1,396,906 at 65,536.
Instruction growth is 63.51 times for 64 times the input size.
The 65,536-byte Unicode miss uses 153,455,310 instructions, against
131,257,455 for regex.

Native matchers publish their proven minimum input length.
Extra entry guards apply to large native programs before workspace construction.
Idle native searches retain wide and non-ASCII starting-byte sets and use the
shared range scanner for larger sets.
End-anchored rejection and required-class scans use proven suffix bounds.
Unicode scans align their starting position to a character boundary.
Existing specialized Count paths remain intact.

The 68 compiler comparisons pass against the optimized generator baseline.
The largest instruction increase is 0.965%.
All 782 existing runtime comparisons have no instruction increases.
The 18 lazy-cache phase comparisons also pass.
All 974 generator unit tests and six matcher semantic tests pass.
The no-std consumer, formatting, and normal Clippy checks pass.
Clippy still reports existing warnings.

The lazy-cache adaptation experiment is rejected.
One candidate reduces cold phases by about 22.8% but increases hot-loop
instructions by 7.65%.
An outlined cache-miss variant increases the hot loop by 58.30%.
Neither meets the 1% limit. The shared lazy-DFA source remains unchanged.
Both rejected captures remain in the run's `diagnostics` directory.

These results do not establish general parity with regex.
In that capture, Count deficits include 2.72 times the reference instructions for
dense numeric alternation, 3.10 times for semantic-version prose, 8.43 times
for numeric-version prose, and 20.68 times for its Unicode input.
The integer valid-input case uses 3.37 times the reference instructions.
Find and Captures do not inherit the measured Count reductions.
The full 632-target benchmark sweep remains incomplete.

## Unicode version Count instruction results

The follow-up run is
`perf_baselines/runs/unicode-version-ir-verified-2026-11-27`.
Its before reports are the verified matcher-routing run above.
All measurements use Callgrind `Ir` with the same features and compiler flags.
The run remains unpromoted.

The numeric-version Unicode case drops from 260,278 to 1,957 instructions.
This is a 99.25% reduction, or about 133 times fewer instructions.
The regex reference remains at 12,585 instructions.
Regexity now uses 6.43 times fewer instructions on this specific Count input.
This result does not measure Find, Captures, or general Unicode matching.

The previous profile attributes 75.89% of instructions to the native byte-state
span walk. Another 7.52% executes in its buffer-zeroing routine.
Eligible non-ASCII subjects now use a character-level segmented Count path.
The emitter recognizes word-bounded class runs joined by punctuation, not a
specific pattern string.
It requires greedy repetitions, classes containing only Unicode word
characters, and distinct punctuation for the optional suffix.
It retains earlier segment endpoints when the final word boundary fails.
Other expression shapes retain their native fallback.
ASCII subjects keep the existing DFA route.

All 914 comparisons pass the 1% instruction-growth limit.
These include 46 matcher/reference cases, 68 compiler cases, 782 existing
runtime cases, and 18 lazy-cache controls.
The 782 existing runtime cases remain identical.
The largest matcher increase is 0.20% on numeric-version ASCII prose.
The largest compiler increase is 0.0791% against the previous verified run.
Both compiler targets also pass against the original optimized generator
baseline.
The largest lazy-control increase is 0.972%, below the unchanged limit.
The retained run includes raw profiles, exact source hashes, build provenance,
and comparison tools.

All 975 generator unit tests and seven matcher semantic tests pass.
The semantic tests include 2,401 short mixed-Unicode inputs compared with regex.
The no_std check, Clippy, and formatting pass.
Clippy retains existing warnings.

## Segmented version candidate Count instruction results

The numeric-version ASCII prose case drops from 508,500 to 20,702 instructions.
This is a 95.93% reduction.
The regex reference remains at 60,183 instructions.
Regexity uses 2.91 times fewer instructions on this specific Count input.
Semantic-version Count retains its existing route and counters in this run.

The previous ASCII profile puts 93.52% of instructions in the inlined matcher
body and 6.44% in `RangeScanner::find_avx2`.
The segmented Count path now searches for the required punctuation.
It confirms the preceding class run backward, then consumes the remaining
segments forward.
The existing starting-class scanner rejects subjects without a possible first
character.
The emitted module no longer contains unused ASCII Count DFA tables.

The admission rules remain structural.
They require greedy word-bounded class runs with disjoint punctuation.
The path preserves Unicode classes, optional suffixes, and earlier valid
segment endpoints.
Each backward scan stays within the class run before its punctuation candidate.
Interior punctuation proves a word boundary without another character lookup.
The operation metadata reports literal confirmation and linear work.
Find and Captures retain their existing routes.

All six added stress workloads improve against the previous implementation.
Dense matches use 36.44% fewer instructions.
Long failed digit runs use 49.63% fewer instructions.
Dense punctuation uses 6.19% fewer instructions.
Failed boundary candidates use 2.72% fewer instructions.
A long segment chain uses 28.10% fewer instructions.
Unicode prose drops from 284,502 to 20,199 instructions.
The short Unicode version case drops again, from 1,957 to 999 instructions.

The first candidate reduced prose instructions but regressed two stress cases.
Failed boundary candidates grew 19.79%, and the long chain grew 78.28%.
The retained implementation uses contiguous ASCII range checks and removes
redundant word classification.
Both stress cases now improve without a workload-specific dispatch threshold.

All 926 comparisons pass the unchanged 1% instruction-growth limit.
The 782 existing runtime controls remain identical.
The 68 compiler controls pass against both the preceding run and the original
optimized generator baseline.
The largest compiler increase against the preceding run is 0.0699%.
The largest lazy-cache control increase is 0.192%.
All 622 final emitter tests and eight matcher semantic tests pass.
The semantic tests include 32,768 short ASCII inputs for each of two matchers.
The no_std check, direct generator and consumer Clippy checks, and formatting
pass with existing warnings.

The retained evidence is
`perf_baselines/runs/ascii-version-candidates-ir-verified-2026-11-27`.
It includes expanded before controls, raw profiles, source hashes, build
provenance, and comparison tools.
The run remains unpromoted.

## Fixed-field semantic-version Count instruction results

Semantic-version ASCII prose drops from 177,801 to 20,530 instructions.
This is an 88.45% reduction.
The regex reference remains at 57,367 instructions.
Regexity uses 2.79 times fewer instructions on this specific Count input.

The previous profile puts 60.57% of instructions in the inlined matcher body
and 39.28% in `RangeScanner::find_avx2`.
The new Count path searches for required punctuation instead of every possible
starting character.
It confirms the preceding class run backward and consumes the fixed fields
forward.
The existing starting-class scanner remains as an initial rejection check.
The emitted module omits unused ASCII Count DFA tables.

The admission rules require at least two same-class fields with disjoint
punctuation.
An optional prefix must exclude every character in the first field.
Optional suffix lists use distinct markers.
Their classes exclude the field delimiter.
Each later suffix marker must also be absent from earlier suffix classes.
These rules preserve greedy suffix priority without retrying shorter fields.
Greedy and atomic class runs have the same endpoint because the following
punctuation cannot occur inside the class.

The implementation preserves Unicode digit classes and does not require word
boundaries.
Count can ignore the optional disjoint prefix because it changes no preferred
match ends.
Failed suffix repetitions leave their delimiter unconsumed.
The operation metadata reports a fixed-record Count kernel, literal
confirmation, and linear work.
Find and Captures retain their existing routes.
No public runtime API, dependency, or unsafe code is added.

All nine added stress workloads improve.
Dense matches use 36.07% fewer instructions.
A long field chain uses 48.65% fewer instructions.
Long incomplete fields use 54.04% fewer instructions.
Dense punctuation uses 5.61% fewer instructions.
Dotted suffixes use 1.65% fewer instructions.
Failed suffix separators use 1.97% fewer instructions.
Long unbroken suffixes use 23.27% fewer instructions.
Unicode matches drop from 26,125,780 to 197,665 instructions.
Unicode prose drops from 15,725,911 to 20,004 instructions.
The compact valid case drops from 2,161 to 852 instructions.

The final prose profile attributes 62.74% of instructions to the vectorized
`memchr` scan and 36.56% to the inlined matcher body.
All 944 comparisons pass the unchanged 1% instruction-growth limit.
The 782 existing runtime controls remain identical.
The 68 compiler controls pass against both the preceding run and the original
optimized generator baseline.
The largest compiler increase against the preceding run is 0.132%.
The largest lazy-cache control increase is 0.062%.
The cumulative compiler increases remain below 0.819% and 0.966%.

All 624 emitter tests and nine matcher semantic tests pass.
The semantic tests compare 117,649 short ASCII semantic-version inputs,
32,768 short inputs for a held-out colon grammar, and 16,807 Unicode inputs
with regex.
They also cover all nine stress workloads and failed optional suffixes.
The no_std check, direct generator and consumer Clippy checks, formatting,
and whitespace checks pass with existing warnings.

The retained evidence is
`perf_baselines/runs/semver-candidates-ir-verified-2026-11-27`.
It includes all 1,020 raw summaries, build provenance, 1,441 source hashes,
operation plans, semantic-test logs, and comparison tools.
The expanded before report preserves all 58 preceding counters and adds
exactly 18 matcher/reference cases.
The run remains unpromoted.

## Error-detector Count acceleration instruction results

The 65,536-byte ASCII miss drops from 1,396,906 to 45,572 instructions.
This is a 96.74% reduction.
The regex reference remains at 508,220 instructions.
Regexity uses 11.15 times fewer instructions on this specific Count input.
The 1,024-byte miss drops from 21,994 to 1,220 instructions.

The previous DFA accelerator skips one idle state.
Repeated letters instead reach a consuming state that it does not accelerate.
Count now retains the idle accelerator and adds a consuming-state accelerator.
The compiler finds that state through repeated-byte probes from every DFA start.
Each scanner skips only bytes with an unflagged self-transition.
Accepting transitions and the `C/c` exits remain visible.
The unanchored `caused by` branch can therefore match inside a letter run.
The runtime retains preferred match ends and end-of-input acceptance.

ASCII inputs above the existing 256-byte boundary use an outlined Count helper.
The short loop retains its existing walker.
The long helper removes repeated whole-input ASCII checks after the caller proves that every byte is ASCII.
Unicode Count, Find, and Captures retain their existing routes.
The 65,536-byte Unicode miss remains at 153,455,307 instructions.
This change does not strengthen the published complexity bound.
It adds one hidden generated-code runtime hook, but no public matcher method.
It adds no dependency or unsafe code.

Dense suffix matches use 68.20% fewer instructions.
Long suffix near-misses use 96.07% fewer instructions.
Mixed letters use 54.47% fewer instructions.
Punctuation followed by a match uses 10.30% fewer instructions.
A letter prefix followed by punctuation and a match uses 16.61% fewer instructions.
These controls make sure that consuming-state acceleration does not replace idle-state acceleration.

The first single-state prototype fails the unchanged 1% limit.
It increases short misses by 4.60%, valid inputs by 2.09%, and dense suffix matches by 2.14%.
The paired implementation limits its largest matcher increase to 0.566%.
A first paired compiler capture also fails on `requirements_8`, with a 1.045% increase.
The selector now counts shared byte classes through membership masks instead of scanning every byte for every state.
Its state ranking, exit bytes, high-byte handling, and tie rules remain unchanged.

All 968 final comparisons pass the unchanged 1% instruction-growth limit.
All 782 existing runtime controls remain identical.
Both compiler targets also pass against the original optimized generator baseline.
Their largest cumulative increases remain below 0.732% and 0.966%.
All 627 emitter tests, 11 core and lazy-DFA tests, and ten matcher semantic tests pass.
The semantic tests include 32,768 short ASCII inputs and Unicode folding controls.
The no_std, direct generator Clippy, consumer Clippy, formatting, and whitespace checks pass with existing warnings.

The retained evidence is
`perf_baselines/runs/error-miss-ir-verified-2026-11-27`.
The directory date records the task start.
Its verification record includes the completion timestamp.
All 1,068 report counters match their raw instruction summaries.
All raw output files contain only `Ir`.
The run includes 1,442 source hashes, build provenance, profiles, rejected comparisons, and comparison tools.
The expanded before report preserves all 76 preceding counters and adds exactly 24 matcher/reference cases.
The run remains unpromoted.

## Integer Count instruction results

Valid integer input drops from 22,823 to 2,224 instructions, a 90.26% reduction.
The regex reference uses 6,779 instructions.
Regexity uses 3.05 times fewer instructions on this input.
Dense input drops from 2,928,797 to 202,128 instructions, a 93.10% reduction.
Its reference uses 616,318 instructions.

The 65,536-byte binary, decimal, and hexadecimal runs use 35,303, 35,313, and 35,315 instructions respectively.
Their previous counts range from 19.79 million to 24.97 million instructions.
Each reduction exceeds 99.82%.
Malformed radix prefixes, overlapping alternatives, and Unicode separators also use fewer instructions than their references.
The near miss still uses 31,213 instructions against 27,472.
Sparse input still uses 4,022 against 3,705.
These remaining losses are 1.14 and 1.09 times the reference, not evidence of general dominance.

The compiler recognizes ordered ASCII prefixes followed by terminal greedy or atomic class runs.
It preserves radix priority and decimal fallback.
It removes the optional head from Count only when that head cannot match any branch's first byte.
This changes match starts but preserves preferred ends and nonoverlapping counts.
The semantic tests also exercise an unrelated prefix-and-run expression.
Unicode classes and nonterminal atomic choices remain outside this kernel.

The start scanner retains distinct branch-start classes rather than merging their ranges.
For integers, these are the literal zero and the decimal digit range.
Their union is unchanged, but the existing scanner selects its nibble classifier.
Run scanners search precomputed exit classes, including every high byte, through ordinary `find` calls.
The first complement-scanning candidate increases existing error controls and almost doubles some integer misses.
An exit-only candidate restores those error controls but retains the slower merged-range start scan.
Shared single-range runtime prototypes improve integer misses but fail existing version and alternation controls through changed inlining.
The accepted implementation changes only generated Count code.
The shared scanner exactly matches the preceding verified source.
No dependency, public API, or unsafe code is added.

All 988 final comparisons pass the unchanged 1% instruction-growth limit.
The largest matcher increase is 0.141%, on the signs-only integer input.
All 782 existing runtime controls remain identical.
Both cumulative compiler gates pass against the original optimized generator baseline.
Their largest increases remain below 0.735% and 0.966%.
All 630 emitter tests, 16 scanner tests, and 11 matcher semantic tests pass.
The no_std, generator Clippy, consumer Clippy, formatting, and whitespace checks pass with existing warnings.

The retained evidence is `perf_baselines/runs/integer-count-ir-verified-2026-11-28`.
Its expanded before report preserves all 100 preceding counters and adds exactly 20 matcher/reference cases.
All 1,108 report counters match their raw instruction summaries.
All 1,108 raw output files contain only `Ir`.
The run includes 1,443 source hashes, build provenance, profiles, rejected comparisons, and comparison tools.
The run remains unpromoted.

## Dense numeric alternation Count instruction results

Dense numeric alternation drops from 173,407 to 6,410 instructions, a 96.30% reduction.
The regex reference uses 63,804 instructions.
Regexity uses 9.95 times fewer instructions on this input.
The 65,536-byte digit and date-prefix runs drop from 1,386,591 to 45,834 instructions.
The long escaped component drops from 173,618 to 6,538.
The long dash branches drop from 174,226 to 7,660.

This expression uses the native matcher's ASCII Count table, not the separate bounded-DFA Count lowering.
Its original accelerator skips idle input but does not skip the consuming digit loop.
The compiler now follows repeated byte classes to a fixed state and detects cycles without a guessed repeat limit.
It combines byte-class weights before this analysis.
Accepting transitions remain exits.
The emitted scanners still check their first eight bytes directly.

The long helper preserves both idle and consuming acceleration.
It requires more than 256 bytes and a sixteen-byte leading run from the consuming class.
Dense short bounded matches retain the original walker.
The actual expression still requires a literal backslash before its dotted components.
Its Unicode Count fallback and all other public operations remain unchanged.
No shared runtime code, dependency, public API, or unsafe code changes.

All 1,008 final comparisons pass the unchanged 1% instruction-growth limit.
All 782 existing runtime controls remain identical.
The largest matcher increase is 0.091%.
The largest lazy-cache increase is 0.107%.
Both cumulative compiler gates pass, with maxima below 0.733% and 0.966%.
All 633 emitter tests with `unicode-properties` and all 12 matcher semantic tests pass.
The no_std, both Clippy scopes, formatting, and whitespace checks pass with existing warnings.

The retained evidence is `perf_baselines/runs/alternation-dense-ir-verified-2026-11-28`.
Its expanded before report preserves all 120 preceding counters and adds 20 matcher/reference cases.
All 1,148 report counters match their raw instruction summaries.
All 1,148 raw outputs contain only `Ir`, and all 1,443 source hashes match.
The run remains unpromoted.
Unicode alternation still uses 24,667,998 instructions on the long digit miss against 4,350,449 for the reference.
These results describe sampled Count workloads, not general regex dominance.

## Numeric-version failed-boundary Count instruction results

Failed numeric-version boundaries drop from 82,931 to 52,035 instructions, a 37.26% reduction.
The regex reference remains at 28,702 instructions.
The remaining deficit is 1.81 times the reference.

The segmented Count path now uses an outlined ASCII helper for early failed left boundaries on inputs above 256 bytes.
It tests the early candidate before scanning the whole input for ASCII.
After a rejected boundary, it caches the next delimiter when the intervening class run proves a valid start.
The scalar Unicode path remains unchanged.
A rejected helper that scanned every long input for ASCII increased cheap misses by up to 19.60%.
Its evidence remains with the retained run.

All 1,008 comparisons pass the unchanged 1% instruction-growth limit.
All 782 runtime controls remain identical.
The largest matcher increase is 0.401%, and the largest lazy-cache increase is 0.236%.
Both cumulative compiler gates pass, with maxima below 0.805% and 0.966%.
All 633 emitter tests and 12 matcher semantic tests pass.
The no_std, both Clippy scopes, formatting, and whitespace checks pass with existing warnings.

The unpromoted evidence is `perf_baselines/runs/version-boundaries-ir-verified-2026-11-28`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,443 source hashes match.
These results measure sampled Count workloads, not Find or Captures.

## Unicode error-detector Count instruction results

The 65,536-byte Unicode miss drops from 153,455,307 to 200,060 instructions, a 99.87% reduction.
The Unicode near miss drops from 19,245,772 to 19,428 instructions, a 99.90% reduction.
Unicode prose drops from 7,649,828 to 237,823 instructions, a 96.89% reduction.
Their regex references remain at 131,257,455, 16,418,641, and 5,865,985 instructions.
These inputs now use about 656, 845, and 24.67 times fewer instructions than regex.
Folded Unicode input uses 359,697 instructions, and the Unicode hit uses 19,412.

Eligible long Count inputs now map Unicode characters to equivalent ASCII characters before the accelerated DFA walk.
Each replacement preserves every consuming character test, Unicode word membership, carriage returns, and the configured line terminator.
The compiler collects these tests from the expression rather than recognizing a specific pattern string.
The helper validates UTF-8, copies ASCII runs, and decodes only non-ASCII characters.
If no equivalent character exists, Count retains its original fallback.
The mapping preserves character order and match counts, not original byte offsets.
Find and Captures never use it.
ASCII inputs and inputs of at most 256 bytes retain their existing routes.
Unsupported assertions, byte mode, and other dialects do not use the mapping.

The shared change resolves the three Unicode cases without separate implementations.
All 1,008 final comparisons pass the unchanged 1% instruction-growth limit.
All 782 runtime controls remain identical.
The largest matcher increase is 0.246%, and the largest lazy-cache increase is 0.136%.
Both cumulative compiler gates pass, with maxima below 0.721% and 0.966%.
All 636 emitter tests and 12 matcher semantic tests pass.
Semantic tests include 2,401 long mixed-Unicode inputs, folding, boundaries, anchors, and a held-out error expression.
The no_std, both Clippy scopes, formatting, and whitespace checks pass with existing warnings.

The evidence is `perf_baselines/runs/error-unicode-ir-verified-2026-11-28`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,444 source hashes match.
The run remains unpromoted, and no commit was created.
Find/Captures restart behavior and Unicode numeric alternation remain outside these results.

## Unicode numeric alternation Count instruction results

The long Unicode digit miss drops from 24,667,998 to 339,048 instructions, a 98.63% reduction.
The mixed Unicode workload drops from 22,312,804 to 285,573 instructions, a 98.72% reduction.
Their regex references remain at 4,350,449 and 19,222,118 instructions.
These inputs use about 12.83 and 67.31 times fewer instructions than regex.

The native matcher's independent ASCII Count route now uses the same exact Unicode mapping as bounded DFA Count.
It preserves literal date prefixes, escaped components, Unicode digit classes, word boundaries, and preferred match ends.
Long mapped inputs use the existing accelerated helper.
ASCII inputs retain their preceding dispatch, and unsupported characters retain their original fallback.
Find and Captures remain unchanged.

All 1,008 comparisons and both cumulative compiler gates pass.
All 782 runtime controls remain identical.
The largest matcher increase is 0.785%, and the largest lazy-cache increase is 0.077%.
The cumulative compiler maxima remain below 0.802% and 0.966%.
All 636 emitter tests and 12 matcher semantic tests pass.
The semantic checks include 2,401 long mixed inputs and held-out boundary alternatives.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.

The unpromoted evidence is `perf_baselines/runs/unicode-alternation-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,444 source hashes match.

## Numeric alternation short-run Count instruction results

Failed ASCII boundaries drop from 139,486 to 88,689 instructions, a 36.42% reduction.
The ordinary-dot workload drops from 93,516 to 54,902 instructions, a 41.29% reduction.
The regex references remain at 76,249 and 54,755 instructions.
The remaining deficits are 1.16 times and 1.003 times the reference.
The ordinary-dot fixture still includes literal backslash-dot components.

Long inputs with short mixed runs now use a private DFA Count walker with precomputed row offsets.
It removes per-byte row multiplication and scanner setup for short idle runs.
The walker preserves accepting transitions, preferred ends, restart context, and end-of-input acceptance.
Existing consuming-run acceleration and short-input routes remain unchanged.
The compiler rejects row encodings that exceed the accepting-bit representation.
The helper adds a private static transition table, not a public API or runtime dependency.

All 1,008 comparisons and both cumulative compiler gates pass.
All 782 runtime controls remain identical.
The largest matcher increase is 0.136%, and the largest lazy-cache increase is 0.253%.
The cumulative compiler maxima remain below 0.730% and 0.966%.
All 636 emitter tests and 12 matcher semantic tests pass.
The no_std, formatting, and whitespace checks pass.
Clippy completes with warnings, including an intermediate encoding-precedence warning.
The final dense-suffix follow-up fixes that warning.

The evidence is `perf_baselines/runs/alternation-short-runs-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The run remains unpromoted.

## Dense error-suffix Count instruction results

Dense error suffixes drop from 220,737 to 107,561 instructions, a 51.27% reduction.
The regex reference remains at 193,635 instructions.
Regexity uses about 1.80 times fewer instructions on this specific Count input.
Find and Captures retain their preceding routes.

Bounded DFA Count now shares the private row-offset walker.
Small tables retain 16-bit offsets, while larger tables use 32-bit offsets with a separate accepting flag.
The error detector has 93,141 transitions, which exceed the earlier 16-bit row-offset limit.
Its new static transition payload occupies 372,564 bytes.
This is an encoded table size, not a memory measurement.
The helper adds no runtime allocation or public API.

The first wide-table candidate reduces dense-suffix instructions by 51.32%, but increases mixed-letter instructions by 35.76%.
That candidate fails the unchanged 1% limit.
The retained dispatch rejects all-word prefixes and inputs that pass either existing run probe.
Those inputs retain their accelerated route.
Mixed letters now use 74,770 instructions against 74,608 before, a 0.217% increase.
Short inputs also retain their preceding route.

All 1,008 final comparisons and both cumulative compiler gates pass.
All 782 runtime controls remain identical.
The largest matcher increase against the preceding run is 0.327%.
All 636 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The intermediate encoding-precedence warning is fixed.

The unpromoted evidence is `perf_baselines/runs/error-dense-suffix-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The rejected candidate also retains 140 independently checked raw counters and instruction-only outputs.

The complete five-case comparison starts from `error-unicode-ir-verified-2026-11-28`.
Its exact counters differ slightly from the intermediate comparisons above.
All 1,008 cumulative cases pass the same 1% limit.
The largest cumulative matcher increase is 0.497%.

| Count workload | Before Ir | Final Ir | Reduction |
|---|---:|---:|---:|
| Long Unicode alternation | 24,667,998 | 339,047 | 98.63% |
| Mixed Unicode alternation | 22,312,804 | 285,572 | 98.72% |
| ASCII alternation boundaries | 139,103 | 88,689 | 36.24% |
| Ordinary-dot alternation | 93,135 | 54,902 | 41.05% |
| Dense error suffixes | 220,737 | 107,561 | 51.27% |

The two ASCII alternation cases still use about 1.16 and 1.003 times the reference instructions.
These results do not establish general matcher parity or complete the 632-target sweep.
The approved baseline and its pointer remain unchanged.

## Numeric-version boundary word-scan instruction results

Failed numeric-version boundaries drop from 52,035 to 50,797 instructions, a 2.38% reduction.
The regex reference remains at 28,702 instructions.
The remaining deficit is 1.77 times the reference, so this is a modest improvement rather than parity.

The narrowly admitted ASCII helper skips impossible starts inside word runs with the existing SIMD word scanner.
It confirms subsequent class runs forward and preserves greedy segment endpoints and optional suffixes.
The Unicode fallback and other input regimes retain their preceding paths.
The helper adds no public API or transition table.

Two scalar alternatives fail the unchanged 1% instruction limit.
Forward word scanning increases instructions to 57,372, or 10.26%.
Single-pass failed-prefix chains increase instructions to 55,876, or 7.38%.
Both rejected captures retain their build records, raw outputs, source hashes, and exact changed sources.

All 1,008 final comparisons and both cumulative compiler gates pass.
All 636 emitter tests and 12 matcher semantic tests pass.
The semantic tests include 512 long generated segment inputs and held-out suffix and boundary failures.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.

The evidence is `perf_baselines/runs/version-boundary-word-scan-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
Another 280 rejected report counters match their retained outputs, and four changed source files match their rejection hashes.
The run remains unpromoted.

## Mixed-letter error Count instruction results

Mixed-letter error misses drop from 74,770 to 6,085 instructions, a 91.86% reduction.
The regex reference remains at 59,836 instructions.
Regexity uses about 9.83 times fewer instructions on this specific Count input.

The compiler finds a closed set of states whose ASCII-letter transitions never accept a match.
It then proves that a bounded final window produces the same state from every state in that set.
The private Count walker scans the letter run, replays that window, and resumes with the exact state.
The proof refuses accepting transitions, dead transitions, large state sets, and persistent cycles.
The route adds no transition table or public API.
Unicode inputs and other admitted regimes retain their preceding helpers.

The first candidate uses 5,873 instructions on mixed letters but regresses several controls.
Its complement scanner adds work to the shared vector scanner, while its admission check increases cheap-miss costs.
That candidate fails the unchanged 1% limit.
The retained route uses positive exit ranges and checks the first and ninth bytes before the longer probes.
The retained error miss at 256 bytes and integer near miss remain at 5,628 and 31,213 instructions.

All 1,008 final comparisons and both cumulative compiler gates pass.
All 638 emitter tests and 12 matcher semantic tests pass.
Tests cover synchronization refusal, restored states, long mixed prefixes, suffix priority, anchors, and Unicode fallbacks.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.

The evidence is `perf_baselines/runs/error-mixed-synchronized-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The rejected candidate retains 140 independently checked raw counters and three changed source files.
The run remains unpromoted.

## Numeric alternation initial word-skip instruction results

Failed ASCII alternation boundaries drop from 88,689 to 79,488 instructions, a 10.37% reduction.
The regex reference remains at 76,249 instructions.
The remaining deficit is 1.04 times the reference.

The compiler proves that every ASCII word byte takes an unflagged self-transition from the preceding-word start state.
Eligible searches can then skip the impossible initial word interior with the existing word scanner.
Other transitions, preferred ends, restart context, and end-of-input acceptance retain their preceding behavior.
The skip applies only at the start of each search attempt.
Inputs without an initial letter or underscore retain the original byte loop through a separate constant specialization.
Both specializations share the static row table.

A per-byte word-state check increases the boundary case to 89,612 instructions, or 1.04%.
That candidate fails the unchanged 1% limit.
Its raw capture and exact changed sources remain retained.

All 1,008 final comparisons and both cumulative compiler gates pass.
All 639 emitter tests and 12 matcher semantic tests pass.
Tests cover refusing changed or accepting word transitions, failed word boundaries, embedded NUL, and end-of-input.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.

The evidence is `perf_baselines/runs/alternation-word-idle-ir-verified-2026-11-28`.
All 1,008 report counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The rejected candidate retains 140 independently checked raw counters and two changed source files.
The run remains unpromoted.

## Integer noncandidate-prefix Count instruction results

Integer near misses drop from 31,213 to 9,648 instructions, a 69.09% reduction.
The regex reference remains at 27,472 instructions.
Regexity uses 2.85 times fewer instructions on this specific Count input.
Sparse integers drop from 4,022 to 2,754 instructions, a 31.53% reduction.
Their reference remains at 3,705 instructions.

The prefix-run Count kernel checks the union of all possible starting-byte classes.
For long inputs, it can skip complete 512-byte blocks of one noncandidate byte.
The existing byte counter proves that every byte in each skipped block is equal.
Cheap initial byte comparisons reject mixed prefixes before the block count.
The original range scanner handles the remainder and all later searches.
The disjoint optional head changes match starts but cannot change Count ends.
Find, Captures, and shared scanner code remain unchanged.

Two scanner experiments fail the unchanged 1% regression limit.
Coalescing the starting ranges selects a slower shared scan and raises near misses to 59,948 instructions.
A shared single-range vector specialization lowers near misses to 22,996 but regresses other matcher families.
Both rejected captures and their exact changed sources remain retained.
The accepted route restores the shared scanner to its preceding source hash.

All 1,008 comparisons and both cumulative compiler gates pass.
The largest matcher increase is two instructions on the minimal integer case, from 209 to 211, or 0.957%.
All 639 emitter tests, 12 matcher semantic tests, and the range-scanner tests pass.
Semantic controls put candidates before, inside, and after skipped blocks, including NUL prefixes and invalid radix suffixes.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.

The evidence is `perf_baselines/runs/integer-near-ir-verified-2026-11-28`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The rejected experiments retain 280 independently checked raw counters and three changed source snapshots.
The run remains unpromoted.

## Exact-256-byte error Count instruction results

The 256-byte error miss drops from 5,628 to 699 instructions, an 87.58% reduction.
The regex reference remains at 2,300 instructions.
Regexity uses 3.29 times fewer instructions on this specific Count input.

The bounded ASCII Count dispatch now includes the exact 256-byte boundary in its accelerated band.
Previously, only inputs longer than 256 bytes used that band.
Shorter inputs retain the scalar route.
Unicode projection thresholds, Find, and Captures remain unchanged.
Existing semantic tests cover lengths 255, 256, and 257, successful suffixes, failed suffixes, anchors, and end-of-input.

All 1,008 final comparisons and both cumulative compiler gates pass.
All 639 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/error-short-band-ir-verified-2026-11-28`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The run remains unpromoted.

## November 28 five-case cumulative instruction results

The following results compare the final run with `perf_baselines/runs/error-dense-suffix-ir-verified-2026-11-28`.
Each row measures the Count operation on one frozen input.
These reductions do not establish application-wide savings or faster elapsed time.

| Workload | Before Ir | Final Ir | Reduction | Regex Ir |
|---|---:|---:|---:|---:|
| Numeric-version failed boundaries | 52,035 | 50,797 | 2.38% | 28,702 |
| Mixed-letter error misses | 74,770 | 6,085 | 91.86% | 59,836 |
| ASCII numeric-alternation boundaries | 88,689 | 79,488 | 10.37% | 76,249 |
| Integer near misses | 31,213 | 9,648 | 69.09% | 27,472 |
| Error miss at 256 bytes | 5,628 | 699 | 87.58% | 2,300 |

All 1,008 cumulative comparisons pass the unchanged 1% instruction-growth limit.
The 782 existing runtime controls remain identical.
The largest matcher increase is 0.957%, or two instructions on the minimal integer case.
The largest compiler increase is 0.192%.
The largest lazy-cache increase is 0.744%.
Both compiler targets also pass against the original optimized generator baseline.
The final run retains the six cumulative comparison reports and their baseline provenance.

Version boundaries still use 1.77 times the reference instructions.
ASCII alternation boundaries still use 1.04 times the reference.
These remaining losses stay in P17.
Find and Captures do not inherit these Count gains.
The full 632-target sweep remains incomplete.
No run is promoted, and the approved partial-baseline pointer remains unchanged.

## Single-byte failed version-tail instruction results

Failed numeric-version boundaries drop from 50,797 to 47,448 instructions, a 6.59% reduction.
The regex reference remains at 28,702 instructions.
The remaining deficit is 1.65 times the reference.

The ASCII segmented counter can advance over a failed tail byte when the following byte is not a word character.
A class scan proves that the failed byte cannot start another admitted class run.
The following-byte check prevents a restart inside a longer word.
Longer word tails retain the existing word scanner.
Unicode subjects retain their preceding scalar path.
Tests cover adjacent digits, underscores, punctuation, NUL, and end-of-input after failed tails.

All 1,008 comparisons and both cumulative compiler gates pass.
All 639 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/version-single-tail-ir-verified-2026-11-29`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The run remains unpromoted.

## Rejected alternation-boundary experiments

Three experiments do not justify replacing the preceding row walker.
A nonword guard raises the boundary case from 79,488 to 80,769 instructions, a 1.61% increase.
A fused idle/dead-row check raises it to 84,488, a 6.29% increase.
Both fail the unchanged 1% regression limit.

Masked indexes and bounded zero padding pass all 1,008 comparisons but use 79,489 instructions on the target.
The extra static table storage provides no measured instruction saving.
That candidate is also rejected, and its padding is removed.
Its passing comparisons do not mark it as an accepted optimization.

The evidence is `perf_baselines/runs/alternation-bounded-indexes-rejected-2026-11-29`.
The run explicitly records `acceptance_status: rejected-no-worthwhile-gain`.
Its 1,008 full-capture counters and 420 diagnostic counters match retained raw outputs.
All 1,445 source hashes and three changed-source snapshots are independently checked.
The accepted baseline for the next experiment remains `version-single-tail-ir-verified-2026-11-29`.

## Proven alternation word-start filter instruction results

ASCII alternation boundaries drop from 79,488 to 75,773 instructions, a 4.67% reduction.
The regex reference remains at 76,249 instructions.
Regexity now uses 0.62% fewer instructions on this specific Count input.

The compiler proves exact search-state resets on nonword bytes.
It also proves that noncandidate word bytes enter a nonaccepting word self-loop.
A single contiguous first-byte class gives a cheap candidate test.
The private filter can then skip words that cannot start any alternative.
It restores the original previous-byte context before the unchanged row walk.
The proof refuses nullable starts, accepting idle transitions, changed reset states, and word-valued line terminators.
The helper remains separate from the table walker so its scans do not enlarge the hot loop.
Inputs without an initial letter or underscore retain the original constant specialization.
No transition table, public API, or unsafe code is added.

The inline form passes the regression gates but uses 79,870 instructions on the target.
That form is rejected.
The accepted helper uses the same proof and keeps the filter in a separate function.

All 1,008 comparisons and both cumulative compiler gates pass.
All 641 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/alternation-word-start-ir-verified-2026-11-29`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The run also retains 560 independently checked diagnostic counters and four changed-source snapshots.
The run remains unpromoted.

## Short ASCII Count dispatch instruction results

The mixed-width numeric-alternation case drops from 4,319 to 2,764 instructions, a 36.00% reduction.
The regex reference uses 2,340 instructions.
The remaining deficit is 1.18 times the reference.

The NFA emitter owns this pattern's ASCII Count implementation.
Its existing row-offset walker now handles ASCII inputs of at least 128 bytes.
The longer-input acceleration and Unicode fallback retain their preceding thresholds.
The preceding per-match DFA loop still handles smaller ASCII inputs.
Semantic tests cover widths 127, 128, and 129.

A 128-byte change in the separate bounded-DFA emitter leaves the widths case at 4,319 instructions.
That experiment passes the regression gate but fails the target-improvement requirement.
The change is removed.
Its 140 raw counters, source hashes, and changed-source snapshots remain in the accepted widths run.

All 1,008 comparisons and both cumulative compiler gates pass.
All 641 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/alternation-widths-ir-verified-2026-11-29`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match at acceptance.
The run remains unpromoted.

## Valid-error short Count instruction results

The valid-error case drops from 3,368 to 1,564 instructions, a 53.56% reduction.
The regex reference remains at 2,143 instructions.
Regexity uses 27.02% fewer instructions on this input.

The bounded-DFA emitter now uses its existing ASCII row walker for lengths 64 through 255.
This dispatch requires the compiler to admit and emit that walker.
Smaller inputs retain their preceding DFA loop.
Inputs of at least 256 bytes retain the preceding long-input selection.
Unicode fallback and projection thresholds stay unchanged.
Semantic tests cover widths 63, 64, and 65.

All 1,008 comparisons and both cumulative compiler gates pass.
All 641 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/error-valid-rows-ir-verified-2026-11-29`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match at acceptance.
The run remains unpromoted.

## Valid-alternation short Count instruction results

The valid-alternation case drops from 2,216 to 1,556 instructions, a 29.78% reduction against the preceding accepted run.
The reduction against this five-case batch's starting value of 2,225 is 30.07%.
The regex reference uses 1,557 instructions, so this input is now effectively at parity.

The NFA emitter's ASCII row-walker floor drops from 128 to 64 bytes.
This change reaches the shared 81-byte valid-input fixture.
Smaller inputs retain their preceding DFA loop.
Long-input acceleration and Unicode fallback stay unchanged.
The existing width tests cover both sides of the new floor.
The mixed-width case also drops from 2,764 to 2,762 instructions.

All 1,008 comparisons and both cumulative compiler gates pass.
All 641 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The evidence is `perf_baselines/runs/alternation-valid-rows-ir-verified-2026-11-29`.
All 1,008 counters match their retained raw instruction summaries and outputs.
All 1,445 source hashes match.
The run remains unpromoted.

## November 29 five-case cumulative instruction results

All numbers below are Callgrind instruction counts, not timings.
The starting run is `error-short-band-ir-verified-2026-11-28`.
The final run is `alternation-valid-rows-ir-verified-2026-11-29`.

| Count input | Before | After | Reduction | regex |
|---|---:|---:|---:|---:|
| `version_boundary_near` | 50,797 | 47,448 | 6.59% | 28,702 |
| `alternation_boundary` | 79,488 | 75,774 | 4.67% | 76,249 |
| `alternation_widths` | 4,319 | 2,762 | 36.05% | 2,340 |
| `error_valid` | 3,368 | 1,564 | 53.56% | 2,143 |
| `alternation_valid` | 2,225 | 1,556 | 30.07% | 1,557 |

All 1,008 cumulative comparisons pass the unchanged 1% regression gate.
They cover matcher, compiler, runtime, and lazy-cache controls.
Both compiler targets also pass against the original optimized compiler baseline.
The final verification record names the cumulative baseline and retains each comparison.
The full benchmark sweep remains incomplete, and the approved partial-baseline pointer stays unchanged.

The sampled numeric-version boundary and mixed-width alternation deficits remain at 1.65 and 1.18 times regex.
The ordinary-dot alternation input retains a smaller deficit of 54,914 against 54,755 instructions.
The short end-anchored Unicode input remains at 759 against 363.
These remaining cases do not establish application-wide cost or full-corpus dominance.

## Residual five-case Count instruction results

All five selected cases reduce their Callgrind instruction counts.
The starting run is `alternation-valid-rows-ir-verified-2026-11-29`.
The final run is `valid-alternation-restarts-ir-verified-2026-11-29`.
These are cumulative results, not timings.

| Count input | Before | After | Reduction | regex |
|---|---:|---:|---:|---:|
| `version_boundary_near` | 47,448 | 47,192 | 0.54% | 28,702 |
| `alternation_widths` | 2,762 | 2,751 | 0.40% | 2,340 |
| `end_unicode` | 759 | 91 | 88.01% | 363 |
| `alternation_ordinary_dots` | 54,914 | 50,384 | 8.25% | 54,755 |
| `alternation_valid` | 1,556 | 1,337 | 14.07% | 1,557 |

Numeric-version Count checks a three-byte ASCII class prefix before its existing run scan.
The accepted stage reduces the boundary case to 47,192 instructions.
A delimiter-first candidate search increases it to 72,023 and is rejected.
Its 140 raw counters and exact source remain in `version-short-field-ir-verified-2026-11-29`.

Numeric alternation gets a compiler-proven filter for impossible short words.
The proof stops before preferred matches or accepting end states.
Its punctuation mask excludes required continuations, including the actual escaped separator.
The accepted width stage reduces 2,762 to 2,753 instructions.
Short accelerated-pair routing uses 4,961, and a per-transition digit check uses 3,177.
Both are rejected.
Their 280 raw counters remain in `widths-short-word-ir-verified-2026-11-29`.

The fixed-digit hard-end Count shortcut tests only the trailing ASCII window.
It checks the actual Unicode boundary before that window.
Non-ASCII digit suffixes retain the preceding CPS path.
Admission requires a fixed nonzero width of at most 16 and an exact structural shape.
Byte mode, reverse matching, other anchors, and unsupported assertions retain their old routes.
The existing terminal rejection runs first, and the boundary check uses a separate function.
These choices avoid regressions on the tiny miss controls.
The evidence is `end-ascii-tail-ir-verified-2026-11-29`.
It retains two rejected matcher captures with 280 counters.

One lazy control capture also exceeds the gate because its allocator path changes.
The inlined matcher body remains at 64,077 instructions in both profiles.
The failed capture uses 65,067 total instructions against 64,418.
The run retains all 18 failed control profiles.
A fresh capture of the unchanged binary passes the original gate.
No runtime source or threshold changes.

Long alternation inputs use the short-word filter only after a proven rejecting initial prefix.
This reduces ordinary-dot Count from 54,922 to 50,384 against the preceding stage.
The evidence is `ordinary-dots-short-words-ir-verified-2026-11-29`.
Dense and long-digit routes retain their preceding dispatch.

Small word-starting inputs retain their first entry scan but omit redundant scans after matches.
A private constant specialization keeps the length decision outside the long-input loop.
This reduces valid alternation from 1,561 to 1,337 against the preceding stage.
A dynamic length check increases the long boundary control by 1.012% and is rejected.
Its 140 raw counters and exact source remain in the final run.

All 1,008 cumulative comparisons pass the unchanged 1% gate.
Both compiler targets also pass against the original optimized compiler baseline.
All 643 emitter tests and 12 matcher semantic tests pass.
The no_std, Clippy, formatting, and whitespace checks pass with existing warnings.
The final run retains 1,008 raw counters and 1,445 exact source hashes.
Its verification record requires strict improvement for every selected case.
Version boundaries and mixed widths still trail regex by 1.64 and 1.18 times.
The approved partial baseline stays unchanged.
The current full inventory contains 635 workload targets, and its complete capture remains outstanding.

## Historical runtime measurements

The sections below retain earlier Criterion measurements.
They are not measurements from the current instruction-only baseline work.

Generated by `scripts/perf_report.rs` from the unified metabench target (`benches/performance.rs`) using `--criterion`. Every scenario is measured by the same process and estimator, with both engines compiled once outside the timing loop and verified to agree before timing.

Each scenario is a whole job a caller would actually ask for. `regexity` compiles its matcher at build time, with no runtime engine; the [`regex`](https://docs.rs/regex) crate arm does the *identical* work on the *identical* input, with its own compilation done once, outside the timing loop.

Haystack sizes span per-call-overhead validators a few bytes long up to complete multi-megabyte source corpora; a number taken over one size cannot stand in for the rest.

- **Metric:** median wall-clock time (Criterion). **Speedup:** regex ÷ regexity (>1 ⇒ regexity faster).
- **Environment:** AMD EPYC 7763 64-Core Processor · rustc 1.95.0 (59807616e 2026-04-14) · linux (x86_64).
- **Compiler flags:** `-C target-cpu=native`.
- **Sampling:** 50 Criterion samples, 2s measurement, 1s warm-up.

## Streaming redaction

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| io::replace_all over 100 log lines | 100 lines | 2.65 µs | 11.47 µs | **4.34×** |
| io::replace_all over 10,000 log lines | 10k lines | 231.63 µs | 1.18 ms | **5.11×** |
| io::replace_all over 400,000 log lines | 400k lines | 11.52 ms | 80.93 ms | **7.03×** |

## Log-line field extraction

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| captures over one access-log line | short | 684 ns | 1.11 µs | **1.63×** |
| captures over 4000 access-log lines | long | 2.62 ms | 4.32 ms | **1.65×** |

## Input validation

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| is_match on a valid address | short | 46 ns | 89 ns | **1.93×** |
| is_match rejecting a 400-byte address whose domain has no dot | long | 26 ns | 855 ns | **33.47×** |
| is_match on a well-formed UUID | short | 36 ns | 96 ns | **2.70×** |
| is_match on a UUID one character short | short | <10 ns | 14 ns | — † |
| is_match on an absolute URL with port and path | short | 37 ns | 91 ns | **2.49×** |

## Tokenising

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| find_iter over one line of source | short | 89 ns | 164 ns | **1.84×** |
| find_iter over 8000 lines of source | long | 664.13 µs | 2.16 ms | **3.26×** |

## Search-and-replace templating

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| replace_all over one sentence | short | 321 ns | 733 ns | **2.28×** |
| replace_all over 4000 lines | long | 1.16 ms | 3.61 ms | **3.10×** |

## Field splitting

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| split one comma-separated record | short | 47 ns | 215 ns | **4.60×** |
| split 6000 comma-separated fields | long | 56.16 µs | 352.77 µs | **6.28×** |

## Request routing

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| RegexSet of 8 rules against a matching path | short | 28 ns | 109 ns | **3.83×** |
| RegexSet of 8 rules against a path matching none of them | short | 15 ns | 46 ns | **3.12×** |

## Literal search

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count a literal in English subtitles | 878.2 KB | 26.39 µs | 31.19 µs | **1.18×** |
| count a case-insensitive literal in English subtitles | 878.2 KB | 49.77 µs | 135.49 µs | **2.72×** |
| count a Unicode literal in Russian subtitles | 1.5 MB | 35.19 µs | 51.18 µs | **1.45×** |
| count a case-insensitive Unicode literal in Russian subtitles | 1.5 MB | 215.08 µs | 301.93 µs | **1.40×** |
| count a Unicode literal in Chinese subtitles | 794.4 KB | 14.20 µs | 19.68 µs | **1.39×** |

## Literal alternation

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count a 5-way literal alternation in English subtitles | 878.2 KB | 98.72 µs | 106.72 µs | **1.08×** |
| count a case-insensitive 5-way literal alternation in English subtitles | 878.2 KB | 137.50 µs | 518.36 µs | **3.77×** |
| count a 5-way Unicode literal alternation in Russian subtitles | 1.5 MB | 277.15 µs | 387.11 µs | **1.40×** |
| count a case-insensitive 5-way Unicode literal alternation in Russian subtitles | 1.5 MB | 1.44 ms | 1.63 ms | **1.13×** |
| count a 5-way Unicode literal alternation in Chinese subtitles | 794.4 KB | 80.05 µs | 85.58 µs | **1.07×** |

## Date extraction

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| span total of an ASCII date-extraction pattern over rustc source | 262.5 KB | 2.05 ms | 3.41 ms | **1.67×** |
| span total of a Unicode-aware date-extraction pattern over rustc source | 262.5 KB | 2.02 ms | 3.76 ms | **1.86×** |

## Ruff noqa directive

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| grep+captures for ruff's own `# noqa` pattern over CPython source | 31.0 MB | 31.53 ms | 49.18 ms | **1.56×** |
| grep+captures for a simplified `# noqa` pattern over CPython source | 31.0 MB | 17.74 ms | 51.76 ms | **2.92×** |

## Veryl lexer

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count+captures for the veryl lexer's token alternation over sample source | 147.1 KB | 38.31 ms | 31.39 ms | 0.82× |

## Cloudflare ReDoS

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| span total of CloudFlare's 2019-outage pattern over its own trigger string | 107 B | 782 ns | 618 ns | 0.79× |
| span total of the simplified pattern over a short trigger string | 102 B | 23 ns | 111 ns | **4.76×** |
| span total of the simplified pattern over a longer trigger file | 9.8 KB | 117 ns | 351 ns | **2.99×** |

## Unicode Character Database

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| grep+captures for ucd-parse's line pattern over UnicodeData.txt | 1.8 MB | 3.61 ms | 10.07 ms | **2.79×** |

## Word boundaries

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| span total of all words in 2,500 lines of English subtitles | 74.6 KB | 243.35 µs | 1.30 ms | **5.34×** |
| span total of all Unicode words in 2,500 lines of Russian subtitles | 121.0 KB | 472.62 µs | 12.77 ms | **27.03×** |
| span total of 12+ letter words in 2,500 lines of English subtitles | 74.6 KB | 17.68 µs | 156.66 µs | **8.86×** |
| span total of 12+ letter Unicode words in 2,500 lines of Russian subtitles | 121.0 KB | 370.44 µs | 7.39 ms | **19.96×** |

## AWS key scanning

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| grep+captures for a full AWS-key/secret-pair pattern over CPython source | 31.0 MB | 37.47 ms | 48.50 ms | **1.29×** |
| grep for a quick AWS-access-key-only pattern over CPython source | 31.0 MB | 16.62 ms | 27.72 ms | **1.67×** |

## Bounded repeats

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count 8-13 letter runs in 5,000 lines of English subtitles | 148.0 KB | 67.84 µs | 373.87 µs | **5.51×** |
| count 8-13 Unicode-letter runs in 5,000 lines of Russian subtitles | 243.1 KB | 360.48 µs | 635.13 µs | **1.76×** |
| count a bounded-repeat context pattern over the full rustc source file | 7.0 MB | 634.39 µs | 20.55 ms | **32.40×** |
| count runs of capitalized words over the full rustc source file | 7.0 MB | 3.69 ms | 14.46 ms | **3.92×** |

## Unstructured log to JSON

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| grep+captures for a log-token pattern over a sample log file | 23.4 KB | 252.01 µs | 389.24 µs | **1.54×** |

## Dictionary alternation

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count matches of a single, large single-pattern dictionary alternation | 60.0 KB | 7.37 µs | 146.17 µs | **19.82×** |

## Secret scanning

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count matches of noseyparker's rules combined into a single pattern | 31.0 MB | 61.97 ms | 77.93 ms | **1.26×** |

## Quadratic backtracking

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| count an adversarial alternation over 100 repeats of a worst-case input | 100 B | 77 ns | 12.14 µs | **158.10×** |
| count the same pattern over 200 repeats | 200 B | 110 ns | 44.75 µs | **407.80×** |
| count the same pattern over 1,000 repeats | 1000 B | 545 ns | 990.63 µs | **1818.80×** |

## End-anchored misses

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| reject a 256-byte miss before a short bounded class suffix | 256 B | <10 ns | 46 ns | — † |
| reject a 4 KiB miss before a short bounded class suffix | 4.0 KB | <10 ns | 49 ns | — † |
| reject a 64 KiB miss before a short bounded class suffix | 64.0 KB | 10 ns | 46 ns | **4.62×** |
| reject a 256-byte miss before a bounded repeated NUL pair | 256 B | 10 ns | 44 ns | **4.36×** |
| reject a 4 KiB miss before a bounded repeated NUL pair | 4.0 KB | <10 ns | 47 ns | — † |
| reject a 64 KiB miss before a bounded repeated NUL pair | 64.0 KB | <10 ns | 44 ns | — † |
| reject a 256-byte broad-prefix extension-filter miss | 256 B | 11 ns | 50 ns | **4.36×** |
| reject a 4 KiB broad-prefix extension-filter miss | 4.0 KB | 11 ns | 46 ns | **4.10×** |
| reject a 64 KiB broad-prefix extension-filter miss | 64.0 KB | 12 ns | 49 ns | **4.02×** |

## Candidate-dense misses

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| reject dense inner-literal candidates in a bounded captured record | 8.0 KB | 77 ns | 102 ns | **1.33×** |

## Non-UTF-8 scanning

| Scenario | Input | regexity | regex | Speedup |
|---|---|---:|---:|---:|
| find a PNG signature in 64 KB of binary | long | 1.43 µs | 1.50 µs | **1.05×** |

## Comparison engines: PCRE2 and RE2

Scope: curated corpus's own cases only (B1). The hand-written `customer_suite.rs` scenarios in the tables above have no PCRE2/RE2 arm and are not repeated here. **Speedup:** engine ÷ regexity (>1 ⇒ regexity faster). Compilation cost is excluded from every timed closure, exactly as for the `regex` crate above.

PCRE2: `pcre2` crate 0.2.11 (`pcre2-sys` 0.2.10), vendored PCRE2 C source built statically with JIT (`PCRE2_SYS_STATIC=1`; see `.cargo/config.toml`), so the PCRE2 *library* version tracks whatever `pcre2-sys` 0.2.10 vendors, not any system package. RE2: system library 20250805-1build3 via a hand-rolled FFI shim (`benches/corpus/re2_shim/`); no maintained lightweight Rust binding exists (see `benches/corpus/PROVENANCE.md`).

### Literal search

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count a literal in English subtitles | 878.2 KB | 26.39 µs | 70.93 µs | **2.69×** | unsupported[^1] | — |
| count a case-insensitive literal in English subtitles | 878.2 KB | 49.77 µs | 111.00 µs | **2.23×** | unsupported[^1] | — |
| count a Unicode literal in Russian subtitles | 1.5 MB | 35.19 µs | 105.89 µs | **3.01×** | unsupported[^1] | — |
| count a case-insensitive Unicode literal in Russian subtitles | 1.5 MB | 215.08 µs | 169.50 µs | 0.79× | unsupported[^1] | — |
| count a Unicode literal in Chinese subtitles | 794.4 KB | 14.20 µs | 37.32 µs | **2.63×** | unsupported[^1] | — |

### Literal alternation

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count a 5-way literal alternation in English subtitles | 878.2 KB | 98.72 µs | 805.42 µs | **8.16×** | unsupported[^1] | — |
| count a case-insensitive 5-way literal alternation in English subtitles | 878.2 KB | 137.50 µs | 1.77 ms | **12.86×** | unsupported[^1] | — |
| count a 5-way Unicode literal alternation in Russian subtitles | 1.5 MB | 277.15 µs | 1.85 ms | **6.69×** | unsupported[^1] | — |
| count a case-insensitive 5-way Unicode literal alternation in Russian subtitles | 1.5 MB | 1.44 ms | 9.19 ms | **6.39×** | unsupported[^1] | — |
| count a 5-way Unicode literal alternation in Chinese subtitles | 794.4 KB | 80.05 µs | 432.00 µs | **5.40×** | unsupported[^1] | — |

### Date extraction

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| span total of an ASCII date-extraction pattern over rustc source | 262.5 KB | 2.05 ms | 27.93 ms | **13.66×** | unsupported[^1] | — |
| span total of a Unicode-aware date-extraction pattern over rustc source | 262.5 KB | 2.02 ms | 44.71 ms | **22.17×** | unsupported[^1] | — |

### Ruff noqa directive

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| grep+captures for ruff's own `# noqa` pattern over CPython source | 31.0 MB | 31.53 ms | 121.70 ms | **3.86×** | unsupported[^1] | — |
| grep+captures for a simplified `# noqa` pattern over CPython source | 31.0 MB | 17.74 ms | 78.52 ms | **4.43×** | unsupported[^1] | — |

### Veryl lexer

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count+captures for the veryl lexer's token alternation over sample source | 147.1 KB | 38.31 ms | 23.12 ms | 0.60× | unsupported[^1] | — |

### Cloudflare ReDoS

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| span total of CloudFlare's 2019-outage pattern over its own trigger string | 107 B | 782 ns | 4.17 µs | **5.33×** | unsupported[^1] | — |
| span total of the simplified pattern over a short trigger string | 102 B | 23 ns | 4.29 µs | **183.28×** | unsupported[^1] | — |
| span total of the simplified pattern over a longer trigger file | 9.8 KB | 117 ns | 32.93 ms | **280287.68×** | unsupported[^1] | — |

### Unicode Character Database

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| grep+captures for ucd-parse's line pattern over UnicodeData.txt | 1.8 MB | 3.61 ms | 7.06 ms | **1.96×** | unsupported[^1] | — |

### Word boundaries

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| span total of all words in 2,500 lines of English subtitles | 74.6 KB | 243.35 µs | 957.09 µs | **3.93×** | unsupported[^1] | — |
| span total of all Unicode words in 2,500 lines of Russian subtitles | 121.0 KB | 472.62 µs | 1.11 ms | **2.34×** | unsupported[^1] | — |
| span total of 12+ letter words in 2,500 lines of English subtitles | 74.6 KB | 17.68 µs | 480.51 µs | **27.18×** | unsupported[^1] | — |
| span total of 12+ letter Unicode words in 2,500 lines of Russian subtitles | 121.0 KB | 370.44 µs | 1.22 ms | **3.28×** | unsupported[^1] | — |

### AWS key scanning

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| grep+captures for a full AWS-key/secret-pair pattern over CPython source | 31.0 MB | 37.47 ms | 111.12 ms | **2.97×** | unsupported[^1] | — |
| grep for a quick AWS-access-key-only pattern over CPython source | 31.0 MB | 16.62 ms | 60.84 ms | **3.66×** | unsupported[^1] | — |

### Bounded repeats

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count 8-13 letter runs in 5,000 lines of English subtitles | 148.0 KB | 67.84 µs | 766.79 µs | **11.30×** | unsupported[^1] | — |
| count 8-13 Unicode-letter runs in 5,000 lines of Russian subtitles | 243.1 KB | 360.48 µs | 1.58 ms | **4.39×** | unsupported[^1] | — |
| count a bounded-repeat context pattern over the full rustc source file | 7.0 MB | 634.39 µs | 28.97 ms | **45.67×** | unsupported[^1] | — |
| count runs of capitalized words over the full rustc source file | 7.0 MB | 3.69 ms | 8.88 ms | **2.41×** | unsupported[^1] | — |

### Unstructured log to JSON

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| grep+captures for a log-token pattern over a sample log file | 23.4 KB | 252.01 µs | 35.11 µs | 0.14× | unsupported[^1] | — |

### Dictionary alternation

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count matches of a single, large single-pattern dictionary alternation | 60.0 KB | 7.37 µs | unsupported[^2] | — | unsupported[^1] | — |

### Secret scanning

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count matches of noseyparker's rules combined into a single pattern | 31.0 MB | 61.97 ms | 4.62 s | **74.55×** | unsupported[^1] | — |

### Quadratic backtracking

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| count an adversarial alternation over 100 repeats of a worst-case input | 100 B | 77 ns | 12.61 µs | **164.20×** | unsupported[^1] | — |
| count the same pattern over 200 repeats | 200 B | 110 ns | 49.10 µs | **447.43×** | unsupported[^1] | — |
| count the same pattern over 1,000 repeats | 1000 B | 545 ns | 753.25 µs | **1382.97×** | unsupported[^1] | — |

### End-anchored misses

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| reject a 256-byte miss before a short bounded class suffix | 256 B | 10 ns | 237 ns | — † | unsupported[^1] | — |
| reject a 4 KiB miss before a short bounded class suffix | 4.0 KB | 10 ns | 2.73 µs | — † | unsupported[^1] | — |
| reject a 64 KiB miss before a short bounded class suffix | 64.0 KB | 10 ns | 26.58 µs | **2655.74×** | unsupported[^1] | — |
| reject a 256-byte miss before a bounded repeated NUL pair | 256 B | 10 ns | 152 ns | **14.92×** | unsupported[^1] | — |
| reject a 4 KiB miss before a bounded repeated NUL pair | 4.0 KB | 9 ns | 3.04 µs | — † | unsupported[^1] | — |
| reject a 64 KiB miss before a bounded repeated NUL pair | 64.0 KB | 9 ns | 21.90 µs | — † | unsupported[^1] | — |
| reject a 256-byte broad-prefix extension-filter miss | 256 B | 11 ns | 48 ns | **4.23×** | unsupported[^1] | — |
| reject a 4 KiB broad-prefix extension-filter miss | 4.0 KB | 11 ns | 214 ns | **19.02×** | unsupported[^1] | — |
| reject a 64 KiB broad-prefix extension-filter miss | 64.0 KB | 12 ns | 2.56 µs | **212.46×** | unsupported[^1] | — |

### Candidate-dense misses

| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |
|---|---|---:|---:|---:|---:|---:|
| reject dense inner-literal candidates in a bounded captured record | 8.0 KB | 77 ns | 414 ns | **5.38×** | unsupported[^1] | — |

Unsupported cases, with the exact recorded reason (a compile-time rejection or a genuine semantic gap versus the recorded answer -- never a changed pattern, flags, haystack, or silently omitted case):

[^1]: RE2 comparison engine not available in this build: enable the bench-re2 feature and provide the system RE2/Abseil libraries.
[^2]: PCRE2's default 8-bit build uses a 2-byte internal offset width (LINK_SIZE=2), capping compiled pattern size; this ~44 KB, 2,663-branch literal alternation exceeds it, so PCRE2 refuses to compile with "regular expression is too large" (both the system library and pcre2-sys's vendored static build share this default).

### PCRE2 (curated corpus)

- **regexity faster or equal:** 37 of 40 measurable scenarios
- **Median speedup:** 5.39×
- **Best:** 280287.68× (span total of the simplified pattern over a longer trigger file)
- **Worst:** 0.14× (grep+captures for a log-token pattern over a sample log file)
- **Excluded from ratios:** 4 below the reporting floor

### RE2 (curated corpus)

- **regexity faster or equal:** 0 of 0 measurable scenarios
- **Median speedup:** 0.00×

## Summary

### All scenarios

- **regexity faster or equal:** 57 of 59 measurable scenarios
- **Median speedup:** 2.92×
- **Best:** 1818.80× (count the same pattern over 1,000 repeats)
- **Worst:** 0.79× (span total of CloudFlare's 2019-outage pattern over its own trigger string)
- **Excluded from ratios:** 5 below the reporting floor

> Read each median and its extremes together: the scenarios span several orders of magnitude, and any one number over that spread describes none of them.
>
> † Ratios below the 10 ns reporting floor are omitted rather than presented as stable comparisons.
>
> Wall-clock numbers are only meaningful from a quiet machine, and every figure here is a median with no tail reported. The checked-in instruction-count gates remain the load-independent way to judge a code change. Regenerate this file with `scripts/perf_report.rs`.
