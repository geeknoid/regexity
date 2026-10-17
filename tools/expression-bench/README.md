# Temporary expression benchmark

This standalone tool compiles and times the real-world patterns in
`../../expressions.json`. It is intentionally outside the root Cargo workspace
and writes only under `tools/expression-bench/results/`.

## Current snapshot storage

`expressions.json` remains a JSON array with all original expression metadata,
historical benchmarks, and snapshot history. Each `benchmark.current_snapshot`
uses `regexity-expression-current-snapshot-ref-v1`: it retains the source,
pattern identity, and status summary, and replaces the expanded operations with
`snapshot_evidence`, `snapshot_sha256` (SHA-256 of the committed file bytes), and
`expression_index`. The complete original payload is the corresponding entry in
`benches/performance_runs/current_snapshot.json.gz` under `expressions`, minus
its `index` field. The compressed snapshot also retains every canonical cell.

Python readers needing the expanded legacy snapshot view can import `load` from
`benches/performance_runs/expression_snapshot_refs.py` (with that directory on
`sys.path`). It accepts both legacy inline snapshots and compact references and
checks the file hash, source, index, pattern, and summary before resolving.
Ordinary JSON readers of expression/compiler/runtime metadata need no changes.
The current-snapshot updater uses this reader and writes references, retaining
prior expanded payloads in history if their semantic contents change.

To compact an already-published snapshot without importing any measurements:

```bash
PYTHONDONTWRITEBYTECODE=1 python benches/performance_runs/expression_snapshot_refs.py
```

Packaging requires exact equality with every existing current expression payload.
It does not regenerate or certify the snapshot. The published aggregate remains
the last partial checkpoint (41,154 cells, 16,728 expression memberships, 21,967
paired measurements); newer owner reports are not aggregated. The known raw
profile-alias admission guard defect remains unresolved. Do not perform a full
results import through that guard or treat packaging as fresh certification.

## Running the benchmark

Run a smoke sample:

```bash
tools/expression-bench/run.py --limit 16 --batch-size 4
```

Run the complete staged sweep:

```bash
tools/expression-bench/run.py
```

For a fresh Rust-vs-`regex` comparison without replacing the prior sweep's
results or recompiling unrelated source dialects:

```bash
EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS=2 \
  python3 tools/expression-bench/run.py --rust-only \
  --results-dir tools/expression-bench/results/current
```

Use the same options with `--resume` after interruption. A short timing budget
is useful for screening, but small wall-clock differences require deterministic
Callgrind confirmation before being called current instruction losses.

Use `--compile-census benches/performance_runs/sswork_expression_compile_census.json.gz`
with `run.py` or `inventory.py` to retain source-bound unsupported-comparison
reasons and compiler gaps. The runner writes every selected expression to
`comparison_coverage.json`; no expression is removed from correctness coverage.
The human-approved 1,417 Rust syntax rejections are not measurements or wins.
Actual Rust compilation additionally found four default size-limit failures;
these remain unresolved, not exclusions. Regexity source generation is only
partially inventoried, and its acceptance is not generated-Rust validation or
operation parity.

Build the bounded compiler inventory without generating corpus matchers:

```bash
CARGO_BUILD_JOBS=1 EXPRESSION_BENCH_LEN=0 cargo build \
  --manifest-path tools/expression-bench/Cargo.toml --bin inventory-compile
tools/expression-bench/target/debug/inventory-compile expressions.json reference 0 16728
tools/expression-bench/target/debug/inventory-compile expressions.json regexity 100 1
```

The binary flushes one JSON record per expression. `reference` performs actual
default Rust-regex compilation; `regexity` performs Rust-dialect source generation.
Use an external timeout for bounded native ranges. The resumable Python census
controller is `benches/performance_runs/expression_comparability.py`; its
`--native-budget-seconds` and `--timeout-seconds` bound the native prefix sweep.
`benches/performance_runs/expression_dispatch.py` reconciles all 192 Count
partitions without removing any of the 217,464 declared cells.

Useful controls:

- `--resume` continues at the first expression whose compile and runtime records
  are not complete. It removes partial records for that expression first, so a
  killed build or case can continue without duplicating measurements.
- `--start N --limit N` selects a corpus range.
- `--batch-size N` controls how many generated matchers share one build.
- `--compile-timeout SECONDS` bounds each build. Failed batches are bisected
  until the responsible expression is isolated.
- `--case-timeout-ms MILLISECONDS` bounds one expression over the complete
  synthetic runtime corpus.
- `EXPRESSION_BENCH_INDEXES=10,42,99 cargo build --release` builds a compact
  runner containing only those corpus indexes for targeted investigation.
- `EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS=N` caps the timed repetitions for
  each implementation/regime after one untimed calibration run (default:
  50ms). Set it to `0` only when reproducing historical uncapped evidence.

The iteration planner still uses up to 1 MiB of input for fast cases. For a
slow case it geometrically reduces repetitions to fit the per-measurement
budget, never below one. Thus the recorded count and per-iteration timing keep
their regex semantics while one pathological implementation cannot consume
the whole per-expression timeout merely by repeating an already measured
answer thousands of times.

Each expression is compiled with the closest Regexity dialect:

| Source engine | Regexity dialect |
|---|---|
| `.NET Regex` | `DotNet` |
| `ECMAScript RegExp`, `Rust regress` | `JavaScript` |
| `Go regexp (RE2)`, Prometheus RE2 | `Go` |
| `Java Pattern`, Kotlin Regex | `Java` |
| `Python re` | `Python` |
| `Rust regex` | `Rust` |
| PCRE-family, Perl, Ruby, Oniguruma, YARA, POSIX, XML Schema | `Pcre` |

The last row is an approximation where Regexity has no exact source dialect.
Rejections are recorded rather than silently retried under a different dialect.
The original corpus also does not record flags supplied outside the pattern
string, so expressions depending on external ignore-whitespace, multiline,
case-insensitive, or similar options are measured with dialect defaults.

If both Regexity's Rust dialect and the pinned `regex` crate accept a pattern, the runner
generates a separate Rust-dialect Regexity matcher and compares its answers and
runtime with `regex`. Runtime inputs cover empty and pattern-text inputs, ASCII
and Unicode prose, repeated-byte miss/candidate regimes, alternating input, and
sparse/dense occurrences of a literal derived from the pattern.

Outputs:

- `results/compile.ndjson` — dialect acceptance, Rust compatibility, selected
  Regexity search strategy and count plan/size dispatch, generated size, and
  compile errors.
- `results/runtime.ndjson` — per-regime timings, counts, progress markers, and
  timeout records.
- `results/summary.json` — aggregate compile/runtime result.
- `results/outliers.json` — timeouts, answer mismatches, Regexity losses over
  5%, and the slowest native-dialect regimes.
- `results/build.log` and `results/runner.err` — diagnostics.
- `results/provenance.json` — source revision and dirty-tree fingerprint,
  corpus hash, pinned `regex` version, toolchain, machine, and measurement
  flags. Builds and final summarization recheck these inputs, and resuming
  refuses changed inputs; older sweeps without this file are
  historical screening data, not a reproducible current-revision baseline.

Build a complete per-expression count inventory and deterministic holdout:

```bash
python3 tools/expression-bench/inventory.py \
  tools/expression-bench/results/current
```

`results/inventory.tsv` reports all source expressions, comparison status,
selected count backend and bound, elementary pattern features, the worst
regime/ratio, and win/loss counts. The companion `.json` gives totals and
provenance. A source repository is assigned wholesale to a fixed holdout
by a stable hash; training expressions whose normalized lexical shape also
occurs in holdout sources are quarantined as a lexical leakage screen.
These shapes are coarse proxies, **not** a parsed AST or proof of structural
equivalence. A timeout is classified as a timeout even if earlier regimes
finished; partial results never count as wins. The current sweep covers only
`count`, not the other public operations, and its wall-clock ratios are
screening data rather than instruction-count evidence.
Build failures and build timeouts have their own inventory statuses rather
than being labeled semantic rejections.

For parsed semantic-tree families instead of the legacy lexical screen:

```bash
EXPRESSION_BENCH_LEN=0 cargo run \
  --manifest-path tools/expression-bench/Cargo.toml --bin inventory-families \
  -- expressions.json > /tmp/regexity-families.ndjson
python3 tools/expression-bench/inventory.py \
  tools/expression-bench/results/current \
  --families /tmp/regexity-families.ndjson \
  --output tools/expression-bench/results/current/parsed-inventory.tsv
```

The exporter uses pinned `regex-syntax` **0.8.11** and typed HIR nodes, not
Debug-string hashes or a new public compiler AST API. Schema
`rust-hir-coarse-tree-v1` preserves capture structure, look kind, Unicode/byte
class representation, ASCII/non-ASCII coverage, zero/positive repeat minimum,
finite/unbounded maximum and greediness. It deliberately drops literal/class
identity, capture names, literal lengths and exact repeat numbers. The loader
checks parser/configuration/schema provenance, every corpus index/expression,
all parser outcomes and compile-source bindings; parser errors remain visible
and cannot enter training. A reference-accepted pattern without a parsed family
fails classification.

Source selection remains unchanged. Quarantine additionally follows connected
components of coarse-tree label substitution, concat/alternation subtree
deletion and unary unwrapping (insertion is the inverse), including transitive
neighbors. These broad families can quarantine substantially more than lexical
shapes; do not weaken them after inspecting performance. The companion JSON
records artifact/corpus SHA-256s, parser provenance, parse failures, family and
component counts, the exact neighbor relation and partition sizes. Keep the
artifact beside the complete sweep. This is **HIR**, not the compiler's original
syntactic AST; normalization can merge or restructure syntactic mutations, so
it is not complete syntactic one-edit quarantine. Historical sweeps and already
exposed source splits are **not sealed holdouts**. Neither this option nor a
fresh structural export refreshes loss totals without a complete matched sweep.

For conservative syntactic-AST **and** semantic-HIR screening, export both
artifacts from the same corpus and pinned parser:

```bash
EXPRESSION_BENCH_LEN=0 cargo run \
  --manifest-path tools/expression-bench/Cargo.toml --bin inventory-ast-families \
  -- expressions.json > /tmp/regexity-ast-families.ndjson
python3 tools/expression-bench/inventory.py \
  tools/expression-bench/results/current \
  --families /tmp/regexity-families.ndjson \
  --ast-families /tmp/regexity-ast-families.ndjson \
  --output tools/expression-bench/results/current/ast-hir-inventory.tsv
```

`--ast-families` requires `--families`; AST grouping cannot weaken the prior
HIR quarantine. Schema `rust-ast-coarse-tree-v1` preserves literal character
counts, capture/scope structure, explicit flag states, assertions and repeat
shape before HIR normalization. It collapses literal/class identity, class
bodies, capture names and exact repeat values. Syntax failures and semantic
HIR failures are distinct, with explicit diagnostics; neither can train.
A reference-accepted case without a semantically parsed family still fails
classification rather than becoming a training example.

Schema `rust-ast-hir-coarse-union-v1` groups the transitive union of both
neighbor graphs, including edges that alternate between AST and HIR. AST
edits recanonicalize affected parents, preserving empty alternatives and
flattening concat/alternation nodes; a disk-backed hole index avoids keeping
all edit signatures in memory. The JSON records both artifact fingerprints,
parser provenance, components, failure categories and source partitions.
Source splits are unchanged. This remains coarse leakage screening, not
complete syntactic mutation protection or a sealed holdout. Keep both family
artifacts with the complete matched runtime sweep; no structural export alone
refreshes loss totals or establishes instruction-count improvements.

The first fresh parsed-family sweep is retained as **partial rejected
screening**, not a current complete loss inventory: it exposed corpus77's
`\n|(\r\n)|\r` Count mismatch (four versus reference three). `FewLiterals`'s
shortened window had missed a longer earlier-starting literal crossing the
current best start. The correction includes the literal's overlap tail and
preserves preference ties, with a zero-start early exit. New Count/span/capture
and independent ordered-byte CI oracles cover the defect. Fresh bounded
standalone parity passes **19,560 public** and **47,344 helper** screens,
including Count, complete spans, every capture group and exact pattern IDs.
The optimized campaign passes **2,367,959 integrated native screens**, all
**637 byte-identical compiler-source controls** and all **1,992 protected
instruction cells** against promoted banded R2 at the unchanged 5% per-cell
gate. Scalar392 and composition48 are identical; Regexity envelope1344 has
1,310 identical and 34 increases, maximum ratio **1.0256410256410255**.
All eight selected long floor cells are identical. Immutable promotion evidence
records all eight TSV hashes; the floor TSV SHA-256 is
`55b2c85ffdb5813fef15aba18b3b57cc3c090c3aac326ecc409723ff1b16bd5e`.
This promotes the correctness repair, not a universal speedup; case-sensitive
LiteralSet calibration remains uncertified until remeasurement.
Do not resume or merge the old prefix after source changes;
use a fresh isolated sweep. The historical 303 cases remain untouched.

The recovered R2 sweep subsequently completed all 16,728 expressions with no
Count mismatch, 37 explicit generated-code compilation failures and 16 runtime
timeouts. Its source-bound HIR inventory and same-outcome AST/HIR projection
remain immutable screening evidence. The independent DFA Count support repair
compiles all 37 formerly failing patterns but does not retroactively change
that sweep's outcomes or loss totals.

The corpus-free ownership regression target exercises public string/byte
operations, forcing, dispatch boundaries and shared tables:

```bash
EXPRESSION_BENCH_LEN=0 cargo check \
  --manifest-path tools/expression-bench/Cargo.toml --test count-dfa-support
```

CI executes that target. Targeted standalone parity and 135 instruction-identical
Count controls validate the support repair locally; those controls are not a
replacement for a fresh matched corpus sweep or the full promotion envelope.

The subsequent training-only EndAnchored Count changes add cheap ASCII
terminal-class and terminal-boundary rejection where structural proofs are
authoritative. Class proofs union nullable consuming suffixes without admitting
empty whole matches; optional consuming tails block EOF boundary proofs.
Non-ASCII tails use the original matcher, and byte/multiline/EndZ/nullable
whole-match neighbors retain their previous paths. The corpus-free public regression target
is `end-count-terminal`:

```bash
EXPRESSION_BENCH_LEN=0 cargo check \
  --manifest-path tools/expression-bench/Cargo.toml --test end-count-terminal
```

CI runs this target. The final bounded 105-cell train matrix and 210-cell
assertion matrix pass unchanged 5% same-path instruction gates; all 135 earlier
Count controls remain instruction-identical. Training misses improve for
5447, 5411 and 6919, without claiming the full promotion envelope or a refreshed
corpus loss total. In Rust, 6919's `\<`/`\>` are directed word boundaries, not
angle-bracket literals; its corrected controls contain actual matching word tails.
Rejected Unicode-scalar and empty-cell-regressing versions remain documented
separately in `PERF-PLAN.md`, not promoted into frozen corpus outcomes.

The follow-on guarded absolute-end Count work connects reverse primaries'
selected Count functions to the public method and admits capture-free reverse
Count behind existing mandatory-content/class guards. It shares the terminal
proof above, preserving early rejection before content scans. Nonabsolute
anchors retain their public iteration; selective forward families and existing
specialized reverse parsers remain protected. Its public regression target is
`end-count-reverse`:

```bash
EXPRESSION_BENCH_LEN=0 cargo check \
  --manifest-path tools/expression-bench/Cargo.toml --test end-count-reverse
```

CI runs this target. A separate 112-cell training gate for indices 8191 and
14054 passes the unchanged 5% threshold; 105 prior training cells also pass,
and all 135 prior support controls remain instruction-identical. Bounded parity
covers 9,550 string and 2,919 byte cases plus the earlier terminal screens.
Sass's 4096-byte ASCII match drops from 4,031,547 to 797 instructions.
Entry-point matching remains expensive despite removing capture confirmation;
its missing-`=` control drops from 50,220,305 to 578. These are scoped
instruction results, not a corpus refresh, general calibration or full
promotion envelope. The Sass `mandatory-absent` fixture contains `s` and is
treated as a near miss, not evidence of absent-content rejection.

The lazy-DFA driver subsequently stopped materializing unused byte-class
transitions and interning their targets. A transition is computed on first use;
cached hits, priority, previous-byte context, end-of-input outcomes and the
bounded uncached fallback keep their semantics. The corpus-free regression
target is `lazy-on-demand`:

```bash
EXPRESSION_BENCH_LEN=0 cargo check \
  --manifest-path tools/expression-bench/Cargo.toml --test lazy-on-demand
```

CI runs this target and shared cache-invariant assertions. Its 180-cell Count/
Find instruction matrix and the 112-cell entry-point/Sass matrix pass the
unchanged 5% gate without regressions. All 105 prior training, 210 assertion
and 135 support cells are instruction-identical. Entry-point ASCII matching
at 4096 bytes drops from 123,201,877 to 2,388,747 instructions. Bounded public
parity covers 5,103 new cases and 28,150 previous cases; exact bounded cache
checks also exercise untouched class entries, cached hits, EOI and saturation.
This is a private runtime optimization, not a calibration refit or corpus/full
promotion-envelope refresh.

Count-only lazy reverse search subsequently gained early acceptance through
the doc-hidden generated-code helper `lazydfa_find_any_start`. It returns an
actual accepting start; primary Find/Captures still use `lazydfa_find_start`
to retain leftmost spans. Driver thresholds, cache bounds and eager DFA/Pike
paths are unchanged. Against the on-demand baseline, all 112 target Count
cells pass the unchanged 5% gate with no regressions; 4096-byte entry-point
ASCII positives drop from 2,388,747 to 1,883,388 instructions. The other
630 scoped cells are instruction-identical, and all 33,253 public-operation
parity cases pass. Shared reverse invariants and emitted helper-separation
assertions cover the semantic distinction. Immutable evidence is recorded in
`lazy-accept-final-validation.json`; full promotion envelopes and corpus
totals remain unrefreshed.

The shared lazy cache now computes EOI outcomes only when requested, rather
than with every newly materialized byte row. True and false results are cached
independently; uncached fallback and the 256-state ceiling remain unchanged.
Against early acceptance, entry-point ASCII positives at 4096 bytes drop from
1,883,388 to 1,194,671 instructions. All 742 scoped cells pass the unchanged
5% gate, including a maximum 3.055% increase in the lazy-operation controls;
the 450 prior training/assertion/support cells are instruction-identical.
All 33,253 public-operation parity cases pass, with exact shared assertions
covering deferred EOI, true/false cache hits, byte-row independence and
saturation. `lazy-eoi-final-validation.json` records the scoped evidence and
tradeoff; this is not a full-envelope or corpus refresh.

Bulk extension of reversed split branches subsequently removes per-branch
stack capacity checks while preserving closure priority. Against independent
EOI, all 742 scoped cells pass with maximum instruction ratio 1.0; entry-point
ASCII positives at 4096 bytes drop from 1,194,671 to 907,878 instructions.
All 33,253 bounded public-operation cases pass. Shared assertions cover wide
splits, Match truncation, duplicate/cyclic edges and forced stack growth,
alongside cache/EOI invariants. `lazy-bulk-final-validation.json` preserves
this stage independently. The combined EOI/bulk changes still carry the
previously documented, within-gate literal-miss tradeoff relative to early
acceptance; this stage does not erase that baseline or claim a corpus refresh.

Generic absolute-end reverse Count now carries its own capture-erased CPS
helpers and scratch layout across an NFA primary reroute. Scoped dependency
checks distinguish owned helpers from unresolved primary dependencies;
nonabsolute EndZ lowering stays unchanged. Training index 1392's 4096-byte
dense miss drops from 5,461,552 to 151 instructions, while its tiny/empty
controls pass the unchanged 5% gate. All 742 prior scoped cells are
instruction-identical. New format-selector cases run in `end-count-reverse`,
covering forced routes, long numeric tails, byte inputs, captures and Python
final-newline semantics; new plus prior bounded public parity totals 68,229
cases. `format-selector-final-validation.json` preserves the final stage and
the rejected automaton/empty-overhead experiments. This changes helper support
ownership and the single-end work contract, not calibration or frozen results.

Eager reverse Count subsequently stops at the nearest genuine acceptance,
while primary span recovery retains its full-leftmost walk. A fused
nonzero/unflagged continuation test avoids the long-miss penalty that rejected
the initial early-return experiment. Training indices 582 and 2606 pass all
112 target cells with maximum ratio 1.0; requested-length-4096 ASCII positives
drop from 66,131 to 634 and from 69,731 to 116 instructions, respectively.
Long suffixes and near misses improve too; the existing candidate-content
prefilter is included, so not every positive becomes constant work.

The `end-count-reverse` CI target adds default/forced Reverse string and byte
screens. Bounded new plus prior public parity totals 108,493 cases, including
full Find/capture iteration and invalid UTF-8. Shared driver assertions cover
nearest acceptance, floor/EOI, nullable/dead states, right context and quit;
compiler assertions keep the existence helper out of primary span recovery.
`eager-count-final-validation.json` retains the 112-cell gate, 798 neighboring
controls and rejected initial stage independently. Runtime table layout,
thresholds, selection and calibration stay unchanged; frozen outcomes and
full promotion envelopes remain unclaimed. All neighboring controls pass,
with maximum ratio 1.0122 in nullable dense Find iteration; this within-gate
tradeoff is retained explicitly, not described as universal zero regression.

Captured Anchored Count now retains its span-entry alternative through a
banded primary floor: the selected kernel and guards stay intact, while its
outer confirmation and long NFA arm avoid capture publication. The bounded
short arm and primary Find/captures keep their previous behavior. Index
9297's long ASCII positive drops from 921,491,054 to 489,635,744 instructions;
all 112 target cells pass the unchanged 5% gate. NFA state work and anchored
global literal scans remain, so this is not a complete repair of the measured
fallback cliff or a claim of quadratic scaling.

Default/forced NFA string/byte cases cross the primary band in
`end-count-reverse`; new plus prior bounded public parity totals 111,165.
`anchored-span-final-validation.json` preserves the target gate, 910 preceding
controls and the ineffective preparation-only stage. No thresholds,
calibration, primary capture behavior or frozen outcomes were changed.

Anchored Count now rejects a mandatory case-sensitive literal-prefix miss
after FIRST and before its existing global required-literal scan. Reusing
the existing leading-literal analysis avoids new nullable-prefix expansion;
folded, disabled-heuristics and RTL paths remain unchanged. Replacing FIRST
was rejected for five cheap-control regressions, so FIRST stays in place.
Index 14228's long `a`-prefix miss drops from 419,870 to 43 instructions;
all 112 target cells pass the unchanged 5% gate. Its long ASCII positive
grows from 1,592 to 1,603, a recorded within-gate tradeoff.

New default/forced NFA/folded string and byte screens raise bounded public
parity to 116,246 cases. `anchored-literal-final-validation.json` retains
the target gate, 910 preceding controls and rejected replacement stage.
Optional prefixes, the large NFA state-work cliff, frozen outcomes and
full promotion envelopes remain outside this improvement.

The span-only Pike walk also consumes byte states as its ordered closure
visits them, rather than storing and revisiting a closed-state vector.
Higher-priority continuations survive a later match; lower-priority work
is still truncated, and EOI consumes nothing. Static and dynamic forms
share this rule. Tagged captures, reverse search, tables and bands are
unchanged.

Index 9297's long ASCII Count drops from 489,635,744 to 382,318,523
instructions; all 112 current target cells pass with no increases.
The wide Unicode closure remains expensive. Exact before/after helper
comparison covers 12,302,320 dynamic/static cases and explicit priority,
EOI and UTF-8 witnesses; 116,246 public cases are rechecked.
`nfa-span-fused-final-validation.json` preserves these proofs and the
unchanged 5% target/910-neighbor gates, not full promotion envelopes.

Wide dynamic span closures now skip failing immediate byte targets
before pushing them on the split stack. Other targets, including
assertions, saves and acceptance at EOI, retain their existing ordered
walk. Tables, tagged captures, reverse search and bands are unchanged.

Index 9297's long ASCII Count drops again, from 382,318,523 to
118,740,807 instructions; the Unicode case drops from 384,545,785
to 121,820,288. All 112 target cells pass without increases.
`nfa-span-filtered-final-validation.json` retains the immediate fused
baseline, unchanged 5% target/910-neighbor gates, 12,302,320 exact-span
cases and 116,246 public cases. Wide branch scanning, optional-prefix
rejection scans and full promotion envelopes remain open.

Anchored prefix guards now follow the haystack's encoding: FIRST reuses
the emitter's byte/text reader, and exact prefixes reuse `literal_needle`.
Raw `\x89\xaa` stays two bytes in byte mode rather than becoming UTF-8.
This repairs Count returning zero for a byte match that IsMatch found.
Text decoding and the previous guard order are preserved.

New Latin-1, invalid-byte and valid-UTF-8-byte-pair screens raise bounded
public parity to 119,824. `anchored-byte-prefix-final-validation.json`
records the reproduction and compiler proof; all 1,022 preceding
instruction cells retain exact-byte-identical executables.

Anchored Count also recognizes a finite optional head followed by mandatory
literal prefixes, using the existing literal-set expander rather than
broadening shared nullable-prefix analysis. Both consumed and skipped
paths are checked after FIRST and before the global scan; byte encoding,
folded/disabled/RTL exclusions and overlapping prefixes are preserved.

Index 9297's long prefix/late-literal/wrong-optional-prefix misses now cost
68 instructions. All 112 targets pass the unchanged 5% gate; the tiny
ASCII positive increases from 804 to 817 and the long positive by 24.
All 910 preceding control executables are byte-identical. New public
screens raise bounded parity to 128,016.
`optional-prefix-final-validation.json` retains these scoped results;
full promotion envelopes remain open.

Filename-like Count now recognizes greedy class-prefix segments whose
entire suffix stays within the prefix class. Each maximal class run has
at most one non-overlapping result, so Count checks suffix eligibility
without finding or publishing spans. Disjoint marker/Q classes use the
existing marker scanners and non-overlapping bounded backward checks;
overlapping classes keep a single capped-run scalar scan. Primary Find,
IsMatch and captures are unchanged, with strict structural and option
exclusions rather than pattern strings or tuned length cutoffs.

Training index 15678's long ASCII positive drops from 233,826,444 to
1,260 instructions, its Unicode positive from 239,085,242 to 2,220,
and its 1024-byte-prefix `.1` failure from 7,564,078,035 to 462.
The failure and long positive previously used different dispatch bands;
these numbers do not establish a scaling exponent. Earlier tracking and
marker candidates failed the unchanged gate and remain recorded.
The retained required-literal preflight preserves cheap misses.

All 112 final targets pass without increases, and all 1,022 preceding
control cells retain byte-identical executables. New structural, Unicode,
capture and exclusion screens raise bounded public parity to 204,384.
`filename-count-final-validation.json` retains the current baseline,
failed variants, metadata proof and scoped gates. Full promotion envelopes
and refreshed corpus totals remain open.

Anchored class-keyword Count now directly validates a unique prefix end
when the nullable class prefix is disjoint from every finite keyword's
first character, followed by one required unit. The existing finite
expander and mode/option contracts stay authoritative. FIRST and the
global required-literal preflight remain: removing them lost cheap
controls, while a new stop scanner lost cold-start and Unicode controls.
The retained change removes captured CPS verification rather than
introducing a new scanner or haystack-length threshold.

Index 12109's long ASCII positive changes from 62,914 to 60,153
instructions, Unicode positive from 226,843 to 211,774, and wrong-prefix/
late-keyword rejection from 177,624 to 60,177. All 112 targets pass the
unchanged gate without increases; all 1,134 preceding cells retain
byte-identical executables. Bounded public parity rises to 267,739.
`anchored-keyword-final-validation.json` records failed candidates,
structural/option proofs and final-source identity for all 1,246 cells.
Full promotion envelopes and current corpus outcomes remain unclaimed.

Suffix-anchored fixed-field Count now skips bytes before a shared
mandatory ASCII opener. The structural proof requires every branch's
anchor to follow its opening literal; descriptors have no assertions,
so trimming at that ASCII boundary preserves matching context. Suffix
retries and greedy forward confirmation are unchanged.

For current index 3839, 4 KiB dense `Build` candidates without an opener
drop from 6,300,882 to 564 instructions; the ASCII neighbor drops from
6,008,013 to 563. All 112 targets pass the unchanged 5% gate
(64 improve, 48 increase, maximum ratio 1.017931), and all 1,246 preceding
controls retain byte-identical executables. Bounded public parity rises
to 312,763. `fixed-field-final-validation.json` records the structural
proof and scoped evidence. Dense suffixes after a wrong opener remain
expensive and are the next attribution target. Full promotion envelopes
and refreshed corpus outcomes remain unclaimed.

Bounded suffix-field branches sharing an identical opening literal now
reuse the existing forward fixed-opener counter. Every run must be
finite, bounding verification work per opener by the pattern; unbounded
and unequal-opener suffix routes remain unchanged. The generated ASCII
opener skip remains before the helper because removing it failed cheap
rejections in the first candidate.

Against that skip baseline, index 3839's long wrong-opener rejection
changes from 6,311,206 to 1,876 instructions and dense positives from
954,519 to 538,938. All 112 targets pass with 70 improvements and
42 identical cells, no increases; all 1,246 preceding controls remain
byte-identical. Bounded public parity rises to 342,809, including ordered
branch, partial-opener, unbounded and Unicode-opener neighbors.
`bounded-field-final-validation.json` preserves both candidates and
the structural admission proof. Full promotion envelopes and refreshed
corpus outcomes remain unclaimed.

Anchored delimited-record Count now tests finite exact prefixes and the
first closing delimiter of a nonempty excluded-character field when an
unrestricted tail accepts every remainder. It reuses the byte scanner
and anchored preflight, skipping captured/span verification and trailing
field consumption. Nonabsolute starts, restricted fields/tails, folded
prefixes, atomic alternatives, non-ASCII delimiters and mode/backend
opt-outs retain their prior routes.

Index 14228's long ASCII field changes from 2,533 to 616 instructions,
Unicode field from 3,013 to 1,096 and unrestricted tail from 2,020 to
103. The structural Pike neighbor changes from 570,039 to 607 and its
long tail from 488,124 to 94. All 112 targets improve (maximum ratio
0.875). The 1,358 preceding controls pass without increases: 1,246 retain
byte-identical executables; the changed 112-cell executable is freshly
measured, with 56 improvements and 56 identical cells. Bounded public
parity rises to 401,478, including byte-mode and capture screens.
`anchored-record-final-validation.json` preserves the scoped evidence
and admission proof. Full promotion envelopes and refreshed corpus
outcomes remain unclaimed.

Anchored delimited-terminal Count now validates a final required scalar
and absence of internal delimiters when a nullable backtrackable field
and terminal run both exclude that ASCII delimiter. Finite exact
prefixes and absolute anchors remain required. Atomic or bounded first
fields, delimiter-containing terminal units and mode/backend opt-outs
retain their previous route.

For index 9297, the 4 KiB Unicode positive changes from 141,120,286 to
1,728 instructions; missing-delimiter rejection changes from 59,491,464
to 61. All 112 targets pass with 96 improvements and 16 identical cells,
no increases. The 1,470 preceding controls pass without increases:
1,358 retain byte-identical executables; the changed 112-cell executable
is freshly measured, with 47 improvements and 65 identical cells.
Bounded public parity rises to 448,868. An initial partial candidate
failed delimiter parity due emitted disjunction precedence and remains
separate from the corrected completed measurements.
`collection-type-final-validation.json` records the evidence.
Full promotion envelopes and refreshed corpus outcomes remain unclaimed.

Terminal keyword numeric Count now uses a guarded hybrid for absolute-end
chains with disjoint leading, keyword, separator, numeric and optional
ASCII-marker edges. Short inputs and Unicode terminal digits retain the
reverse automaton. Long matching ASCII runs reuse `RangeScanner::rfind`
after 512 bytes; primary Find and Captures remain unchanged. Structural
overlaps, bounded/nullable runs, folded keywords, non-ASCII markers,
EndZ/multiline ends and mode/backend opt-outs retain the previous route.

For index 8312, the 4 KiB digit and whitespace cases change from 53,491
to 11,825 and 54,501 to 14,980 instructions. The ASCII neighbor changes
from 61,673 to 11,792 and 62,184 to 12,961. All 112 targets pass the
unchanged 5% gate: 12 improve, 56 are identical, 44 increase within
the gate; maximum ratio is 1.025455. Empty, invalid-terminal and
wrong-keyword cells are identical. All 1,582 preceding controls retain
byte-identical executables. Bounded public parity rises to 496,288.
Five failed variants remain separate from the retained isolated hybrid;
`limit-suffix-final-validation.json` preserves its evidence.
Full promotion envelopes and refreshed corpus outcomes remain unclaimed.

Repeated delimiter-tail Count now admits minimum-one greedy/lazy
repetitions ending at absolute End when an ASCII delimiter unit and
nullable unbounded tail are disjoint. The final group alone decides
existence; primary matching and captures remain unchanged. Higher
minima, bounded/nonempty tails, overlap, atomic outer repetitions,
non-ASCII delimiters, EndZ/multiline ends and mode/backend opt-outs
retain the existing route.

The hybrid preserves short/dense paths through the reverse automaton
and shared terminal guard. Long tails reuse last-byte delimiter
searches and the forward SIMD range scanner; repeated validated Unicode
scalars compare UTF-8 bytes instead of repeating classification.
Index 2419's 4 KiB ASCII and Unicode tails change from 53,363 to 3,870
and 159,879 to 48,234 instructions. The ASCII neighbor changes from
53,372 to 3,803; dense newline cases improve from 121/132 to 88/97.
All 112 cells pass the unchanged 5% gate: 20 improve, 39 are identical,
53 increase within the gate; maximum ratio is 1.042395. All 1,694
preceding controls retain byte-identical executables. Bounded public
parity rises to 538,957; four failed candidates remain separate.
`newline-suffix-final-validation.json` records the retained evidence.
Full promotion envelopes and refreshed corpus outcomes remain unclaimed.

Source annotation Count now recognizes structurally disjoint terminal
field chains across shared-prefix alternatives. The fixed literal before
the positive field may also occur inside it: validate the terminal field
suffix once, search candidate literals backward, and check each opener.
Preceding runs exclude the field, so candidate retries remain linear.
The plan requires exact End, at most 16 branches, one overlapping field
boundary, an exact prefix literal of at least two bytes and disjoint
remaining run boundaries. Existing mode/backend opt-outs, atomic
wrappers, bounded/overlapping runs and operated/case-folded builtin
classes retain their prior routes.

The non-inlined hybrid preserves short inputs and late short suffixes
through reverse Count. Direct validation is selected only for long
inputs with a selected ASCII terminal-tail byte and matching bytes
512/16 positions before EOI; this probe only dispatches, never rejects.
It reuses existing last-byte and reverse range scanners. Index 6874's
4 KiB fields/whitespace change from 53,696 to 12,560/14,422 instructions;
the ASCII neighbor changes from 61,833 to 12,318/13,341.
All 112 targets pass the unchanged 5% gate: eight improve, 42 are
identical and 62 increase within the gate; maximum ratio is 1.047620.
All 1,806 preceding controls retain byte-identical executables, also
confirmed with the targets after final proof hardening. Four public
matchers add 20,384 cases; accumulated bounded parity is 559,341.
The initial non-admitting recognizer and two failed dispatch candidates
remain separate. `source-map-final-validation.json` records the retained
evidence. Full promotion envelopes and refreshed corpus outcomes remain
unclaimed.

Optional-separator Count now recognizes finite ASCII opener units followed
by two identical positive unlimited runs separated by an optional ASCII
unit, ending at absolute End. Opener and separator exclude the run.
With a separator, the maximal reverse runs prove the fields; without it,
at least two scalars in the merged run suffice. First-run atomicity,
unequal/bounded/nullable/higher-minimum runs and overlapping boundaries
remain excluded. Short inputs and non-ASCII terminal digits keep reverse
Count; isolated hybrid/direct functions preserve cheap guards.

Training index 5411's 4 KiB first/terminal runs change from 53,459 to
11,837/12,343 instructions, and merged digits from 53,433 to 12,312.
The ASCII neighbor changes from 58,224 to 12,507/13,013 and 58,196 to
12,982. All 112 targets pass the unchanged 5% gate: 12 improve, 49
are identical and 51 increase within the gate; maximum ratio 1.010753.
Of 1,918 preceding controls, 1,813 retain byte-identical executables;
105 were freshly measured at their original pathname and pass with
maximum ratio 1.012904. Eight public matchers add 38,856 cases;
accumulated bounded parity is 598,197. Four failed candidates remain
separate. Corpus 563 was excluded because it is held out, not used
as a tuning target. `numeric-pair-final-validation.json` records this
milestone; full promotion envelopes and corpus outcomes remain unclaimed.

Segmented-suffix Count now recognizes finite ASCII openers, an optional
marker, identical positive unlimited digit runs separated by a disjoint
ASCII unit, and an optional disjoint release field/numeric tail at absolute
End. It tries base-only first (the release delimiter can also be an opener),
then release suffixes with and without a numeric tail. Maximal reverse runs
reuse the scalar/SIMD scanner. Captures and lazy repetition are supported;
atomic wrappers, bounds, unequal classes and overlapping boundaries remain
excluded. Short/non-ASCII tails and nonuniform tail probes retain reverse
Count; the probes dispatch only and cannot reject a match.

Training index 5447's 4 KiB numeric/release runs change from
53,426/53,456 to 12,321/14,330 instructions; its ASCII neighbor changes from
57,845/57,877 to 12,643/14,652. All 112 targets pass the unchanged 5% gate:
eight improve, 49 are identical and 55 increase within the gate, maximum
ratio 1.011174. Of 2,030 preceding controls, 1,925 retain byte-identical
executables; 105 were freshly measured at the original pathname, maximum
ratio 1.014286. Eight public matchers add 39,128 cases; accumulated bounded
parity is 637,325. The failed dense-segment candidate remains separate.
`version-suffix-final-validation.json` records this scoped milestone; full
promotion envelopes and refreshed corpus outcomes remain unclaimed.

Anchored keyword-field Count now recognizes absolute Beginning, a nullable
leading class disjoint from finite keyword starts, a single separator,
a positive unlimited greedy/lazy body and an ASCII delimiter followed by
a positive unlimited terminal run, with no following assertion/token.
It validates the first body scalar, finds the maximal body boundary
(`scan_to` for an ASCII excluded scalar), and searches delimiters backward
with `last_byte_from`. One terminal scalar proves existence; Count need not
publish the greedy span. Captures/lazy bodies are supported; bounded,
nullable, atomic-body, overlapping-start and multiline shapes remain
excluded.

Training index 12108's 4 KiB long-body/dense-delimiter Count changes from
1,983,763/8,333,070 to 728/1,208 instructions; missing-terminal fields
change from 1,982,951 to 1,275. All 112 targets pass the unchanged 5% gate:
85 improve, 27 are identical and none regress. All 2,142 preceding cells
retain byte-identical executables. Seven public matchers add 33,733 cases;
accumulated bounded parity is 671,058. The rejected forward scanner remains
separate. `stack-trace-final-validation.json` records the scoped milestone;
full promotion envelopes and refreshed corpus outcomes remain unclaimed.

Anchored Count now reuses the existing absolute-end terminal proof after
its cheap prefix/required checks. Training index 12095's nullable decimal
field/whitespace tail proves that an invalid final ASCII byte cannot match;
the helper rejects it without entering CPS. Non-ASCII tails, byte/RTL mode,
disabled heuristics, nonabsolute ends and existing suffix guards retain the
existing exclusions. No new grammar recognizer or public API was added.

Training 4 KiB invalid-terminal cost changes from 387,069,128 to 65
instructions; the ASCII neighbor changes from 12,374,177 to 70.
All 112 targets pass the unchanged 5% gate: 14 improve, 30 are identical,
68 increase within the gate, maximum ratio 1.020834. Valid training cells
add 11 instructions and retain their parsing cost. All 2,254 preceding
cells retain byte-identical executables. Five public matchers add 23,945
cases; accumulated bounded parity is 695,003. An earlier guard ordering
failed cheap cells and remains separate.
`color-fields-final-validation.json` records the scoped terminal-rejection
milestone; positive-field optimization, full promotion envelopes and
refreshed corpus outcomes remain open.

The positive decimal-field route now has a structural, linear Count
validator for two to eight disjoint fields, optional decimal points,
markers and a final optional field. It merges adjacent digit runs only
when their scalar minimum and atomicity permit it; captures and other
public operations retain their existing matchers. Existing cheap guards
and the terminal proof precede short scalar/long ASCII `RangeScanner`
validation, with scalar classification at Unicode boundaries.

All 112 targets improve over the retained terminal-proof baseline
(maximum ratio 0.989916, unchanged 5% gate). Training 4 KiB long digits
change from 57,965 to 3,542 instructions, optional tails from 58,113 to
3,826, ASCII leading whitespace from 67,177 to 4,469 and Unicode leading
whitespace from 229,241 to 224,908. All 2,366 preceding cells pass:
2,254 retain executable identity and 112 are freshly measured.
Three additional public matchers contribute 14,493 cases, bringing
accumulated bounded parity to 709,496. Earlier failing scanner candidates
remain separate. `decimal-positive-final-validation.json` records this
milestone and final recompilation identity across 2,478 cells; full
promotion envelopes and refreshed corpus outcomes remain unclaimed.

Anchored separated fields now have a private structural Count validator:
an ASCII literal, two positive header classes and two to eight equal,
positive body runs excluding one ASCII scalar. The header uses class-phase
existence, or a proven subset shortcut with a two-scalar minimum and
final-scalar membership. Bodies use earliest separators after mandatory
scalars rather than materializing greedy spans. Atomic wrappers, bounds,
nullable runs, incompatible boundaries and mode/backend opt-outs remain
excluded; other public operations retain their matchers.

Training index 12848's 4 KiB long header changes from 62,918,918 to 8,752
instructions; ASCII/Unicode body positives change from
2,060,550/3,171,507 to 2,326/4,300 and dense separators from 8,467,044 to
1,814. All 112 targets pass the unchanged 5% gate: 110 improve, two
increase within the gate, maximum ratio 1.019099. All 2,478 preceding
cells retain executable identity. Seven public matchers add 230,405
cases; accumulated bounded parity is 939,901.
`anchored-colon-fields-final-validation.json` records this milestone and
final recompilation identity across 2,590 cells. Failed scanner candidates
remain separate; full promotion envelopes and refreshed corpus outcomes
remain unclaimed.

Anchored dotted identifier assignments now have a structural, deterministic
Count validator: equal positive word classes, equal nullable spacing,
distinct disjoint ASCII assignment/segment bytes and at least one nonempty
repeated segment under absolute anchors. Atomic individual runs are safe
at these disjoint boundaries; atomic wrappers and incompatible bounds,
classes, anchors or mode/backend options retain their existing routes.
ASCII inputs use compact generated range predicates; non-ASCII inputs use
scalar classification with long ASCII-run `RangeScanner` support.

Training index 15532's 4 KiB long headers/fields change from
60,021,397/58,763,412 to 55,406/67,181 instructions; dense segments change
from 118,867,446 to 161,708. ASCII/Unicode trailing whitespace changes
from 2,268,608/5,272,499 to 38,016/225,952. All 112 targets pass the
unchanged 5% gate: 111 improve, one increases within the gate, maximum
ratio 1.014623. All 2,590 preceding controls retain executable identity.
Six public matchers add 169,548 cases, bringing accumulated bounded parity
to 1,109,449. `dotted-assignment-final-validation.json` records this
milestone and final recompilation identity across 2,702 cells; rejected
candidates remain separate and full promotion envelopes/refreshed corpus
outcomes remain unclaimed.

Anchored signed decimals with optional finite unit suffixes now have a
structural Count validator. It proves mergeable nullable leading digits,
a scalar-positive fractional/final run, disjoint spacing and exact finite
unit literals under absolute anchors. Capture-only peeling excludes atomic
wrappers and ambiguous atomic suffixes; existing finite literal expansion
handles optional spelling components. Class scans use compact ASCII ranges,
scalar Unicode decoding and existing long-run `RangeScanner` support;
single-ASCII-member classes also consume equal 16-byte slices safely.

Training index 8826's 4 KiB long digits/fractions change from
17,608,066/7,754,366 to 3,821/3,887 instructions; no-unit inputs from
17,603,934 to 3,775 and ASCII/Unicode-digit spacing positives from
3,023,480/3,028,053 to 2,570/2,607. All 112 targets improve under the
unchanged 5% gate, maximum ratio 0.828125; all 2,702 preceding controls
retain executable identity. Six public matchers add 141,498 cases,
bringing accumulated bounded parity to 1,250,947.
`decimal-unit-final-validation.json` records this milestone and final
recompilation identity across 2,814 cells. Rejected candidates remain
separate; full promotion envelopes and refreshed corpus outcomes remain
unclaimed.

Anchored finite keywords ending in a word boundary now use a structural
Count validator when their first scalars cannot belong to the nullable
leading class. It scans one prefix stop, checks exact keyword candidates
and reuses the existing dialect-specific boundary helpers. Shared keyword
prefixes, Unicode combining marks and join controls preserve their
semantics; bounded/overlapping prefixes, atomic ambiguous wrappers and
unsupported anchors/options retain their existing routes.

All 112 targets improve under the unchanged 5% gate, maximum ratio
0.999991. Training index 16559's 4 KiB ASCII/Unicode-leading positives
change from 1,284,793/1,453,401 to 616,314/842,053 instructions, and an
irrelevant trailing input after a successful keyword changes from
608,920 to 261. Existing required guards still dominate whitespace-only
inputs. All 2,814 preceding controls retain executable identity. Seven
public matchers add 132,300 cases, bringing accumulated bounded parity
to 1,383,247. `keyword-boundary-final-validation.json` records this
milestone and final recompilation identity across 2,926 cells; full
promotion envelopes and refreshed corpus outcomes remain unclaimed.

The next scoped milestone removes the redundant required-presence guard
only from this independently complete keyword Count validator; minimum
length and anchored first-character guards remain. All 112 targets
improve against the preceding keyword baseline under the unchanged 5%
gate, maximum ratio 0.940200. Training index 16559's length-4096
whitespace-only/ASCII-positive costs change from 611,437/616,314 to
3,856/4,040 instructions, and Unicode positives from 842,053 to 225,560.
The ASCII neighbor's whitespace-only/positive costs change from
383,612/386,107 to 3,612/3,718. All 2,926 preceding controls pass:
2,814 whole executables are identical and 112 affected cells are
freshly measured. Accumulated bounded public parity remains 1,383,247
after replay. `keyword-guard-final-validation.json` retains the evidence
and final formatted recompilation identity across 3,038 cells; neither
full promotion nor refreshed corpus outcomes are claimed.

The related anchored finite-keyword/single-tail Count validator now
removes its redundant required-presence guard and accelerates ASCII
prefixes with safe equal 32-byte chunks and existing `RangeScanner`
support. Admission, Unicode classification, exact keywords, tail-unit
checks and other operations remain unchanged. Scanner-only and 16-byte
chunk candidates fail whitespace-only gates and remain separate.

The retained candidate passes all 112 targets under the unchanged 5%
gate: 72 improve, 18 are identical and 22 regress within the gate,
maximum ratio 1.035715. Training index 12109's length-4096
whitespace-only/ASCII-positive costs change from 2,736/60,153 to
1,890/1,915 instructions; Unicode positives from 211,774 to 204,928.
The ASCII neighbor's whitespace-only/positive costs change from
2,735/56,052 to 1,882/1,907. All 3,038 preceding controls pass:
2,926 whole executables are identical and 112 affected cells are
freshly measured. Eight public matchers add 191,528 cases, bringing
accumulated bounded parity to 1,574,775.
`keyword-tail-final-validation.json` retains this milestone and final
formatted executable identity across 3,150 cells; full promotion
envelopes and refreshed corpus outcomes remain unclaimed.

Captured anchored headed segments now have a private Count-only
validator: optional exact leading separator, ASCII class head, nullable
class tail and repeated identical headed segments. Separators must be
excluded from both classes, proving unique boundaries. Capture-only
flattening preserves surviving atomic-wrapper exclusions; bounded,
overlapping, mismatched and unsupported-anchor forms keep their
existing routes. Other public operations are unchanged.

The wide-mask candidate fails five dense ASCII-neighbor cells and
remains separate. Compact ASCII range predicates pass all 112 targets
under the unchanged 5% gate, all improving, maximum ratio 0.980393.
Training index 6971's length-4096 long-tail/optional-leading costs
change from 59,635,227/59,709,247 to 90,214/90,202 instructions, dense
segments from 30,156,020 to 65,702 and Unicode positives from
70,915,610 to 192,600. The ASCII neighbor's long-tail/dense costs
change from 94,362/59,602 to 36,942/41,078. Cheap minimum-length,
first-character and terminal rejection guards remain.

All 3,150 preceding controls retain executable identity. Eight public
matchers add 188,648 cases, bringing accumulated bounded parity to
1,763,423. `headed-segments-final-validation.json` retains this
milestone and final formatted executable identity across 3,262 cells;
full promotion envelopes and refreshed corpus outcomes remain unclaimed.

Anchored path fields now have a private Count-only validator for two
to eight identical positive class fields with disjoint ASCII separators,
a positive excluded-delimiter filename prefix with finite exact ASCII
endings and a positive terminal body at absolute End. Unique field
and filename splits avoid greedy retries; capture-producing operations
are unchanged. Atomic optional single-scalar endings expand only when
their following exact literal or final delimiter proves disjointness.
Bounded, overlapping, mismatched, nullable/atomic filename and
unsupported-anchor forms retain existing routes.

The first candidate was not admitted and its identical executables
do not count as an optimization. The admitted candidate improves all
112 targets under the unchanged 5% gate, maximum ratio 0.883566.
Training index 9636's length-4096 first-field positive changes from
59,055,335 to 78,112 instructions, filename/body positives from
1,813,735/2,323,391 to 766/763 and Unicode positives from 70,241,955
to 205,088. The ASCII neighbor's first-field positive changes from
1,607,984 to 49,401 and filename/body positives from
1,702,192/2,211,848 to 733/730.

All 3,262 preceding controls retain executable identity. Eight public
matchers add 188,648 cases, bringing accumulated bounded parity to
1,952,071. `anchored-path-fields-final-validation.json` retains this
milestone and final formatted executable identity across 3,374 cells;
full promotion envelopes and refreshed corpus outcomes remain unclaimed.

The next scoped path-field milestone adds helper-local dispatch to a
separate vector first-field matcher for inputs of at least 256 bytes
starting with two equal ASCII bytes. Existing `RangeScanner` support
stops at Unicode for scalar continuation; other inputs retain the
scalar walk. Public Count guards, field minima, filename endings and
terminal validation remain unchanged. Proven ASCII-only classes reject
high bytes without decoding impossible members.

Four preceding candidates fail unchanged gates and remain separate.
An intermediate passes instruction gates but fails one-byte public
parity due to indexing before its length check; it remains unretained.
The retained length-first dispatch passes all 112 targets: 14 improve,
41 are identical and 57 regress within 5%, maximum ratio 1.025736.
Training index 9636's length-4096 first-field cost changes from 78,112
to 4,000 instructions and the ASCII neighbor from 49,401 to 3,082.
Training filename/body costs change from 766/763 to 773/770; the ASCII
neighbor from 733/730 to 736/733. This only claims vector scanning of the first
field. All 3,374 preceding controls pass: 3,262 whole executables are
identical and 112 affected cells are freshly measured. Another 416
public cases bring accumulated bounded parity to 1,952,487.
`path-field-scan-final-validation.json` retains the evidence and final
formatted executable identity across 3,486 cells; full promotion and
refreshed corpus outcomes remain unclaimed.

The next scoped milestone adds a private Count-only anchored identifier-list
validator for TRAIN index 15030 and ASCII neighbor 150300. Identical ASCII
heads, identical unbounded tail/spacing runs and excluded distinct ASCII
delimiters prove unique boundaries. Opening and closing delimiters remain
independently optional; trailing whitespace requires the closing delimiter
or a separator followed by another identifier. Public guards and all
capture-producing operations remain unchanged. Capture-only flattening
does not erase atomic-wrapper exclusions.

All 112 targets improve under the unchanged 5% gate, maximum ratio 0.980393.
Training length-4096 long identifiers change from 61,819,285 to 90,213
instructions, leading/trailing whitespace from 2,077,824/3,121,775 to
49,312/49,302, dense identifiers from 41,940,001 to 150,361 and Unicode
positives from 73,468,242 to 192,598. The ASCII neighbor's long identifiers
change from 3,586,412 to 36,957. Cheap empty/first-character/terminal rejects
improve from 17/34/51 to 16/33/50 in both families.

All 3,486 preceding controls retain whole-executable identity. Four
admissions, eleven exclusions and option/backend opt-outs pass standalone
structural assertions, including exact selected `LinearBytes` complexity.
Eight public matchers add 189,128 cases, bringing accumulated bounded parity
to 2,141,615. `identifier-list-final-validation.json` retains the evidence
and final formatted executable identity across 3,598 cells; full promotion
and refreshed corpus outcomes remain unclaimed.

Identifier-list Count now dispatches inside its matcher to a separate vector
variant only when input length is at least 256 bytes and the second and third
bytes are equal ASCII bytes. Length is checked before indexing; dense short
identifiers retain the scalar matcher. Shared emitter logic preserves all
delimiter, identifier and spacing semantics. Existing `RangeScanner`
support prescans eligible tail/spacing runs and stops at non-ASCII input for
scalar continuation, without claiming repeated vector resumption after
Unicode.

Against the retained direct validator, all 112 targets pass the unchanged
5% gate: 24 improve, 42 are identical and 46 regress within the gate,
maximum ratio 1.021506. Training length-4096 long-identifier/leading-space/
trailing-space costs change from 90,213/49,312/49,302 to 3,700/2,866/4,325;
the ASCII neighbor changes from 36,957/41,099/41,093 to 2,921/2,788/3,473.
Dense identifier costs increase by five instructions in both families;
Unicode costs increase by three. Cheap rejects remain 16/33/50.

All 3,598 preceding cells pass: 3,486 whole executables are identical and
112 affected identifier-list cells are freshly measured. Another 832
transition cases bring accumulated bounded public parity to 2,142,447.
`identifier-scan-final-validation.json` retains the evidence and final
formatted executable identity across 3,710 cells; full promotion and
refreshed corpus outcomes remain unclaimed.

Anchored prefix-gap-marker Count now has a private validator for TRAIN
index 12635 and neighbor 126350. Existing finite literal expansion proves
exact ASCII prefix spellings, including disjoint optional atomic
components. A nullable backtrackable excluded-character gap, exact marker
and nullable terminal run at unanchored end reduce Count to prefix
verification plus a marker search before the first gap blocker. Terminal
span traversal is unnecessary for existence; Find and captures remain
unchanged.

An initial candidate accelerated only the neighbor and remains unretained.
TRAIN lost its independently selected Count at a chained primary fallback:
the specialized-primary branch did not forward its general Count
descriptor outward. The retained handoff fix preserves the portable Count
body through that fallback without changing primary matching semantics.

All 112 targets improve under the unchanged 5% gate, maximum ratio 0.827587.
Training length-4096 long gaps change from 1,702,350 to 3,390 instructions,
absent markers from 1,698,350 to 3,342, long tails from 3,217,081 to 1,596
and Unicode positives from 2,809,172 to 7,913. Empty/first-character
rejects change from 1,336/3,178 to 16/26; the neighbor improves from
21/29 to 16/24.

All 3,710 preceding controls retain whole-executable identity. Three
admissions, nine exclusions and option/backend opt-outs pass standalone
proof, including exact selected `LinearBytes`. Eight public matchers add
189,032 cases, bringing accumulated bounded parity to 2,331,479.
`url-blob-final-validation.json` retains the evidence and final formatted
executable identity across 3,822 cells; full promotion and refreshed corpus
outcomes remain unclaimed.

Prefix-gap-marker Count now accepts a marker immediately after the verified
prefix before initializing its scanner or traversing a nullable terminal
tail. Structural admission proves this empty-gap case cannot contain the
excluded blocker. Other cases retain the blocker-first bounded search,
preserving early rejection ahead of long invalid tails.

A preceding marker-first candidate failed four short blocked-marker cells,
maximum ratio 1.123868, and remains unretained. The immediate-marker path
passes all 112 targets against the retained validator: 32 improve, 28 are
identical and 52 regress within the unchanged 5% gate, maximum ratio
1.008057. Training length-4096 long-tail/dense-marker costs change from
1,596 to 91 instructions; the neighbor changes from 1,597 to 90. Fallback
cases add eight instructions for long ASCII gaps and five for Unicode;
cheap rejects remain 16/26 and 16/24.

All 3,822 preceding cells pass: 3,710 whole executables are identical and
112 affected URL cells are freshly measured. Another 832 public cases
bring accumulated bounded parity to 2,332,311.
`url-early-final-validation.json` retains the evidence and final formatted
executable identity across 3,934 cells; full promotion and refreshed corpus
outcomes remain unclaimed.

The historical broad envelopes have now been freshly remeasured on this
retained tree. The recovered September promotion manifest's eight TSVs
and three archived binaries pass their recorded hashes. Archived and
current binaries use the original compiler/Valgrind/fat-LTO profile and
are freshly replayed at the same executable pathname per group.
`promotion-refresh-protected/summary.json` records all 1,992 cells passing
the unchanged 5% gate: 366 improve, 1,585 are identical and 41 increase,
maximum ratio 1.004303. Scalar 392 and composition 48 are included;
the remaining 1,552 Count cells include reference arms.

The pre-guard fresh six-suite head-to-head score is 302/303, recorded in
`promotion-refresh-303/summary.json`; `instruction_baseline.json` is
unchanged. All 154 regime-matrix cells win, including the former
`capture/long-late` loss. Stress `credential-alternation` remains the
sole loss, at 710,551 versus 645,617 instructions. These fresh protected
results do not certify 303-cell dominance, a current-corpus loss total
or held-out calibration.

The retained reverse-inner fixed-set scanner now checks each hit's seed
byte before testing a literal whose chosen seed differs. The guard is
emitted only for the existing four-to-eight-seed fixed scanner; branch
verification, collision retries and backward prefix walking are unchanged.
All 84 exact-length targets pass the unchanged 5% gate: 52 improve,
29 are identical and three increase, maximum ratio 1.000980. At length
16,384, near misses change from 180,708 to 157,809 instructions and
dense seed noise from 2,868,325 to 1,826,218.

The fresh candidate score is 303/303, recorded in
`credential-seed-303/summary.json`; credential alternation uses 618,982
versus 645,578 instructions. The protected envelope was freshly replayed
again at matched paths: all 1,992 cells pass, with 346 improvements,
1,601 ties and 45 increases, maximum ratio 1.002255. All 3,934 prior
scoped executables are byte-identical. Another 132,944 public-operation
cases cover spans, captures, seed collisions and UTF-8/block boundaries,
bringing accumulated bounded parity to 2,465,255.
`credential-seed-final-validation.json` retains hashed evidence and source
snapshots. The stored instruction baseline is unchanged; a current corpus
refresh and held-out calibration remain outstanding.

The seed-guard tree has since completed the fresh 16,728-expression
Rust-only sweep: 15,307 accepted comparisons, 1,421 not-applicable
expressions, 15,303 fully measured cases and four runtime timeouts, with
no answer mismatches or runtime/shard process failures. Across 13 Count
regimes, the complete matched inventory has 198,939 pairs and 29,735
wall-clock losing pairs across 8,730 expressions. Partial results from
timed-out indexes 955, 1022, 3504 and 15712 are excluded. These timings
use a 2 ms repetition budget and are triage, not instruction verdicts
or evidence of improvement over a differently measured historical sweep.

The fresh AST/HIR union preserves 3,033 training, 8,888 quarantine,
3,848 source-selected holdout, 931 parse-failure and 28 semantic-failure
expressions. The exposed source split is not sealed.
`credential-seed-current-corpus-validation.json` retains measured-source
provenance and complete output hashes, including the separate
`current-loss-cases.tsv`. Neither `expressions.json` nor the historical
repository loss fixture was overwritten. Deterministic training-loss
attribution and reviewed failure classifications remain outstanding.

The first fresh training Count candidate restores the existing end-literal
rejection guard ahead of required-literal scans in the shared-span lowering.
Index 15119 previously scanned every `a` while looking for `adamw|muon`,
even though the fixed end suffix could reject the whole input first.
The immutable, same-path, cold public Count comparison across all 13
regimes passes the unchanged 5% gate; the 65,536-byte `a-run` changes
from 6,228,239 to 412 empty-subtracted instructions.
The separate named-region comparison has 98 exact-length cells covering
positives, Unicode, suffix-only and late failures: 71 improve and 27
increase, maximum ratio 1.010636. Guard-passing failures still require
the original verification; this is a necessary-condition rejection, not
a replacement matcher. Bounded public parity adds 17,351 string/byte
screens, and all 3,934 preceding scoped control executables remain
byte-identical. Evidence is in `fresh-shared-end-guard/summary.json`,
`shared-end-guard-targets/summary.json`,
`shared-end-guard-parity.stdout`, and `shared-end-guard-final-controls.json`.
This candidate postdates the completed corpus snapshot; the full corpus
has not been remeasured for it.
The fresh six-suite historical comparison preserves all 303 strict wins,
with no ties or losses, in `shared-end-guard-303/summary.json`; the stored
instruction baseline remains unchanged.
The fresh protected replay also passes all 1,992 cells: 347 improve,
1,597 tie and 48 increase, maximum ratio 1.001894, below the unchanged
5% per-cell gate. `shared-end-guard-final-validation.json` retains the
candidate source snapshots and hashed scoped, historical and protected
evidence. Accumulated bounded campaign parity is now 2,482,606 screens.

The next training candidate wires the existing absolute-end terminal-class
proof into eager-DFA span search, including the forced DFA route. The
density-ranked class probe alone declines index 5515; the necessary
terminal proof instead rejects a mismatching ASCII final byte before
the table walk, while non-ASCII terminals retain full verification.
The cold Count 13-regime comparison in
`fresh-dfa-end-terminal/summary.json` passes the unchanged 5% gate:
the 65,536-byte `a-run` changes from 1,114,553 to 435 instructions.
The guard-passing `zero-run` still performs verification (139,725 to
139,740). Bounded parity passes 21,115 string/byte screens; all 3,934
prior scoped executables are byte-identical. The exact-length target,
protected and historical gates remain pending. The candidate is not
yet retained and does not remeasure the completed corpus snapshot.
The initial 112-cell named-region target gate subsequently rejected six
tiny guard-passing cells: one-byte inputs changed from 65 to 81
instructions and seven-byte inputs from 173 to 183. The broad runs were
stopped. The revised candidate puts the pattern-derived minimum-length
rejection before the terminal check; no gate threshold was relaxed,
and the revision requires new measurements.
That revision passes all 136 named-region cells, including the
42/43/44-byte minimum-width boundary: every cell improves, maximum
ratio 0.986555. Tiny digit-filled inputs now use 21 instructions
instead of 65 or 173. Its cold Count 13-regime comparison passes,
with the 65,536-byte `a-run` changing from 1,114,553 to 427.
The original verifier remains for guard-passing inputs. The revised
public parity again passes 21,115 screens and all 3,934 controls are
byte-identical. Evidence is in `dfa-terminal-min-targets/summary.json`,
`dfa-terminal-min-boundary/summary.json` and
`fresh-dfa-terminal-min/summary.json`; restarted protected and
historical gates remain pending.
The corrected candidate's fresh historical comparison subsequently
preserves 303/303 strict wins, with no ties or losses, in
`dfa-terminal-min-303/summary.json`. Its protected promotion replay
is still pending; the stored instruction baseline is unchanged.
The corrected terminal guard is now retained after its protected
replay passes all 1,992 cells (347 improvements, 1,600 ties, 45 increases;
maximum ratio 1.003069 under the unchanged 5% gate).
`dfa-terminal-min-final-validation.json` preserves corrected source,
rejected predecessor evidence and the scoped and promotion results.
Accumulated bounded parity is 2,503,721 screens. The Unicode NFA
training timeout, reviewed failure classification and calibration
remain open; the full corpus snapshot still predates these changes.

The next training candidate factors adjacent identical UTF-8 byte prefixes
in wide Thompson character classes (more than 128 scalar ranges).
Small classes and byte mode retain existing lowering; branch order and
continuations remain unchanged, including reverse byte encodings.
The 36-cell named-region before/after envelope passes the unchanged
5% gate with 23 improvements and 13 ties. Training 1022's 256-byte
ASCII case changes from 11,227,729 to 729,451 instructions; its Unicode
case changes from 5,553,735 to 484,192. This is a floor constant-factor
improvement, not proof of reference dominance or full timeout resolution.
Bounded public parity passes 51,872 screens. Nineteen sampled Unicode-word
membership differences are independently reproduced in the immutable
pre-candidate matcher; reference comparisons exclude those scalars,
while candidate Count is checked against Regexity's existing membership.
Evidence is in `unicode-prefix-targets/summary.json`,
`unicode-prefix-parity-v3.stdout`, `unicode-prefix-parity-v3.stderr`
and `unicode-prefix-baseline-check-v2.stdout`.
The preceding-control, protected and historical gates are pending;
this candidate is not yet retained.
Its fresh historical comparison now preserves 303/303 strict wins,
with no ties or losses, in `unicode-prefix-303/summary.json`.
All 3,934 preceding controls pass: 3,687 remain byte-identical and
247 were freshly measured. The protected promotion replay is pending.
The protected replay subsequently rejects the Unicode-prefix candidate:
four selected assignment cells regress by 15.94–69.53 times, despite
the target gains and historical wins. Immutable `--plans --floor`
reports show the primary CPS-to-NFA boundary moving from 4,096 to 256
bytes as the factored program shrinks; the existing boundary assertion
fails for the candidate. Its builder change and candidate-only tests
were removed, restoring retained production behavior. Rejected source,
measurements and route reports are preserved in
`unicode-prefix-rejected-validation.json`. The 5% gate is unchanged,
and the candidate's parity does not increase the retained campaign total.

The emission-only replacement keeps the original planning program and
state bound, sharing exclusively owned byte prefixes in a cloned final
Pike program instead. Incoming-edge accounting includes zero-progress
and capture-replay exits. Its 36 target cells pass the unchanged gate:
23 improve and 13 tie; 256-byte ASCII Count changes from 11,227,729 to
838,129 instructions. The assignment boundary stays at 4,096 bytes,
and all eight sparse/dense short/long-band controls pass. All 3,934
preceding controls remain byte-identical. Unicode reference parity
passes 51,872 bounded screens with the same established version-table
exclusions. Another 384 nullable-loop screens match unoptimized
emission exactly, including 263 pre-existing reference capture
differences; they do not establish new reference conformance.
Training index 1022 now completes all original regimes under the
unchanged two-second screening budget, including 65,536 ASCII bytes.
Cold empty-subtracted Count on that full-length ASCII case uses
157,185,529 instructions against the reference's 3,065,015. Ten of
13 regimes still exceed the reference by more than 5%; the cold report
is deficit attribution, not a promotion gate or a corpus refresh.
The emission-only candidate is now retained: fresh historical comparison
preserves 303/303 strict wins, and all 1,992 protected cells pass the
unchanged 5% gate. Of those cells, 350 improve, 1,601 tie and 41 increase;
the maximum ratio is 1.005873. Final source and evidence are preserved in
`unicode-emission-owned-final-validation.json`. Reference-parity campaign
evidence reaches 2,555,593 screens, with the 384 existing-behavior screens
tracked separately. Instruction dominance, a current-source corpus sweep,
reviewed failure classification and calibration remain unresolved.

The next candidate byte-indexes wide, ordinary byte-only splits at
final table emission without changing planner bounds. Ordered target
lists preserve overlapping-range priority; forward, tagged/replay and
reverse walks support the encoding. Generated tables explicitly require
the matching runtime opcode capability. Initial stale-library target
measurements are invalid and recorded separately in
`unicode-byte-index-stale-runtime.json`.
The capability-checked `unicode-byte-index-v2` target envelope passes
all 36 cells: 23 improve and 13 tie. At 256 bytes, ASCII Count changes
from 838,129 to 415,319 instructions, Unicode from 593,003 to 375,368,
and assignment text from 3,032,929 to 2,794,363. The 4,096-byte assignment
boundary remains unchanged and all eight boundary controls pass.
Sparse long-band work improves by about 38%, while dense long-band
work increases by at most 1.32%, within the unchanged 5% gate.
Full promotion gates remain pending; this candidate is not retained.
Fresh cold Count at 65,536 ASCII bytes uses 49,966,721 instructions,
down from the preceding retained 157,185,529, but still 16.30 times
the reference's 3,065,001. Ten of 13 regimes retain reference deficits.
This report is single-case attribution, not a corpus refresh.
Capability-checked bounded Unicode parity passes 51,872 screens,
769 explicit indexed-opcode forward/capture/reverse screens pass,
and 384 nullable-loop screens preserve existing capture behavior.
The complete preceding-control gate rejects v2: 104 of 3,934 cells,
in `end-count` and `end-assertion`, exceed 5%, with maximum ratio
1.065286. Protected and historical wins do not override this failure;
`unicode-byte-index-v2-rejected-validation.json` records the rejection.
The v3 correction selects separately specialized indexed runtime kernels
from emitted wrappers, keeping ordinary opcode dispatch unchanged.
Thirty representative legacy controls, 51,872 bounded Unicode screens,
and 769 explicit indexed-runtime screens pass. Its full promotion
gates remain pending; neither indexed candidate is retained yet.
The v3 target envelope passes all 36 cells, with 23 improvements and
13 ties. Its 256-byte ASCII Count uses 414,543 instructions versus
838,129 for the preceding retained version; Unicode uses 374,180
versus 593,003. All eight assignment boundary controls pass, including
exact short-band ties. Training screening completes all 13 regimes.
Cold Count at 65,536 ASCII bytes uses 50,228,828 instructions versus
3,065,137 for the reference; ten regimes still have reference deficits.
Full v3 promotion remains pending.
V3 is now retained: all 3,934 preceding controls pass (280 byte-identical,
3,654 freshly measured; maximum ratio 1.009936), and fresh historical
comparison preserves 303/303 strict wins. All 1,992 protected cells pass:
343 improve, 1,603 tie and 46 increase, maximum ratio 1.002814.
The 5% gate is unchanged. Final source and evidence are preserved in
`unicode-byte-index-v3-final-validation.json`, including v2's rejection.
Reference-parity campaign evidence reaches 2,607,465 screens, with
indexed-runtime and baseline-preservation screens tracked separately.
Reference dominance, a current-source corpus sweep, reviewed failure
classification and calibration remain open.

The `unicode-live-tables` candidate compacts unreachable states only in
final Pike tables. Planning bounds and direct-walk thresholds remain
unchanged; static closure tables keep their original IDs. Ordinary edges,
zero-progress exits and capture-replay exits are all remapped, retaining
split priority. The training1022 table shrinks from 27,400 to 13,728 states.
All 36 target cells pass: 23 improve and 13 tie. At 256 bytes, ASCII Count
changes from 414,543 to 305,993 instructions and Unicode from 374,180 to
265,497. All eight assignment controls pass with an unchanged 4,096-byte
boundary, and all 3,934 preceding controls are byte-identical. Bounded
Unicode reference parity passes 51,872 screens; 769 indexed-runtime screens
pass and 384 nullable-loop screens preserve existing capture behavior.
The original training screen completes all 13 regimes. Cold Count at
65,536 ASCII bytes still uses 50,119,715 instructions versus 3,065,015 for
the reference, with ten reference-deficit regimes. Final-table compaction
is now retained: historical comparison preserves 303/303 strict wins, and
all 1,992 protected cells pass the unchanged 5% gate. Of those cells, 348
improve, 1,603 tie and 41 increase; the maximum ratio is 1.001660.
All 3,934 preceding controls remain whole-executable-identical to v3.
`unicode-live-tables-final-validation.json` preserves final source, immutable
binaries and exact gate reports. Reference-parity campaign evidence reaches
2,659,337 screens, with indexed-runtime and baseline-preservation screens
kept separate. This is not a current-source corpus refresh or a calibration
result; full-length reference dominance remains unresolved.

The `unicode-absent-alternative-v3` Count candidate recognizes greedy
minimum-one unbounded choices with a scalar-class branch and a mandatory
ASCII byte shared by every other branch. If that byte is absent, the existing
class-run counter is exact; otherwise the original guarded span counter
is unchanged. Primary and capture behavior, minimum-length rejection and
conservative Count restart metadata remain intact. A forced-only v2 proof
did not wire the automatic portable-span guard; the actual-route check
caught this before promotion. Corrected v3 passes all 36 target cells:
11 improve, 13 tie and 12 increase within the unchanged 5% gate. At 256
bytes, ASCII Count changes from 305,993 to 3,546 instructions and Unicode
from 265,497 to 5,368. Present-marker target cells add 28 instructions.
Bounded parity passes 51,872 Unicode screens with unchanged version-table
exclusions and 5,220 new Count/span/all-capture screens. Cold Count on
65,536 ASCII bytes uses 935,984 instructions versus 3,065,001 for the
reference. Two of the 13 original regimes retain reference deficits:
pattern text and assignment-containing ASCII prose. Full promotion remains
pending; this is not a current-source corpus sweep, a calibrated equation
or an unconditional linearity claim.
The guarded shortcut is now retained. Historical comparison preserves
303/303 strict wins, and all 3,934 preceding controls are
whole-executable-identical to final-table compaction. All eight assignment
boundary controls are instruction-identical, with the 4,096-byte threshold
unchanged. All 1,992 protected cells pass: 348 improve, 1,607 tie and
37 increase; the maximum ratio is 1.002518 under the unchanged 5% gate.
`unicode-absent-alternative-v3-final-validation.json` preserves final source,
immutable measurements and exact gate reports. Reference-parity campaign
evidence reaches 2,716,429 screens, with indexed-runtime and nullable
baseline evidence kept separate. All 13 regimes still complete within the
original screening budget. Remaining assignment-containing ASCII prose
uses 219,340,810 Count instructions against 1,844,987 for the reference;
86.39% of its gross profile is `memset`, pointing to repeated per-match
visited-array initialization. Corpus refresh, reviewed failure
classification and calibration remain open.

The retained `unicode-span-workspace-v4` reuses visited stamps and
thread-vector capacities across searches within one indexed Count call.
Allocation remains lazy and follows the existing preparation guards.
Ordinary span/capture/reverse walkers, legacy counters and banded dispatch
remain unchanged in scope. The workspace clears residual threads and handles
stamp rollover. Inlined v2 passed bounded parity and target/boundary checks
but regressed cold space/newline rejection by about 5.87%, failing the
unchanged gate. Out-of-line v3 instead added 51 instructions to four tiny
forced-NFA `floor-separator` no-match cells (background/Unicode at 256/257
bytes, baselines 147/157). Both versions are rejected. V4 prepares the first
search inline before entering the private walker, consuming its candidate
once and preserving subsequent preparation callbacks. Those four cells now
add five instructions, passing the unchanged 5% gate.

V4 improves all 36 targets, passes all 13 incremental cold cells, and keeps
all eight assignment-boundary costs identical with the 4,096 threshold.
Cold ASCII prose changes from 219,340,810 to 14,905,524 instructions;
pattern text changes from 298,991 to 71,135. All 3,934 scoped cells pass:
181 improve, 3,687 tie and 66 increase. Of these, 280 retain baseline-identical
executables, 3,474 reuse v3 measurements only after complete executable-hash
equality, and 180 are freshly measured. All 1,992 protected cells pass:
357 improve, 1,583 tie and 52 increase, maximum ratio 1.034014. Archived
measurement reuse also requires the exact binary/path/argument/region
identity. Historical comparison preserves 303/303 strict wins.
Bounded Unicode/guarded reference screens (51,872/5,220), indexed parity
(769), nullable baseline preservation (384), workspace behavior (10,976),
and first-search preparation (3) pass. The same 19 Unicode-version exclusions
remain. Reference-parity campaign evidence reaches 2,773,521 screens.
`unicode-span-workspace-v4-final-validation.json` preserves final source,
immutable measurements, exact gates and rejected-candidate evidence.

All 13 regimes retain the original screening budget. Separate reference
attribution now has one deficit, ASCII prose (14,905,548 versus 1,845,007);
pattern text wins (71,187 versus 205,553). In the gross prose profile,
`memset` is only 145,843 of 23,642,419 instructions (0.62%), while the
workspace walker accounts for 14,847,408. That breakdown includes
startup/reference construction, not just the empty-subtracted Count call.
Further prose improvement targets interpreter work. Conservative metadata,
corpus-refresh obligations, reviewed failures and calibration remain unchanged.

The retained `unicode-local-class-v1` adds an exact local class-run shortcut
inside capture-free indexed Count. The root must be a greedy minimum-one,
unbounded choice with a bare scalar class; every other branch must begin with
one scalar of that identical class followed by the same excluded ASCII marker.
If the maximal run does not end at that marker, bare-class iterations are the
only possible match. At the marker, the original reusable workspace handles
alternative priority and valid/failed quoted tails. Existing absence guards,
captures, direct/legacy/reverse walkers, banded dispatch, nullable/UTF-8
progress, metadata and the 4,096-byte threshold retain their prior routes.

All 36 target cells pass the unchanged 5% gate against v4: four improve,
24 tie and eight increase (maximum ratio 1.036798). Mixed text at 1,024 bytes
changes from 610,929 to 412,900 instructions. All 13 incremental cold cells
pass; ASCII prose improves from 14,905,538 to 3,891,283 (73.89%), and pattern
text from 71,149 to 67,831. All eight assignment-boundary costs are identical,
and the four tiny first-search rejection controls pass. All 3,934 scoped
cells are instruction-identical: 3,754 have complete baseline-identical
executables and 180 are freshly measured. Protected1,992 has 346 improvements,
1,601 ties and 45 increases, maximum ratio 1.034014; every cell passes.
Historical comparison preserves 303/303 strict wins. Cached protected records
require complete binary/path/argument/region identity; replay backups,
restoration and rechecked hashes preserve prior retained evidence.

Compiler recognition and actual-route assertions pass for 17 screens.
The added 6,932 reference screens cover class-first/empty-tail ordering,
Unicode, repeated prose, multiple markers and unclosed quotes. Existing
Unicode/guarded reference screens (51,872/5,220), indexed parity (769),
nullable baseline preservation (384), workspace behavior (10,976), and
preparation (3) pass. Another 32,928 helper screens cover exact/no/mixed
shortcuts with nullable, anchored and UTF-8 progress, plus two preparation
screens. The same 19 Unicode-version exclusions remain. Reference-parity
campaign evidence reaches 2,837,545 screens.
`unicode-local-class-v1-final-validation.json` retains final source,
immutable measurements and exact promotion evidence.

All 13 regimes retain the original screening budget. Separate matched-reference
attribution still has one deficit: ASCII prose3,891,269 versus1,845,037
(ratio2.109047); pattern text67,817 beats205,411. These attribution totals use
a separate replay path from the incremental gate. Remaining prose work is at
marker-boundary interpreter fallbacks, not ordinary class runs. No dominance,
corpus refresh, reviewed failure classification or calibration is claimed.

After a complete sweep, merge every expression's outcome and the reviewed
failure classifications back into the corpus:

```bash
tools/expression-bench/analyze.py
```

The analysis pass refuses to update `expressions.json` unless all compile
rejections, compile timeouts, runtime timeouts, process failures, Rust answer
mismatches, and Rust-comparison compile rejections belong to an exhaustive,
non-overlapping classification.

Wall-clock timings are triage data, not final evidence. Suspicious patterns
should be reduced and remeasured with the repository's deterministic
Callgrind tooling before changing production strategy selection.

### Primary-family calibration inputs

`crates/regexity/benches/p12_family_attribution.rs` provides targeted
selected-versus-forced measurements. Its existing `sparse` input contains
one matching sample halfway through a `~` background; `dense` repeats the
sample. Neither is a no-match input. The separate `miss` regime uses only
the background, and `--predict ... miss` evaluates `WorkEquation::sparse_total`
with zero candidate/publication terms.

For scoped sweeps without rebuilding `regexity_bench_corpus`, the standalone
manifest builds the **same source** as `primary-attribution`:

```bash
EXPRESSION_BENCH_LEN=0 cargo build \
  --manifest-path tools/expression-bench/Cargo.toml \
  --profile primary-calibration --bin primary-attribution --message-format=json
```

Run this from the repository root so `.cargo/config.toml` also applies.
`primary-calibration` matches the workspace's fat LTO, single codegen unit,
and optimized build dependencies. The tool's ordinary `release` profile
does not enable fat LTO and is a different measurement baseline.
`--literal-miss-cases` lists the training literal and the separate held-out
literal shapes; these opt-in cases do not change the default P12 matrix.

Build with `cargo build --release -p regexity --bench p12_family_attribution
--message-format=json` and use the executable reported by that build, not
the first matching file under `target/release/deps` (older artifacts can
remain there). With `BIN` set to that executable:

```bash
"$BIN" --work primary-nfa
"$BIN" primary-nfa 4096 miss selected --check
"$BIN" --predict primary-nfa 4096 miss
```

`--work` reports the actual selected/forced backend, complexity, and raw
equation without fixture-level calibration relabeling. Before profiling
a miss cell, use `--check`: it verifies selected/forced parity and a zero
result. Not every expression misses on `~` (or on an empty input), so a
nonzero result explicitly fails that check. Misses are opt-in; the default
`--cells` inventory and existing sparse/dense matrix are unchanged.
Measure each variant with the same input arguments both normally and with
`--empty`, subtracting the latter instruction count as in the existing
attribution scripts. Do not compare a sparse-match measurement to the
zero-candidate curve.

The model supports optional `sparse_scan_work` and `sparse_setup_cost`
coefficients for full-miss behavior. They replace the shared scanner rate
and setup cost only in the zero-candidate curve; the scanner rate uses
`density_scale`, and common residual/capture/operation work and credits
still apply. Match curves and worst-case admission bounds are unchanged.
An empty plan-export field means "inherit the shared coefficient"; `0`
means an explicitly calibrated zero. Older exports without these columns
retain their previous interpretation. Six-byte ASCII exact literals now
have a scoped Find miss calibration; other widths, Unicode needles, and
other public-operation projections still inherit their previous terms.
This is not a generic CPS/NFA refit.

Measure and gate the scoped cohort, its content/length holdouts, excluded
shapes, and operation projections:

```bash
bash tools/expression-bench/literal_miss_calibration.sh \
  tools/expression-bench/results/literal-miss.tsv
```

The fixed maximum relative-error limit is 20%. The companion metadata
records the compiler, profile, architecture, source revision/diff hash, and
binary hash. The nightly planner-calibration job runs this same gate.
`--work FAMILY --operations` also exposes the projected equations directly.

### Idle Pike start scanning

The same corpus-free manifest builds `pike-attribution` in the
`primary-calibration` profile. It reuses the root Pike attribution source
and forces NFA execution; `--geometric-plans` verifies the emitted direct
or compact form and reports idle and entry start scanning separately.

```bash
bash tools/expression-bench/pike_idle_scan.sh \
  tools/expression-bench/results/pike-idle.tsv --gate
```

The gate measures 99 cells across capture-erased/tagged direct programs,
compact prefix fixtures and controls, and excluded four-byte/non-ASCII initial sets. Each
program is measured at 256/4,096/8,192 bytes with ASCII idle, active-thread
near-miss, and UTF-8 idle backgrounds. Separate late-match checks compare
complete match/capture spans to `regex`, not only a checksum.

Only nonnullable programs with one to three possible initial ASCII
bytes are eligible. The compiler ignores assertions when deriving that
over-approximation; the actual Pike walk still evaluates them at the
original haystack positions. Direct walks skip only with no live threads
and no accepted match, so they cannot discard a higher-priority attempt.
Compact walks pre-scan the first candidate before allocating thread/capture
state, then use their existing runtime walk without further idle skipping.
Neither mode slices away the assertion context. Nullable programs,
non-ASCII initial bytes, and larger initial sets retain their previous
walk. The program-state bound and capture semantics do not change.

The gate limits enabled idle/entry scans to four instructions per byte between
4,096 and 8,192 bytes and 40,000 instructions at 8,192 bytes. This is a
runtime regression envelope, not a generic CPS/NFA prediction refit.
Companion `.plans.tsv` and `.metadata.json` files retain lowering and build
provenance. `PIKE_ATTRIBUTION_BINARY` can point to a retained before-change
binary built with the same profile; omit `--gate` when measuring it.
Pass that baseline TSV as a third argument after `--gate` to additionally
enforce a 5% maximum increase across every cell. Baseline comparisons
require identical architecture, compiler, counter, and profile metadata.
Collection now toggles only inside the non-inlined
`regexity_bench_pike_measure_boundary`, subtracting an empty call to the
same boundary. Input construction, output formatting, and startup are
excluded; the direct harness and expected symbol are required. Old
whole-process baselines are deliberately incompatible. Reprofiling the
identical archived executable under two paths changed a 256-byte miss
from 451 to 182 instructions under whole-process subtraction, proving
that those tiny deltas could include process artifacts rather than a
matcher regression.

The separate `absolute` scope measures 18 cells for compact erased and
tagged ambiguous loops with a mandatory `\A`:

```bash
bash tools/expression-bench/pike_idle_scan.sh \
  tools/expression-bench/results/pike-absolute-before.tsv "" "" absolute
bash tools/expression-bench/pike_idle_scan.sh \
  tools/expression-bench/results/pike-absolute-after.tsv --gate \
  tools/expression-bench/results/pike-absolute-before.tsv absolute
```

It uses the same three regimes and lengths as the idle campaign. Bounded,
fully anchored fixtures check their shortest positive sample separately;
a late appended sample would not match their absolute-start assertion.
Route inventories assert the actual compact lowering for both public
operations. Baseline comparisons also require matching named collection,
profiling symbol, and campaign.
Compact runtime walks now recognize a mandatory absolute start only along
a deterministic save/assertion prefix. They seed zero once and stop when
live threads die; nonzero captured searches still clear slots before
rejecting. Splits and multiline anchors are not treated as a proof.
Dispatch selects const-specialized walks once, and tagged closure helpers
remain inlined to preserve the unanchored hot loop. The final 18-cell
absolute campaign improves every cell by at least 52%, with 94.7-99.6%
reductions at 4,096 bytes; the 99 idle controls stay within 0.9% of their
fresh named-region baseline. Public Count controls also remain within
the 5% envelope. This is not a generic cost-model calibration.

### Public Pike Count attribution

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/pike-count.tsv
```

This corpus-free campaign measures 256 public Count calls: selected,
forced NFA, forced CPS, and `regex` for four captured patterns, four input
regimes, and byte lengths 256/257/4,096/4,097. It checks exact Count parity
before profiling each input. `background` is not called a miss because
the nullable fixture matches it; `unicode` preserves exact byte lengths.
The companion route inventory records actual primary and Count backends,
complexity, calibration, generated source length, and work equations.

The `scanner` scope measures 320 cells for the captured user-agent and
short-width, nullable-class, and positive-class neighbors:

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/count-scanners.tsv scanner
```

It uses 256/257/4,096/8,192 bytes and adds `unicode-dense` with actual
non-ASCII matches, rather than treating a Unicode miss as Unicode
confirmation evidence. Actual routes vary: short width selects DFA,
positive class selects a record Count kernel, and the original/nullable
fixtures select CPS Count. The forced public implementations remain
separate measured algorithms; no selected route is relabeled as CPS just
because a forcing request exists. Native parity checks have a 30-second
deadline with explicit failed-cell context. This is an attribution
campaign, not a trained/held-out generic calibration or a dispatch gate.

The finite-window hybrid Count revision passes this 320-cell scope and
512 existing controls. It reuses forward DFA match ends only for finite,
mandatory-byte, non-quitting routes, keeps mandatory-content rejection
per search, and bounds the earliest possible start by the first
mandatory-byte hit minus maximum match width. The original full haystack
remains visible to assertions; str windows align to UTF-8 boundaries.
Other hybrid Count routes keep their original implementation.
At 8,192 bytes the short-width fixture improves 89.64% on sparse input,
49.46% on dense input, and 50.36% with real Unicode matches. The maximum
structural increase is 0.49%; all generated existing controls are unchanged
or improve. Broad span-only/end-only candidates failed sparse gates and
were rejected. This is a measured implementation change, not a generic
calibration or proof that all DFA/CPS scanner crossovers are solved.

The `scanner-alternatives` scope adds `count-cps`, giving 400 cells for the
same four scanner families, lengths, and regimes:

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/count-scanner-alternatives.tsv scanner-alternatives
```

Unlike `cps`, which forces the whole primary and disables heuristics,
`count-cps` forces only the Count operation. The route inventory asserts
that the ordinary primary stays selected and that a real CPS Count body
answers. Finite regular guarded hybrid routes now offer their existing
local CPS search as an alternative; unbounded, non-regular, nullable/no-guard,
and primary-reroute collection do not gain that offer. In the validated
operation-alternative revision, original/nullable scanner families retain
their reverse-prefilter CPS implementation under Count-only forcing.
The two CPS columns therefore measure different complete
lowerings, not interchangeable labels. The additional offer passes all
400 structural cells and 512 existing controls against the original and
incremental baselines. It does not change an unforced winner or authorize
dispatch: short-width Count-only CPS improves sparse input but still loses
to selected DFA on dense and Unicode-dense input.

Count-only CPS uses its own named, non-inlined function-pointer measurement
boundary; case selection occurs before collection. Each variant subtracts
its own empty boundary, and metadata records both symbols. The original
four-variant boundary stays unchanged so expanding the inventory does not
add a string-dispatch branch to existing tiny-cell measurements.

A subsequent validated finite-prefix Count revision replaces
reverse discovery only inside eligible CPS Count bodies with an exact
single-byte ASCII-punctuation prefix scan followed by the original unfused
CPS entry. The selected-general finite regular proof is required; budget,
memo and trampoline paths retain their old lowering. Existing guards,
full-haystack context and nonoverlap handling stay intact. Primary discovery
and capture APIs are unchanged. `--prefix-check` provides 28 bounded native
oracle screens for alternate punctuation, folding and invalid UTF-8, plus
actual lowering assertions; it is not a local runtime test suite or a
performance promotion gate. The revision passes 400 structural cells, 512
existing controls, 84 bounded-CPS siblings and 16 large-input scaling cells.
At 8,192 bytes selected user-agent Count improves 70.33% on dense input,
74.59% with Unicode matches, and 36.87% on sparse input. At 32,768 bytes
the dense improvement is 70.49%; all eight forced whole-primary CPS scaling
controls are exactly unchanged. The maximum new miss-path increase is
about 0.65%. No primary winner or calibration coefficient changes.

The validated cached-prefix revision rejects an
absent exact prefix before content-scanner setup and reuses a present first
hit instead of scanning for it twice. Later start requests search normally,
so a failed first decoy cannot repeat forever or skip a later match.
All existing content guards and eligibility restrictions remain. The native
`--prefix-check` now includes 31 oracle screens with nonzero first hits
after Unicode or invalid UTF-8 bytes. It passes 400 structural cells, 512
controls and 16 large-input scaling cells against original and incremental
baselines. Tiny 256-byte user-agent/nullable full misses improve about 85%;
dense and sparse improvements are retained. No primary winner or model
coefficient changes. The separate legacy and pointer callers differ by a
small constant cost, so tiny cross-column differences are not algorithmic
dominance evidence; calibration needs a common-pointer attribution scope.

The `scanner-normalized` scope measures 320 generated alternative cells
using that same function-pointer boundary for `selected`, `nfa`, `cps`, and
`count-cps`. Case and variant selection occur before collection for every
column, and each subtracts the same-shaped empty boundary. The reference
engine supplies the native oracle but is not profiled in this scope.
Metadata explicitly identifies the common region and normalized collection;
do not compare these numbers directly to the legacy dispatcher columns.

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/count-scanner-normalized.tsv scanner-normalized
```

The normalized revision passes all 320 common-pointer cells plus 400
historical structural cells and 512 controls. All 40 original/nullable
selected-versus-Count-only CPS pairs become exactly equal. At 8,192 bytes
short-width full misses are 919 selected-DFA versus 920 Count-only CPS
instructions; the apparent tiny CPS advantage in mixed-boundary columns
was not algorithmic. Larger sparse/dense tradeoffs remain: short-width CPS
improves both, whereas positive-class CPS improves dense input but loses
sparse input. Historical regression envelopes pass (the incremental
structural maximum is 1.50%). This is attribution, not training/held-out
calibration or a selection gate; no winner or model coefficient changes.

Eligible prefix CPS Count plans now report a one-byte forward `Literal`
candidate with an AST validator and exact punctuation folding. The private
descriptor uses the forward fact instead of inheriting the primary's
unrelated suffix set; offering and lowering share one eligibility result.
All 80 bounded compiler-screen sources remain byte-identical, and the 31
prefix oracle screens pass. The finite validation proof and unforced
winners stay intact; relative ranking weights are not fitted coefficients.

The `scanner-rejections` scope uses the same common-pointer boundary and
four generated alternatives, but distinguishes prefix-only and suffix-only
misses, early rejected candidates, over-width failures, and mixed failed
and accepted candidates (320 cells):

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/count-scanner-rejections.tsv scanner-rejections
```

Native checks require zero matches in all four rejection-only regimes and
one match per complete mixed-decoy record. Route inventories also include
the actual candidate source and required fact. The revision passes 320
rejection cells and 320 historical common-pointer cells; the historical
maximum increase is 0.094%, and all 37 fixture-generated sources remain
byte-identical. Positive-class selected Record exposes an additional
rejection bottleneck: 8,192-byte prefix-only misses cost 1,378,350
instructions, versus 4,637 for Count-only CPS. This is attribution, not
calibration or permission to change dispatch.

The validated fixed-opener Record guard checks one universally required
later literal byte after the first failed candidate, at most once per call.
It does not charge successful candidates for a global content scan.
Different headers or a literal-free branch retain ordinary search.
The revision passes 400 structural, 512 control, 320 normalized and 320
rejection cells. Positive-class prefix-only misses at 8,192 bytes improve
1,378,350 to 1,280 instructions (99.91%); the maximum incremental
rejection increase is 1.72%. Branch priority, accumulated counts and
invalid-byte behavior are preserved. No public API or winner changes.
Its CI integration regressions can be compiled without the large corpus
using `EXPRESSION_BENCH_LEN=0 cargo check --manifest-path tools/expression-bench/Cargo.toml --test fixed-opener-fields`.

The validated branch validator also skips shorter greedy runs when the
immediate nonempty suffix begins with an ASCII byte excluded by the run.
It first attempts the greedy endpoint and rejects a run already at its
minimum before paying for this proof. Overlapping, empty, non-ASCII and
following-run suffixes retain UTF-8-aligned backtracking. The corrected
revision passes all 1,552 cells: at 8,192 bytes over-width positive-class
Record work improves 75.68% and mixed-decoy work 69.58%. The maximum
incremental rejection increase is 0.844%; the first revision's 10.13%
tiny-miss regression was rejected, not promoted. No winner or coefficient
changes.

Shared-opener Record Count plans now describe their actual exact-folding
prefix length and forward necessary-condition discovery. The confirmed
opener still needs field validation, so the descriptor is
`ConfirmedPrefix`/`Superset`, not an exact zero-byte match. The shared
eligibility proof is used by offering and lowering; differing openers,
single-branch and suffix-anchor shapes retain their existing descriptors.
All 116 compiler-screen matcher sources remain byte-identical and the
uncalibrated winner freeze remains. Structural byte ranks are not newly
fitted coefficients.

Whole-primary CPS's generic public Count still reports `NotGenerated`:
it has no independent generated Count kernel. Finite-width forward regular
shapes now report their proven restart bound instead of `Unspecified`;
stateful/budget-requiring syntax, unbounded width and reverse iteration do
not gain that claim. All 122 compiler-screen sources remain byte-identical,
and the 36 bounded public Count oracle screens pass. A single-search bound
does not automatically bound repeated short/empty-match searches.

The validated nullable greedy-suffix Count kernel handles a greedy unbounded
any-character/ASCII-excluding run followed by one exact ASCII suffix and an
always-empty fallback. It counts scalar starts after the last suffix in
each excluded-byte segment, using existing byte helpers rather than
replaying each failed tail. It is str-only, forward and non-atomic; bytes
and other public operations retain their existing routes. Targeted
compilation and 14,068 bounded native oracle/eligibility screens pass in
debug and optimized builds. All 48 replay and 1,552 existing regression
cells pass: the 2,048-byte erased miss falls from 1,798,969,310 to 3,561
instructions, and the captured miss from 34,513,171 to 3,561. The existing
envelope's maximum increase is 0.311%; forced NFA/CPS replay controls are
unchanged. No coefficients or held-out calibration claims have changed.
Compile its CI regression target without the corpus using
`EXPRESSION_BENCH_LEN=0 cargo check --manifest-path tools/expression-bench/Cargo.toml --test nullable-greedy-suffix`.

Table search linearity alone does not prove whole-Count linearity: short
or empty fallback acceptances can replay a higher-priority failed tail.
The guarded Count metadata correction distinguishes direct finite table
walks, table discovery plus CPS validation, and quitting word-boundary
tables whose Count callback is CPS. The latter now truthfully reports
`Cps`; non-quitting table routes retain `Dfa` and expose their validator.
Forced direct DFA counts derive restart bounds from the real AST.
All 149 compiler screens pass with 138 byte-identical matcher sources.
The correction is promoted after all 48 matched-profile composition cells
pass exact answers, frozen provenance and a maximum instruction ratio of
1.0. Its immutable proof binary SHA-256 is
`af89aba8cb6e977c23349d3b063e0cfca6dce22b541edd25ed59d38c899b1c88`.
This corrects metadata, not runtime work or fitted coefficients. NFA span
composition and generic coefficient fitting remain separate open work.

A promoted suffix-caching Count candidate handles a single scalar or
greedy optional scalar fallback. It preserves the always-empty aggregate
renderer and scoped Count-only DFA controls, and passes 73,855 bounded
native oracle screens. Atomic higher-priority branches, byte mode, reverse iteration,
finite prefixes and word-boundary extensions remain outside its scope.
Its linear whole-Count proof is not a coefficient fit. All 48 composition
and 1,552 Count envelope cells pass matched provenance and frozen-source
checks; the maximum incremental envelope increase is 0.372%. At 2,048
absent-suffix bytes, captured nonnullable/optional/class fallbacks fall
from 34,581,384/34,561,015/34,640,773 to 27,228/31,331/35,422
instructions, changing roughly fourfold doubling to twofold.
The immutable composition binary SHA-256 is
`ff55abb617b44472118e0a534b054300ce8eceb6282cf31378df1801ece73b43`;
the Count-envelope binary is
`b52d140649afed755457cdc37550db9afffd623b92e00f4cfddf577b556266d0`.
Compile its
CI target without the corpus using
`EXPRESSION_BENCH_LEN=0 cargo check --manifest-path tools/expression-bench/Cargo.toml --test unit-fallback-greedy-suffix`.

Leading word-boundary span counting remains separate: an eight-cell frozen
campaign for captured `(\b.*Z|a?)` over repeated `"a "` words confirms
1,796,432,385 absent-suffix instructions at 2,048 bytes and 3.9902x
doubling, despite Count Span reporting `LinearBytesTimesStates(38)`.
That is a single-search bound, not a whole-Count proof. The metadata-only
candidate corrects the nullable, capture-erased route explicitly forced
to NFA: unbounded shapes report polynomial degree two, and finite shapes
retain 20- or 4-byte restart proofs. All 25 callback/bound/forcing compiler
screens pass with nine byte-identical matcher sources, and another 138
prior compiler controls retain byte-identical sources. The correction is
promoted after its eight frozen matched-profile cells pass with maximum
instruction ratio 1.0. Its immutable proof binary SHA-256 is
`9b4026a631ae9d481b4e15d55785f6d691b4baa28a771cbdc2cc29d3ab9826d4`.

A promoted extension caches the final suffix behind a leading Unicode
or ASCII word guard. Its scalar fallback walk accepts both word-start and
word-end positions while preserving empty suppression. All 177,861
bounded native screens pass across sixteen shapes; scoped CPS/DFA
controls retain Span counting with the corrected proof. Unguarded emitters
remain unchanged. Its eight leading-boundary, 48 composition and 1,552
Count envelope cells pass exact answers, matched provenance and frozen
sources; the maximum incremental increase is 0.262%. At 2,048 absent
bytes, leading-word Count falls from 1,796,432,385 to 39,523 instructions;
trailing-suffix work falls from 1,754,056 to 390.
The immutable leading binary SHA-256 is
`bc3b15c6f37aadca41f167dff13ce01e53f54b1ff42f420036d89ac363e8f515`;
the Count-envelope binary is
`4657dc0d0798d8b0e2d73cd82f5d476dd9e03b79d50c08892d686b52752c3268`.
Trailing guards, non-boundaries, lazy higher branches and Unicode-excluded
runs remain outside this extension.

A 72-cell frozen Unicode-excluded baseline covers accented, combining and
emoji delimiters, exact byte budgets, ASCII/near-glyph misses and hits,
dense excluded glyphs and segmented controls. At 2,048 absent ASCII bytes,
accented/combining Count costs 80,015,470 instructions and emoji 82,115,694.
A promoted always-empty-fallback candidate caches UTF-8 delimiter
segments using existing `Substring`/`OnceLock` helpers, with a proven
ASCII-input path avoiding cold finder setup. Its 36,930 bounded native
screens pass in debug and optimized profiles. All 72 Unicode, 48 composition
and 1,552 Count-envelope cells pass exact answers, matched provenance and
frozen-source checks. Every Unicode cell improves (maximum after/before
ratio 0.6948), including dense excluded and segmented controls.
At 2,048 absent ASCII bytes, all three delimiters now cost 650 instructions;
near-glyph misses cost 4,245 for accented/combining and 10,988 for emoji.
The maximum incremental envelope increase is 0.199%, below 5%; composition
controls have maximum ratio 1.0. All 137 unrelated compiler sources remain
byte-identical.
The immutable Unicode binary SHA-256 is
`d158daf008821bc8c1cfd8bbaf7c5cb41e9ff17771826a53b794f726381bb367`;
the Count-envelope binary is
`fc0b47df01f0eff0280385d9fdbd6688cfe70c08f0577ea5bb2de330e02f5d70`.
Compile the CI target without the corpus using
`EXPRESSION_BENCH_LEN=0 cargo check --manifest-path tools/expression-bench/Cargo.toml --test unicode-nullable-greedy-suffix`.

A separate 32-cell frozen campaign exposes replay after portable NFA Span
guards pass: a `Z` beyond an excluded scalar or newline disables the
absent-suffix shortcut but does not satisfy earlier greedy branches.
At 2,048 bytes, scoped CPS/DFA `[^é]*Z|` costs 2,035,168,602 instructions
with 4.0023x doubling, while `[^é]*Z|a` and `\b.*Z|` cost
2,035,358,145 and 1,792,737,968. The actual callback is the compact NFA
span interpreter; these requests do not execute CPS/DFA Count.
A promoted metadata-only correction reports polynomial degree two
for the complete iteration rather than the inherited single-search
state-width bound. All 17 callback/bound/finite screens pass; all 30 nearby
and 138 prior compiler sources remain byte-identical. Its 32 fresh
matched-profile cells retain exact oracle answers and instruction counts
(maximum ratio 1.0), with frozen provenance. The immutable proof binary is
`3e1a29470ae2cc461a5ec165d4f5f3fd30ead012124058eab42acd4f29f3042a`.
This changes metadata only, not runtime code, forcing or fitted coefficients.

Default NFA safety-floor Count is a separate composition surface. A frozen
32-cell baseline for `(?:a|ab)+b` followed by optional, lazy-empty or
scalar fallbacks confirms roughly fourfold absent-suffix doubling and
952-954 million instructions at 2,048 bytes. Default counters inherit a
false single-search state-width bound; whole-primary forced NFA instead
reports `Unspecified`. A promoted metadata-only candidate shares the
complete span-iteration proof across default emission, forcing and generic
safety-floor replacement. Finite widths retain restart bounds and
input-beginning anchors retain their single-search bound. All 48 nearby,
30 portable-route and 138 prior compiler sources remain byte-identical.
Finite/beginning/byte/unbounded proof assertions and the 17 portable
controls pass. All 32 fresh matched-profile cells retain exact oracle
answers and instruction counts (maximum ratio 1.0), with frozen provenance.
The immutable proof binary SHA-256 is
`caec8db33ba4991eb3a5952eda3bf7aae5662c5c3a224db5f3ae27feb0df64ea`.
This changes metadata only; the measured replay still needs optimization.

A frozen 96-cell Unicode scalar-fallback baseline measures required,
optional, excluded-emoji and optional-class fallbacks across ASCII,
same-prefix glyphs, dense excluded and segmented regimes. At 2,048 absent
ASCII bytes, accented required/optional and combining-class counters cost
80,097,271 / 80,080,992 / 80,080,992 instructions, with roughly fourfold
doubling. A promoted extension uses UTF-8 delimiter segments with the
existing scalar fallback walk, preserving separator width and empty
suppression. Required-fallback rejection guards precede cold finder setup;
ASCII input avoids initialization. All 128,888 new bounded native screens
and 228,859 promoted controls pass; 213 unrelated compiler sources remain
byte-identical. Scoped DFA controls and uncaptured required-scalar CPS
Span routes are retained. Unicode word guards and atomic higher branches
are not extended. All 96 fresh optimized cells improve (maximum ratio
0.7643011); the three counters fall to 29,379 / 31,395 / 47,781 instructions
at 2,048 absent ASCII bytes. Count1552 passes the unchanged 5% per-cell
gate, with maximum incremental increase 1.3294%.
The original composition48 run failed two unchanged Unicode-empty cells
(158 -> 174 and 226 -> 242). Input-buffer alignment differed; a fixed
`argv[0]` experiment did not resolve it. A full replay of the immutable
binaries from one identical executable pathname passes all 48 cells with
exact answers and instruction ratio 1.0. Original failed measurements remain
archived. The Unicode96, Count1552 and composition48 after binary SHA-256s are
`baf026958d15a079ab0cab070f5fd689940bcbdd6f01c945da796de893009323`,
`5e956faad3e445faba59ade642f1cf718a09222684aa9c51e3bc2d8d2688220e`
and `a2342c7d906f9b3aae0b83a48d2523a9b21322d136091bdb63789577c81565d7`.
Compile the CI target without the corpus using
`EXPRESSION_BENCH_LEN=0 cargo check --manifest-path tools/expression-bench/Cargo.toml --test unicode-unit-fallback-greedy-suffix`.

A frozen 100-cell matched-path leading-word always-empty baseline confirms
nearly fourfold absent/blocked-suffix doubling: Unicode guards cost
1,796,250,079 instructions at 2,048 absent bytes, ASCII guards 34,631,969.
A promoted aggregate counter caches each segment's last suffix and scans
for the first accepting word guard before it, preserving empty cancellation.
The isolated algorithm passes 161,130 bounded native reference screens;
all 128,904 new integrated Count/span/capture screens and 343,679 promoted
controls pass. Tagged and untagged defaults select Record/linear; 24
negative/forcing compiler sources remain byte-identical. All 80 optimized
cells improve (maximum ratio 0.29911364); the 20 non-boundary controls are
instruction-identical. Guarded counters fall to 3,558 instructions at 2,048
absent bytes. The immutable after binary SHA-256 is
`356a28c39ea24b0a5c44de78a43d43c94a3d55e073675bf7e0108a2731c73d0e`.
All 1,552 fresh matched-path regression cells pass the unchanged 5% per-cell
gate, maximum incremental increase 0.48297%. All 48 matched-path composition
cells retain identical instructions and answers. Binary hashes,
profile/harness provenance and source/oracle freezes are verified. The
Count1552 and composition48 after binary SHA-256s are
`1af160e4d3a3eb8be53c8701fd7d97d4ab229f186f93ab97b6c8b9b18a2606f6`
and `242ab081be303eed597364f035c2cff0a85468586a1ebbd0f08ba2980720ef8d`.
Unicode-excluded
segments, non-boundaries and explicit CPS/DFA forcing retain their routes.
The immutable baseline SHA-256 is
`4b7419fa1a2bf167ea454b9d57c5349ad8a7070ff4aa586d86fd250aa3ee182a`.
The CI target is `word-nullable-greedy-suffix`.
A frozen 196-cell Unicode-delimited guard baseline covers accent/emoji/
combining exclusions, Unicode/ASCII guards, misses/hits, blocked global
suffixes, dense excluded glyphs and segmented input. At 2,048 absent ASCII
bytes, Unicode guards cost 2,037,745,281 / 2,285,538,945 / 2,037,745,281
instructions; ASCII guards 80,097,400 / 82,197,624 / 80,097,400.
A promoted extension reuses the private segment descriptor and consumes
complete UTF-8 separators, skipping finder setup for ASCII input. The
generalized algorithm passes 128,904 bounded standalone reference screens.
Integrated native validation passes 601,487 Count/span/capture screens
(128,904 new), 50 eligibility/metadata and 15 portable metadata checks.
All 69 prior ASCII/negative/forcing compiler sources remain byte-identical;
compiler and five integration-target compilation checks pass. All 168
optimized cells improve (maximum ratio 0.81245797); 28 non-boundary controls
are instruction-identical. At 2,048 absent ASCII bytes, Unicode/ASCII guards
fall to 3,631 / 3,626 instructions. All 1,552 strict regression cells pass
(largest increase 0.33232%), reusing the preceding promoted after baseline
at the same executable path. All 48 composition cells are
instruction-identical. Frozen sources/oracles and profile/harness provenance pass.
The immutable Unicode196, Count1552 and composition48 after SHA-256s are
`0accbe0e5d8d14b05f9f849b9d89f52368e2ef38500f4fc69a2d0a8edde8e2a3`,
`e74f6a33a2d4330d6648b06ad95c169363600a059db61185499733f8b57e197d`
and `8647a23ad63c4606882efbf80c138458406daaa0cbd2d7fcbebdf144f8b9f33f`.
The immutable baseline SHA-256 is
`9bfb9ef6a873ef9fb5d3d5f8e65195ebb5d78f9fafce9aebab99cb7885dfe6dd`.
The CI target is `unicode-word-nullable-greedy-suffix`.

A separate 336-cell non-boundary baseline covers twelve Unicode/ASCII
guarded dot/dot-all and ASCII/accent/emoji/combining exclusions, two promoted
boundary controls and six regimes including dense-word misses/hits and
blocked global suffixes. Dense absent 2,048-byte Unicode counters cost
1,797,651,314 / 1,667,593,122 / 2,038,910,900 / 2,286,462,804
instructions, with nearly fourfold doubling; ASCII equivalents cost
34,598,668 / 40,514,762 / 80,019,576 / 82,117,753.
All baseline cells pass oracle/provenance checks. The immutable SHA-256 is
`ced4f446175c516e1e630a8b473d7db52fb2bf1135c29f01a9dfe1cb73dec804`.
The aggregate algorithm passes 257,808 bounded native reference screens.
A promoted recognition extension reuses existing negated boundary
predicates and the segment renderer. All 108 promoted boundary/negative/
forcing sources remain byte-identical. Integrated native validation passes
859,295 Count/span/capture screens (257,808 new), 105 eligibility/metadata
and 15 portable checks. Emitter and six integration targets compile.
Immutable regression binaries are archived. Scalar fallbacks and non-Rust boundary semantics
are not extended.
The CI target is `nonboundary-nullable-greedy-suffix`.
The first after336 campaign improves all 288 eligible cells but fails
unchanged Unicode boundary controls: 182 -> 199 instructions on a tiny hit,
123,008 -> 137,455 on segmented 2,048-byte input. Paired immutable control48
replay reproduces the regression. Callgrind/disassembly identify a real
inlined-to-out-of-line Unicode boundary helper change under added guard
call sites. Failed evidence is retained. A private non-inlined predicate
revision reproduces the failure and is removed. A subsequent
revision pins the existing Unicode boundary helper's inlining, following
the decoder's codegen-stability pattern. All callers must pass the full
strict regression envelope. Pinning only the outer helper still fails
segmented control48 at +6.7524%; the private seven-line predecessor lookup
is now outlined. The final revision pins that lookup as well.
All diagnostic profiles and rejected revisions remain archived; no control
or tolerance is waived. The fully pinned boundary path passes fresh
control48: 32 instruction-identical cells and 16 small setup/segmented
changes, maximum +1.4988%, under the unchanged 5% per-cell gate.
Because inlining intentionally changes runtime codegen, instruction
identity is not claimed. Fresh revision validation passes all 859,295
Count/span/capture screens, 105 eligibility/metadata and 15 portable checks;
all 108 generated source controls remain byte-identical. Fresh immutable
regression executables are archived. All 288 eligible cells improve
(maximum ratio 0.42156863); all 48 boundary controls pass, maximum +1.4988%.
At 2,048 dense absent bytes, Unicode/ASCII dot costs fall to 3,558,
dot-all to 3,274 / 3,266, and Unicode-excluded counters to 3,626.
All 1,552 strict regression cells pass (largest increase 0.17797%);
all 48 composition cells are instruction-identical. Frozen sources/oracles,
profile/compiler/collection and exact executable-path provenance pass.
The immutable 336, Count1552 and composition48 after SHA-256s are
`c47d86c586477d069c0ca37daffcc4b6f942fcc130b727670ef198c67032b9ad`,
`e92a03eea623ac33a55d00d01ede95085943af91a2751f7ee0536e1700b9e1ec`
and `ed0b521366a5dd186ea5fca13cf0f4f6fdd63f2ce97be46f76adfc7dbdd829f1`.

A 392-cell guarded scalar/optional baseline covers twelve prospective
Unicode/ASCII guarded families, two promoted empty controls and seven
regimes: dense misses/hits, fallback rejection, near-glyph misses/hits,
blocked suffixes and segmented input. Dense absent 2,048-byte Unicode
non-boundary dot required/optional, dot-all and accent optional counters
cost 1,797,671,777 / 1,797,884,880 / 1,667,826,688 / 2,039,144,466
instructions with near-fourfold doubling. Existing Unicode boundary accent
required/optional costs 4,236,171 / 4,453,370 with linear scaling.
Required rejection and promoted empty controls remain cheap. All cells
pass oracle and frozen matched-path provenance. The immutable SHA-256 is
`3dcaa8f20056b319009c57f5515d48cd9202b0044456d17792507a0bf23c8488`.
The generalized walk passes 257,808 bounded native reference screens;
156 prior compiler sources are frozen. A promoted eligibility extension
reuses the existing segment descriptor/renderer, retaining scalar empty
suppression, required rejection before setup, explicit CPS/DFA forcing
and whole-primary NFA routes. Integrated validation passes 1,117,103
Count/span/capture screens, 105 eligibility/metadata assertions and 15
portable/default/forcing assertions; all 156 frozen compiler sources remain
byte-identical. Targeted emitter and seven standalone CI targets compile.
The first candidate failed eight required non-boundary dot rejection/miss
cells, with rejected 2,048-byte work increasing from 564 to 39,516
instructions. Its ASCII segment renderer lacked the existing required
Count guard. A narrow correction restores that guard for new non-boundary
ASCII segments; the rejected binary and partial measurements are retained.
The corrected candidate passes six new required/optional guard assertions
and all fresh 392 / 1,552 / 48 instruction cells. Of 336 eligible cells,
312 improve and 24 remain instruction-identical. All 56 controls pass the
unchanged 5% gate (24 identical, 32 increases, maximum 2.6224%).
At 2,048 absent bytes, non-boundary Unicode dot required/optional and accent
optional fall to 39,552 / 41,570 / 41,637 instructions. All eight rejection
controls return to their exact prior 144 / 204 / 324 / 564 costs.
All 1,344 Regexity regression and 48 composition cells are instruction-
identical; 208 reference-engine cells pass (maximum increase 0.2966%).
Frozen source/oracle and compiler/profile/collection/pathname provenance
pass. No coefficient fitting or held-out calibration is claimed.
The target392, Count1552 and composition48 after SHA-256s are
`f715ea904177a6ea6a5cb0333b6627cc003386582d7da0134d57f447bd5a275f`,
`f63d5f9ac5acf6d6108c764e14a2d3ed55c551465e73f17c316d5f7c6a6317f2`
and `63e413531a993dcb6687a2816a51a75eb0dde65842358c23c874592099e092f0`.
The CI target is `guarded-unit-greedy-suffix`.

A separate frozen 392-cell class-run scalar/optional baseline covers twelve
exact-unit, ASCII/Unicode class and multi-exclusion families plus two guarded
unit controls, across the same seven regimes. At 2,048 absent bytes,
exact required/optional, ASCII class and accent-including costs are
42,616,851 / 46,796,900 / 46,232,323 / 94,768,251 instructions.
Unicode non-boundary accent and combining classes cost
931,297,538 / 931,697,201, with near-fourfold doubling.
Hits, barriers and promoted controls remain linear and must not regress.
All cells pass exact answers and frozen provenance. The immutable SHA-256 is
`37deb837a93df70d5c7f8272da3829faabf0300015b6f1b3408ca8b16b09760e`.
A maximal scalar-unit-run prototype passes 257,808 bounded reference screens.
A promoted implementation caches its final suffix, including an immediate
terminal suffix outside the repeated unit, and preserves guards, full UTF-8
barriers, scalar fallbacks and adjacent-empty suppression. A unit-only
descriptor wrapper leaves always-empty eligibility and old delimited
rendering unchanged; required rejection runs before scanning.
All 277 prior compiler sources remain byte-identical. Integrated validation
passes 1,374,911 Count/span/capture screens, 80 new class metadata assertions,
15 new negatives, 3 atomic-run assertions, the prior 105 metadata and six
rejection-guard assertions, plus 15 portable/default/forcing assertions.
Targeted emitter and eight standalone CI targets compile.
The standalone CI target is `class-unit-greedy-suffix`.
The first eligibility assertion exposed reducer-generated atomic runs for
disjoint prefixes. Recognition now admits them only when exact compile-time
membership proves the run cannot consume the suffix; overlapping possessive
loops remain excluded. Failed evidence is retained. Scoped CPS retains the
existing unguarded-counter policy: all seven unguarded fixtures select
Record with linear metadata; guarded CPS, explicit DFA and whole-primary
NFA exclusions remain unchanged. An incorrect validation-artifact
expectation was corrected without changing runtime forcing.
The first class-run instruction candidate fails exact-required near-glyph
hits: 512 / 1,024 / 2,048-byte costs rise from 18,227 / 35,891 / 71,219 to
19,613 / 39,189 / 78,341 (up to 10.0001%, above the unchanged 5% gate).
Its 88 completed target cells and immutable evidence are retained; no broad
regression campaign or promotion is claimed. A revised renderer handles
zero-length unit windows from one scalar decode and reuses that first scalar
for nonempty windows. Fresh native/portable and 277-source gates pass.
All 392 / 1,552 / 48 instruction cells pass: all 336 eligible target cells
improve (maximum ratio 0.601489), and all 56 controls are identical.
At 2,048 dense absent bytes, exact required/optional, ASCII class and
suffix-including accent class cost 61,506 / 65,570 / 77,863 / 71,724;
Unicode non-boundary accent/combining cost 69,681 / 73,775.
The formerly failing near-glyph hits now cost 7,627 / 15,171 / 30,259.
Of 1,344 Regexity regression cells, 1,342 are identical and two decrease
by two instructions; all 48 composition cells are identical. The 208
reference-engine cells pass (maximum increase 0.4087%). Frozen source,
oracle and matched compiler/profile/collection/path provenance pass.
No fitted coefficient or held-out calibration is claimed. Immutable
target392, Count1552 and composition48 after SHA-256s are
`207ccc81dd6b5345ae92b650d43507070598bcd78544679f811bb41a9925a216`,
`e98b9d923147ae7b36a8b96c57f679c40bf7c8512f0469d7015690ef70e1f5a5`
and `15cfed3bbe32edc1fe0c169641114dd9769ca844597fedfa9819c0924fbc6aef`.

The next frozen 392-cell always-empty class baseline covers twelve
prospective families plus two delimited controls. At 2,048 absent bytes,
exact empty/lazy, ASCII class and suffix-including accent cost
44,633,243 / 46,751,867 / 46,183,194 / 96,802,931; Unicode non-boundary
accent/combining both cost 931,199,326, with near-fourfold doubling.
Unicode-boundary outer-optional misses already cost only 3,352.
Exact answers and frozen provenance pass; immutable SHA-256 is
`62dad11dd552592fc9610d8f5d35acad9b06f7fa195f9dc8cd9339c970e19720`.
Isolated always-empty models pass 1,289,040 reference screens, including
bounded lazy fallbacks. An 18-shape CI oracle compiles statically.
A rejected aggregate proof mishandled adjacent nonempty matches on `ZZ`;
corrected suppression accounting passes. A derived 353-source
expected-unchanged manifest retains the original 355-source snapshot and
excludes the newly eligible lazy optional fallback `([aZ]*Z|a??)` and
two-Unicode-exclusion class `(\B[^é😃]*Z|a*?)`. The latter was still listed
as a negative when the first source gate failed; all other 353 outputs are
identical. Passed 1,664,945-screen native and failed comparison evidence
are retained.
A promoted extension reuses the private class renderer for always-empty
fallbacks while preserving existing scalar/optional tokens. Globally absent
ASCII suffixes return the scalar-position count directly, never zero.
Explicit empty, outer optional and all min-zero lazy bounds are admitted;
legacy delimited recognition and forcing exclusions are unchanged.
The 19-shape CI target is `class-nullable-greedy-suffix`, explicitly
including the two-Unicode-exclusion case.
Targeted emitter and nine standalone CI targets compile. Integrated validation
passes 1,681,058 Count/span/capture screens, 95 new metadata assertions,
14 negatives, three atomic and three mode assertions, prior proofs and
portable15. All 353 expected-unchanged compiler sources remain identical;
four intentional eligibility changes are checked.
All 392 / Count1,552 / composition48 instruction cells pass the unchanged
5% gate. All 336 eligible target cells improve (maximum ratio 0.975239);
56 delimited controls contain 32 improvements and 24 identical cells.
At 2,048 dense absent bytes, exact empty/lazy, ASCII class and
suffix-including accent cost 3,261 / 3,261 / 3,269 / 3,265 instructions;
Unicode non-boundary accent and combining both cost 3,269.
The cheap boundary outer-optional miss improves from 3,352 to 3,269.
Of 1,344 Regexity regression cells, 1,332 are identical and 12 increase by
at most 0.031616%. The 208 reference cells contain 41 improvements,
122 identical cells and 45 increases (maximum 0.339636%). Composition48
is identical. Exact answers, frozen sources and matched-path provenance pass.
No fitted coefficient or held-out calibration is claimed. Immutable target392
and composition48 SHA-256s are
`10510212f1de847ba2d0ca3bf704e9a5a8d95037b2f9fd0a214aa8e141ca8f19`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`;
the promotion manifest retains all six Count-envelope hashes.

Positive-minimum class runs are the next attribution scope, not a promoted
optimization. Independent vector-index and streaming scalar-ordinal models
each pass 1,330,020 reference span/count screens across 180 patterns,
including minimums one/two/three, Unicode/ASCII guards and three fallback
kinds. All 180 currently decline the class renderer. A separate min-two
392-cell baseline retains two delimited controls; its harness passes
686 native parity checks including edge sizes. The completed baseline
passes oracle and frozen matched-path provenance. At 2,048 absent bytes,
exact empty/lazy, ASCII class and suffix-including accent cost
40,436,900 / 40,445,097 / 42,000,625 / 103,050,369; non-boundary accent and
combining both cost 930,732,490, with near-fourfold miss/blocked doubling.
The cheap boundary outer-optional miss costs 3,353 and remains protected.
A promoted extension counts scalar ordinals before the cached suffix and
after fallbacks/jumps, preserving UTF-8 repeat minimums. At that promotion,
eligibility grew only for always-empty class compositions; positive-minimum
scalar fallbacks and legacy delimited recognition remained unchanged. All 452 prior default/
forcing compiler sources, including min-zero emission, remain identical.
A 19-shape `positive-minimum-class-nullable-suffix` CI target
is wired. Targeted emitter and ten standalone CI targets compile.
The first fast assertion exposed reducer-generated atomic outer optionals;
the private recognizer now admits those terminal optionals only for positive
minimums, leaving shared/min-zero/legacy eligibility unchanged. Failed source,
binary and reducer evidence are retained. Corrected validation passes
1,987,205 Count/span/capture screens, 95 new metadata assertions,
ten negatives, three atomic and three mode assertions, prior proofs and
fresh portable15. All 392 / Count1,552 / composition48 instruction cells
pass the unchanged 5% gate. All 336 eligible target cells improve
(maximum ratio 0.974948); 56 controls contain 32 improvements and
24 identical cells. At 2,048 absent bytes, exact empty/lazy, ASCII class
and suffix-including accent cost 3,265 / 3,265 / 3,269 / 3,269;
non-boundary accent and combining both cost 3,269. The cheap boundary
optional miss improves from 3,353 to 3,269. Of 1,344 Regexity regression
cells, four improve and 1,340 are identical; none increases.
Reference208 contains 45 improvements, 120 identical cells and 43
increases (maximum 0.238565%). Composition48 is identical.
Exact answers, frozen sources and matched-path provenance pass; no fitted
coefficient or held-out calibration is claimed. Immutable target392 and
composition48 SHA-256s are
`828b6201a0d9ad3d1328d556f644567275cdf3ecefc1d852263b9579cb7cf1fc`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`.

The positive-minimum scalar/optional extension is promoted.
An isolated 240-shape model passes 1,773,360 reference span/count screens;
an expanded 420-shape model adds suffix-as-fallback and negated optional
fallbacks and passes 3,103,380 screens. Minimums one/two/three, Unicode/
ASCII guards, overlapping units and UTF-8 barriers are covered.
All 420 declined the class renderer at baseline. An 18-shape
290,034-screen CI target now compiles, and the completed min-two392
baseline passes oracle and frozen provenance, with 686 extra native parity
checks including edge sizes. At 2,048 absent bytes, exact required/optional,
ASCII class and suffix-including accent cost
40,584,240 / 40,498,325 / 42,045,978 / 103,091,336; non-boundary accent
and combining cost 930,830,838 / 931,234,622. Miss/blocked doubling is near
fourfold; required-rejection controls already cost 297 and remain protected.
The full547-source snapshot retains all452 old controls plus95 newly
promoted positive-empty controls. The scalar candidate intentionally changes
`class-control-105.rs` (`([aZ]+Z|a?)`); all 546 other sources are byte-identical,
with the full snapshot retained separately.
The private class descriptor now passes its repeat minimum to the existing
scalar-ordinal renderer for required/optional single-unit fallbacks. Legacy
delimited, min-zero and positive-empty emission remain unchanged. Fresh
validation passes 2,277,239 Count/span/capture screens, 90 new metadata/forcing
assertions, eight negatives, three atomic and three mode assertions, prior
proofs and portable15. Targeted emitter and eleven suffix CI targets compile.
Immutable optimized Count/composition executables are archived and all 48
composition oracle cells pass. The matched 392 / Count1,552 / composition48
instruction campaign uses the scalar baseline and promoted positive-empty
regression evidence, retaining the unchanged 5% per-cell gate and protected
297-instruction rejection cells. All 1,992 cells pass. All 336 eligible target
cells improve (maximum ratio 0.973064), while all 56 delimited controls are
identical. At 2,048 dense absent bytes, exact required/optional, ASCII class and
suffix-including accent cost 92,224 / 86,057 / 98,339 / 77,871 instructions;
non-boundary accent and combining cost 77,870 / 79,918. Required rejection
controls improve from 297 to 289. All 1,344 Regexity regression cells and all
48 composition cells are identical. Reference208 contains 48 improvements,
125 identical cells and 35 increases (maximum 0.196077%). Exact answers and
frozen matched-path provenance pass. Target392 and composition48 SHA-256s are
`f96f84b034fbb294176d7cbacc8d64c336e4818edeee91748ddbf7ad55dbe64d`
and `433a3b386cfbc6a9a7d96203eb4d1852c5175b06e3a4fca5941cc4acf703f338`;
all six envelope hashes and partitions are retained in the promotion manifest.
No fitted coefficient or sealed held-out calibration is claimed.

Generic banded captured Count capture erasure is now promoted. Before the change,
assignment Count cost 185,127 instructions at 4,096 sparse bytes and
254,275,461 at 4,097,
when the primary dispatcher switches to captured NFA search and Count erases
captures only afterward. The change keeps the original short CPS projection
and all generic guards, but uses the existing fully guarded NFA span-only entry
for long Count. Primary Find/Captures, band thresholds/density, independent
Count kernels, uncaptured generic routes and metadata remain unchanged.
An eight-variant 23,816-screen Count/full-span/all-capture-group CI target
covers exact 4,095/4,096/4,097-byte boundaries and Unicode/quoted/multiple
matches. Its baseline passes; the full637 compiler-source snapshot is retained.
Targeted emitter and new/prior positive-minimum CI targets compile. A
substring-only fast assertion was corrected to accept the separator's retained
mandatory-byte guards; failed proof and unchanged candidate/build archives
are preserved. Fresh validation passes 2,301,055 Count/span/all-capture screens,
all 637 compiler sources are byte-identical, and fresh route/guard/forcing
assertions and portable15 pass. The matched 392 / Count1,552 / composition48
campaign passes all 1,992 cells against promoted scalar after-evidence with
the unchanged 5% per-cell gate and frozen matched-path provenance. All 392
scalar target cells and all 48 composition cells are identical. Regexity1,344
contains 36 improvements, 1,287 identical cells and 21 increases (maximum
2.511078%); reference208 contains 36 improvements, 122 identical cells and
50 increases (maximum 0.472645%). Source identity is not instruction identity.
The contained floor128 has 15 improvements, 90 identical cells and 23 increases
(maximum 0.955458%). Its eight selected 4,097-byte cells have four improvements,
two identical cells and two one-instruction increases (maximum 0.196078%).
Sparse assignment at 4,096/4,097 now costs 185,124 / 126,092,858 instructions;
sparse separator at 4,097 improves from 248,099,936 to 123,003,310. Dense
assignment and separator at 4,097 improve from 17,670,121 / 1,221,721,252 to
8,795,772 / 605,684,318. Capture erasure roughly halves these long-band costs
but does not remove the NFA cliff; no stronger complexity bound, universal
speed claim or held-out coefficient follows. Floor128 SHA-256 is
`ffb077dfe658cb11907f3bb600ac78ab7ad59899ac47c32ec025bf2cb5a3d78a`;
all eight TSV hashes and actual partitions are retained in the promotion
manifests. The proof-only failed R1 remains separate from successful R2.

Count uses the direct Callgrind harness with collection toggled only inside
the exported, non-inlined `regexity_bench_count_measure_boundary` function.
The same boundary is measured with `--empty` and subtracted. Input creation,
reference regex compilation, and randomized process startup are outside
the region; whole-process subtraction was not stable for small Count calls.
Each cell is one cold public Count call in a fresh process; lazy setup
performed by Count itself remains included. These are not warmed throughput
measurements.
For immutable before/after comparisons, copy each archived binary in turn
to the **same executable pathname** before measuring, and verify its original
hash. Keep both archives and write separate result/provenance files; do not
overwrite a baseline. Matching only `argv[0]` is insufficient. Startup
allocations outside the named region can otherwise change haystack alignment
and produce apparent regressions in tiny unchanged Count calls. This protocol
does not relax the 5% per-cell gate.
The optional `GUNGRAUN_CALLGRIND_TOGGLE` harness variable leaves existing
whole-process campaigns unchanged when unset. The Count script requires
and verifies its own boundary symbol.

`PIKE_COUNT_ATTRIBUTION_BINARY` accepts an archived matched-profile binary
for before/after evidence. Metadata records its SHA-256, compiler, counter,
architecture, profile, revision, and tracked-diff hash. The tracked-diff hash
does not fingerprint untracked sources; retain the exact binary and source
snapshot for reproducibility. This campaign is evidence, not a calibrated
prediction or automatic promotion gate.

Tagged NFA execution without a specialized Count body now uses the existing
span-only walk and `count_spans` rather than maintaining capture histories
that Count discards. Direct programs emit a separate erased walker;
compact programs reuse their existing span interpreter. Find/capture
methods and independently selected Count bodies retain their previous
paths and guards. This does not optimize generic CPS Count or establish a
linear bound for repeated searches; Count complexity metadata is unchanged.

Pass `floor` as the second script argument to measure the separate 128-cell
guarded safety-floor campaign:

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/pike-floor-count.tsv floor
```

Its captured assignment/separator fixtures explicitly use the Rust dialect.
The inventory asserts the NFA floor and actual CPS/NFA dispatch boundary at
4,096 bytes; 4,096/4,097-byte inputs exercise opposite arms. These are
**banded controls**, not evidence of an unconditional NFA route. Selected
Count retains its original guarded, capture-producing `run_from` callback.
A direct erased long-arm experiment halved long-arm work but increased a
short-arm cell by 9.7%; dispatch simplification and separate frames did not
remove that regression, so that experiment was not promoted.

The separate `unbanded` scope evaluates unconditional captured NFA floors:

```bash
bash tools/expression-bench/pike_count_attribution.sh \
  tools/expression-bench/results/pike-unbanded-count.tsv unbanded
```

Its anchored fixed-width and partition-ambiguous loops assert an actual
unconditional NFA route. The 128 cells use 9/41/256/4,096-byte inputs,
including each fixture's shortest positive sample. Every scope additionally
checks the positive sample itself against all three generated public Counts.
These unsafe CPS shapes reject even an explicit CPS request: the
`requested-cps` variant records the actual NFA floor and CPS decline rather
than mislabeling it as CPS execution.
Typed internal Count emission distinguishes generic guarded counters from
independently selected kernels. Generic counters may iterate erased spans;
selected anchored kernels retain their length/prefix guards and single-match
algorithm while confirming through the NFA's span-only entry. Capture APIs
continue to use the tagged entry. This adaptation is not applied to a Count
band dispatcher or the CPS arm of a banded primary route.
The 128-cell anchored campaign preserves exact Count parity and has no
generated-code regressions. Positive selected calls decrease from
33,926 to 16,496 instructions (fixed-width ambiguity, 9 bytes) and from
94,896 to 54,890 (partition ambiguity, 41 bytes). Out-of-range selected
guards and forced-NFA span counters are unchanged. Restored banded and
default controls remain within the 5% envelope; the rejected banded
optimization is not part of this result.

### Bounded CPS scanner attribution

`bounded-cps-attribution` measures public Count for seven small structural
neighbors: negative/positive classes, multiple stop bytes, an optional
short class, end/word assertions, and an unbounded positive-class control.
Its inventory verifies actual unconditional CPS execution instead of
assuming that a forcing request was honored. The 84 cells cover four
regimes at 256/257/4,096 bytes, with separate positive-sample checks.
Each cell's native parity check has a 30-second deadline. The 257-byte
Unicode input deliberately ends with an ASCII byte, exercising byte
windows that would otherwise start inside a UTF-8 character.

```bash
bash tools/expression-bench/bounded_cps_attribution.sh \
  tools/expression-bench/results/bounded-cps-before.tsv
bash tools/expression-bench/bounded_cps_attribution.sh \
  tools/expression-bench/results/bounded-cps-after.tsv \
  tools/expression-bench/results/bounded-cps-before.tsv
```

`BOUNDED_CPS_ATTRIBUTION_BINARY` accepts an archived matched-profile
executable. Collection toggles around a unique, non-inlined Count boundary;
input/reference construction and startup are excluded, but cold setup
inside Count remains included. Metadata and the optional 5% baseline gate
follow the Pike campaigns. This cohort supplements, rather than replaces,
the long-input captured user-agent scaling evidence and the existing
selected/NFA/CPS controls. It is not a generic work-equation refit.

The validated finite-scanner revision passes 84 sibling, 512 Count-control,
and 16 long-input cells. Short prefixes retain a vector-sized scan, ASCII
ends are clamped directly, and single-byte/first-unit checks avoid scanner
overhead on short optional or insufficient runs. Scanned work is bounded
by `2 * max(32, max * unit_byte_width)`; continuation assertions still
receive the full input. Infinite and scan-free loops are unchanged.
Dense forced CPS user-agent Count at 32,768 bytes falls from 1,459,133 to
526,930 instructions (63.89%), while selected Count falls from 3,257,400
to 2,323,474 (28.67%). Maximum increases are 3.85% for siblings and 2.04%
for default controls. The end-anchored UTF-8 window correction is shared
by both sibling baselines; old partial matrices containing the hang are
not valid comparisons.

The subsequent ASCII backward-step screen passes the same 612-cell
incremental envelope against that finite-scanner revision. Dense selected
Count at 32,768 bytes decreases another 13.15% to 2,018,030 instructions;
forward forced CPS is unchanged. This does not close the combined
original-baseline envelope: the tiny end-anchored Unicode cell measures
164 versus the repaired original scanner's 156 instructions (5.13%).
Skipping the tested continuation byte alone did not close that gap.
The final loop-scoped revision closes both the original and incremental
envelopes across all 612 cells. Fast steps remain in backward confirmations,
manual reverse scans, and unbounded forward loops; finite forward loops
use their original helper. Original siblings peak at 3.85%, incremental
floor controls at 2.26%, and original default controls at 2.04%.
The existing direct CPS Count counter now remains selected for a regular,
polynomial, finite-width general CPS route rather than being preemptively
rewritten for hypothetical primary portability. Dense selected Count at
32,768 bytes measures 1,844,350 instructions, another 8.61% below the
ASCII-step screen; sparse selected Count measures 20,011 (40.24% below).
Non-regular validation bounds and portable collection for other primary
families are unchanged. The remaining sparse/dense scanner crossover is
an attribution target, not evidence for a generic backend refit.

### Expression loss benchmarks

`loss_cases.tsv` registers **one count benchmark per expression/regime pair**
for which a complete Rust-only sweep recorded a parity-matched wall-clock
Regexity loss to `regex` 1.13.1. The current snapshot contains **33,699
losing expression/regime pairs across 9,332 expressions** out of 16,728
corpus entries; 15,307 were accepted by both Rust-dialect engines. It
excludes rejected patterns, non-Rust-dialect comparisons, and **25
expressions whose runtime sweep timed out** (including partially measured
regimes, previously registered as 114 losses).
There were no measured answer mismatches. A wall-clock loss is a candidate
for, not proof of, a deterministic instruction loss. Refresh the list after
each new complete sweep of a changed engine:

```bash
python3 tools/expression-bench/loss_cases.py \
  --refresh tools/expression-bench/results/current/runtime.ndjson
```

Measure the registered benchmarks in bounded shards, with the same
empty-subtracted Callgrind instruction metric as the other instruction
matrices. The script compiles each batch through `expression-runner`, checks
answer parity before profiling, and writes the measured instruction deficit
for each expression. `--start` is an offset into `loss_cases.tsv`; omit
`--limit` to measure all remaining entries. Give shards distinct output paths:

```bash
python3 tools/expression-bench/loss_cases.py --list --limit 16
python3 tools/expression-bench/loss_cases.py --start 0 --limit 16 \
  --output tools/expression-bench/results/loss-0.tsv
```

Each benchmark retains its original corpus index and input regime so an
improvement or a new loss can be traced back to `expressions.json`. This is
an optional, sharded corpus suite, not an addition to the 303-case
default-dispatch performance baseline. It is also registered as the optional
`corpus_losses` suite in `instruction_baseline.py`; measure it explicitly with
`--suite corpus_losses`, or use `REGEXITY_CORPUS_LOSS_START` and
`REGEXITY_CORPUS_LOSS_LIMIT` to bound a direct `corpus_losses.sh` run. The
default six-suite 303-case score is unchanged.

## B5: reducing a differential performance loss

`reduce.py` shrinks a Rust-compatible pattern and its haystack together to the
smallest pair that still reproduces a measured Regexity-versus-`regex`
instruction loss, so a large real-world outlier becomes a small, permanent
fixture instead of a workload nobody can read. It is a delta-debugging
(`ddmin`) reducer with a performance-preserving oracle: a candidate is only
accepted when both engines still accept the pattern, both still report the
same match count (answer parity), and Regexity still retires at least
`--min-deficit` more Callgrind-counted instructions than `regex` (optionally
also at least `--min-ratio` times as many) across `--repeats` Gungraun runs.

It reuses the repository's own performance tooling rather than a bench-only
matcher path: `build.rs`'s `EXPRESSION_BENCH_AD_HOC_PATTERN` compiles exactly
one candidate through the same compiler entry point every corpus expression
uses; `expression-runner --measure regexity|regex --operation
is-match|find|captures|count --haystack-file` is both the
cheap answer-parity check and the exact workload
`crates/regexity/benches/command_gungraun.rs` wraps; and
`crates/regexity/benches/gungraun_measure.sh`'s `gungraun_instructions` is the
same Callgrind-counting primitive `regime_matrix.sh` and
`backend_attribution.sh` already use.

`rotating_operation_matrix.sh OUTPUT_DIRECTORY` rotates a bounded corpus shard
through all four operations and publishes empty-subtracted competitive counts.
`backend_envelope.sh OUTPUT_DIRECTORY` compiles every backend reported eligible
by each operation's authoritative portfolio, measures each forced lowering,
and classifies every cell as `dominates`, `planner-defect`, or
`implementation-gap` from the measured lower envelope.
The empty mode emits only a newline after constructing the engines and input,
so its formatting cost cannot exceed a very cheap search's result formatting;
both engines still use the same mode arguments and result format.
Set `EXPRESSION_BENCH_INDEXES=2858,6802` on either command to measure specific
corpus indexes instead of the rotating curated shard.
Set `REGEXITY_CORPUS_REGIMES=literal-dense,a-run-65536` to override the
default `ascii-prose,literal-sparse` haystack regimes.
For local measurement without rebuilding the unrelated `command_gungraun`
bench and its dependencies, set
`GUNGRAUN_COMMAND_HARNESS="$PWD/tools/expression-bench/direct_callgrind_command.sh"`.
It reads the same command/argument environment and reports Callgrind's
retired instruction count to the existing empty-subtraction scripts.

The exact command to reduce a real outlier recorded by a sweep (see
`results/outliers.json` for the `index`/`regime` pair of a Rust-compatible
loss):

```bash
tools/expression-bench/reduce.py --index 3839 --regime literal-dense
```

Or start from an arbitrary pattern and haystack directly:

```bash
tools/expression-bench/reduce.py --pattern 'foo[0-9]+bar' --haystack-file seed.txt
```

Useful controls:

- `--min-deficit N` (default 100) is the minimum
  `regexity_instructions - regex_instructions` a candidate must keep to
  survive reduction.
- `--min-ratio X` (default 1.0, disabled) additionally requires
  `regexity_instructions / regex_instructions >= X`.
- `--search-repeats N` (default 1) bounds Gungraun runs per candidate while
  searching; Callgrind counting is deterministic for a fixed binary and
  arguments, so more than one is rarely needed until the final check.
- `--repeats N` (default 3) is the higher-confidence repeat count for the
  final verification pass only, after the pattern and haystack have both
  stopped shrinking.
- `--max-rounds N` (default 6) bounds how many haystack/pattern alternation
  rounds `ddmin` runs before giving up on further shrinking.
- `--output PATH` (default `results/reduced.json`) is where the minimized
  `pattern`, `haystack` and final instruction counts are written as JSON;
  `-` writes to stdout only.

Nothing here is randomized: `ddmin` is deterministic given the same seed and
flags, so a reduction is exactly reproducible.

`reduce.py` only ever handles patterns both Regexity's Rust dialect and the
`regex` crate accept (B5's own "Rust-compatible" precondition); a pattern
either engine rejects fails the reduction predicate immediately rather than
being silently skipped.

Once a reduction stabilizes, promote it into a permanent fixture in
`crates/regexity/benches/reduced_regressions.rs` (see that file's module doc)
and verify the whole fixture set, including the two families already linked
to `regime_matrix.rs`'s own deterministic tier, with:

```bash
crates/regexity/benches/reduced_regressions.sh --gate
```

Reducer-mechanics tests (the `ddmin` algorithm, the deficit/ratio acceptance
arithmetic, the haystack/pattern alternation loop, and CLI argument parsing)
are pure Python and need neither cargo, Gungraun, mutation testing, nor Miri:

```bash
python3 tools/expression-bench/test_reduce.py
```
