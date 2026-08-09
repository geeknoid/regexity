# `regexity_fuzz_tests`

Differential fuzzing for `regexity`, using [Bolero](https://github.com/camshaft/bolero).

## Why the design looks unusual

`regexity` compiles a pattern into straight-line Rust **at build time**. A
runtime fuzzer therefore *cannot* synthesise a new pattern — by the time Bolero
is running, every matcher has already been compiled.

So the two axes are split:

| Axis | Generated | By |
|---|---|---|
| Pattern | build time | `build.rs` + `gen.rs`, from a fixed seed |
| Haystack | run time | Bolero, plus fixed corpora at 24 and 256 bytes |

`build.rs` emits a pool of compiled matchers; Bolero fuzzes
`(pattern_index, haystack)`. The index selects among the pooled patterns, so the
joint space is still explored — the pattern axis is *sampled* rather than
mutated.

Results are diffed against eight oracles:

* **`regex`** — in-process, for the shared feature surface, over both `&str` and
  `&[u8]` haystacks.
* **regexity itself, with AST reduction disabled** — every pattern is compiled
  twice, once with `reduce.rs` running and once without. Reduction is an
  optimization, so the two must agree on every field of the snapshot. This is the
  only oracle that needs no second engine, so it is the only one that covers
  *every* generated pattern rather than the subset some other engine can also
  express, and it is the only one that targets the rewrites directly rather than
  hoping a corpus case reaches one.
* **regexity itself, with the emit-stage search heuristics disabled** — the
  sibling of the above over the pipeline's other optimization seam. Reduction
  decides *what* is matched; prefilter selection, the reverse inner-literal
  walk, the trailing class-pair anchor, start analysis and leading-run fusion
  decide *where* matching is attempted. Their failure mode is quieter: a
  prefilter chooses which positions may be skipped unexamined, so one that skips
  a position a match begins at reports "no match", which is exactly what a
  non-matching haystack looks like. Covers every generated pattern, for the same
  reason.
* **`fancy-regex`** — in-process; a backtracking engine, for the constructs
  `regex` cannot express (lookaround, backreferences, atomic groups, possessive
  quantifiers). It is a **stand-in**, and the distinction matters: the pool it
  checks is compiled in `Dialect::Pcre`, but `fancy-regex` is a third-party Rust
  backtracker rather than PCRE, and the two may legitimately differ exactly where
  PCRE is peculiar — possessive quantifiers, conditionals, and the empty-loop and
  backtracking-limit conventions. A real `pcre2` oracle would need a C toolchain
  in every CI image and on every contributor's machine, which is a heavier
  dependency than this pool is worth. So the substitution is recorded instead:
  `external::oracle_for` gives every dialect an `Oracle` value naming what
  actually answers for it, that value is printed in every failure report, and
  `tests/oracle_provenance.rs` holds it against an exhaustive match over
  `Dialect`, so a new dialect cannot be added without someone saying what checks
  it. Read a `Pcre` disagreement as “regexity and `fancy-regex` differ”, never as
  “PCRE says otherwise”.
* **CPython**, **Node**, **.NET** and **Java** — as subprocesses
  (`src/external.rs`), which is the only way to confirm that the `Python`,
  `JavaScript`, `DotNet` and `Java` dialects really behave as those engines do.
  CPython and Node are driven by a source string on the command line; `dotnet`
  has no `-e`/`-c` equivalent, so its driver is a checked-in project under
  `oracles/dotnet/`; `java` takes the middle road, since the JDK 11 source
  launcher runs `oracles/java/Oracle.java` directly and compiles it in memory,
  giving a single checked-in file with no build artefact to keep fresh. Java has
  no JSON in its standard library, so that driver hand-rolls the parser and the
  serializer rather than acquiring a build tool to fetch one.

There is a byte pool compiled in **byte mode** (`&[u8]` haystacks, oracled by
`regex::bytes::Regex`) at a quarter of the per-flavor count. It is small on
purpose: every pattern is a separate compiled matcher and the reduce twin already
doubles the build, so a full-size byte pool would cost more than the marginal
coverage is worth — the exhaustive byte coverage lives in the parity corpus. Its
haystacks include ill-formed UTF-8 in every shape (lone continuation byte,
truncated leads, overlong encodings, surrogate halves), which is the whole reason
byte mode exists and which no `&str` pool can reach.

A further pool runs **right to left** (`.right_to_left(true)`, `Dialect::DotNet`),
also at a quarter of the per-flavor count. It is the one pool with *no external
oracle*: neither `regex` nor `fancy-regex` has a right-to-left mode, and the .NET oracle
is driven forward-only, so there is nobody to differentially test against. Its cases are therefore a separate type,
`RtlCase`, which deliberately has no oracle methods — the absence of an oracle is
a fact the compiler enforces rather than a comment someone has to read, and its
reports carry the same `Oracle::Unoracled` stamp that names why. What it
checks instead is **reduce parity**: the reduced and unreduced compilations of
the same pattern must agree. That is the shape of the defect it exists for
(`c43434b`, where the atomicity passes reasoned in pattern order rather than
execution order and `a\w*` matched nothing right-to-left), and it needs no oracle
because both sides are ours.

Each pool is generated and compiled in the dialect its oracle implements, and a
coverage assertion fails the build if a pool mostly stops compiling. All of them
run by default, with the subprocess sweeps skipping cleanly when the interpreter is
absent; only the watchdog self-test is `#[ignore]`d, because it aborts the
process on success.

## Controlling the pattern pool

Two environment variables, both read by `build.rs`:

| Variable | Default | Effect |
|---|---|---|
| `REGEXITY_FUZZ_PATTERNS` | 120 per flavor (480 `&str` + 30 byte-mode + 30 right-to-left) | Patterns generated per flavor. Each becomes **two** compiled matchers — one reduced, one not — so build time rises roughly linearly at twice the slope. |
| `REGEXITY_FUZZ_SEED` | 1 | Seeds the generator. |

The two axes are independent, and `tests/pool.rs` pins that they stay so:

- Raising `REGEXITY_FUZZ_PATTERNS` is a strict **superset** — each flavor draws
  from a single stream in sequence, so the existing patterns keep their indices
  and new ones are appended. A failure found at index `k` in a deep sweep is the
  same case at index `k` in a shallow one.
- Raising `REGEXITY_FUZZ_SEED` by **any** amount gives a fresh pool. The seed is
  avalanched into the stream rather than added to the index, so `SEED=2` and
  `SEED=1` share only the handful of patterns short enough to recur by chance.

This was not always true: patterns used to be keyed on `seed + index`, which made
the two interchangeable and left `SEED=7` sharing 114 of its 120 patterns with
`SEED=1`. Anyone who bumped the seed a little and found nothing had learned
nothing.

Both values are compiled into the pool and printed with every mismatch and every
watchdog abort, so a failure is reproducible from its report alone.

They reproduce *our* side of the comparison. The other side is a dependency:
`regex` and `fancy-regex` are the differential oracles, and a patch release of
either can move an answer on a commit that touched nothing -- or, worse, become
more permissive and silently reduce detection with no signal at all. So
`Cargo.lock` is tracked, dependabot moves it deliberately in a reviewable
commit, and the report prints the resolved oracle versions beside the two
`REGEXITY_FUZZ_*` values.

## Running it

```sh
# Fast property run; part of `cargo test --workspace`.
cargo test -p regexity_fuzz_tests

# The backtracking targets are part of the default run too; nothing is ignored
# except the watchdog self-test (see below).

# A longer property run, same harness.
BOLERO_RANDOM_ITERATIONS=200000 cargo test -p regexity_fuzz_tests

# A larger pattern pool. Each pattern is a separate compiled matcher, so raising
# this raises build time roughly linearly. Raising it is a strict superset: the
# existing patterns are unchanged and new ones are appended.
REGEXITY_FUZZ_PATTERNS=1000 cargo test -p regexity_fuzz_tests

# An independent pool. Any seed change gives one; it need not be large.
REGEXITY_FUZZ_PATTERNS=1000 REGEXITY_FUZZ_SEED=2 cargo test -p regexity_fuzz_tests

# The pool derivation itself, checked without compiling or running a matcher.
cargo test -p regexity_fuzz_tests --test pool

# The growth sweep: every pooled pattern grown on its own worst haystack, looking
# for super-polynomial backtracking. Off by default because it measures wall
# time and wants a quiet machine; `sweep.sh` sets it.
REGEXITY_GROWTH=1 cargo test -p regexity_fuzz_tests --release --test growth -- --nocapture

# Coverage-guided fuzzing with shrinking (needs `cargo install cargo-bolero`).
# The extra engine args are belt-and-braces with the built-in watchdog.
cargo bolero test -p regexity_fuzz_tests differential_against_regex \
    --timeout 10 --engine-args "-rss_limit_mb=2048"
```

## The growth sweep

Everything else here asks whether a matcher gives the *right* answer. `src/growth.rs`
asks whether it gives one *in time*, which needs a different search: a blowup is a
property of a (pattern, haystack) pair, and it is found by growing the haystack
rather than by comparing against an oracle.

Three design points, each of which cost something to learn:

* **The signal is a fitted exponent, not a duration.** A wall-time threshold measures
  the machine as much as the matcher, so it is either flaky or useless. The *order* of
  growth is machine-independent: doubling the input multiplies a quadratic by 4 and a
  quartic by 16, and no amount of scheduler noise turns one into the other.
* **`O(n^2)` is the floor, not a defect.** An unanchored search tries every starting
  position and each start can cost `O(n)` even when every loop is atomic. The limit is
  `n^3`, which leaves a full order of margin.
* **Haystacks are searched, not just lengths.** The pattern that motivated this took
  307 µs on `"aaa…"` and about 5 s on a run of `b` — at the same length. Growing one
  arbitrary haystack finds nothing, so a seed is chosen from the pattern's own
  alphabet by screening, and only the worst is grown.

A step counter would be a better signal than time, and there is nowhere to put one:
`regexity` compiles to straight-line Rust with no interpreter loop, so counting would
mean emitting a counter into every generated function — changing the code the
instrument exists to measure, and moving the code-size gate.

An exponential pattern cannot be measured around, because one `eval` is a single
un-interruptible call — `(?:([ab]+)\1)+c` answers in 4.9 ms at 32 bytes and takes 395
*seconds* at 64. The watchdog is the only thing that can end one, so `time` enters a
guard per evaluation; a breach aborts naming both the pattern and the length.

## Checking a target is not vacuous

The usual way to show one of these sweeps earns its build time is to sabotage the
compiler, re-run the sweep, and watch it fail. That works, but this crate has a
trap in it worth knowing about.

`build.rs` names its own `rerun-if-changed` paths, and naming *any* of them
replaces cargo's default "rerun when anything in the package changed" rule. The
obvious two — `build.rs` and `gen.rs` — do not cover the thing the script
actually invokes, which is the `regexity` proc macro. So the script also declares
the `regexity` and `regexity_macros_impl` source trees; without those lines a
broken reduction leaves the pool holding the matchers it was built with, the
sweep re-runs the *old* generated code, and the sabotage appears to prove the
test catches nothing when in truth it was never given the chance. If you add a
dependency of the generated code, add it there too.

Sabotage also has to be aimed at the pool that covers it. The right-to-left pool
is 30 patterns by default and the reverted `c43434b` defect needs a fairly
elaborate one to surface — reverting it fails `corpus_sweep_rtl_reduce` at
`REGEXITY_FUZZ_PATTERNS=400`, not at the default. That is the deep sweep doing
the job it exists for; the default pool is a regression tripwire, not a search.

## Varying the pool

The default pool is deliberately fixed: `REGEXITY_FUZZ_SEED` is 1 and
`REGEXITY_FUZZ_PATTERNS` is 120, so `cargo test --workspace` compiles the same
patterns every time. That makes the default run a *regression* suite — fast,
deterministic, and reproving known ground. It finds nothing new on its own.

Finding new things is `sweep.sh`'s job:

```sh
./crates/regexity_fuzz_tests/sweep.sh          # today's pool, 500 patterns/flavor
./crates/regexity_fuzz_tests/sweep.sh 7        # a specific seed
REGEXITY_FUZZ_PATTERNS=1000 ./crates/regexity_fuzz_tests/sweep.sh
```

It seeds from `date -u +%Y%m%d`, so consecutive days draw independent pools;
`consecutive_daily_seeds_give_independent_pools` in `tests/pool.rs` pins that,
including across the month and year boundaries where the date encoding jumps.

**Why the rotation is not inside `build.rs`.** Cargo re-runs a build script only
when one of its declared inputs changes, and there is no way to declare the wall
clock as an input. A date-derived *default* seed would therefore be read once,
baked into the compiled pool, and never revisited — it would appear to rotate
while actually freezing whichever day the pool was first built on, and it would
make failures harder to reproduce into the bargain. That is strictly worse than
an honestly fixed default. So the clock is consulted from outside, where one
exists.

Scheduling the sweep is the part still missing, and it needs CI that this
repository does not yet have. Until then it is a command someone runs.

## Keeping it from eating the machine

This matters more than usual here. Neither engine is linear-time — `regexity`
offers **no linear-time guarantee by design** (see "Consequences of the design"
in `docs/DESIGN.md`) and
`fancy-regex` backtracks — so a generated pattern like `(a+)+b` costs time
exponential in the haystack length. An earlier unbounded version of this harness
reached **36 GB RSS** and took the machine down with it.

Protection is layered, because no single mechanism covers every case:

| Layer | Guards against | Where |
|---|---|---|
| Depth cap (3) + node budget (24) | pattern size explosion | `gen.rs` |
| Repetition bounds capped at 3 | blowup from large counted repeats | `gen.rs` |
| No quantified group containing an *unbounded* quantifier or an alternation | the `(x+)+` / `(a\|a)+` / `(?:\p{Ll}+){1,3}` catastrophic shapes | `gen.rs` |
| Bounded nesting admitted, one level deep with small counts | keeps `(?:X{c,d}){a,b}` reachable -- the only route to the loop-over-loop merge in `reduce.rs` -- without letting counts multiply | `gen.rs` |
| At most 2 unbounded quantifiers per pattern | superlinear cost from several `*`/`+` over the same alphabet concatenated, e.g. `[[:alpha:]]+(?:(?:0\|a+)a*)` | `gen.rs` |
| Haystack capped at 24 bytes | exponential cost in input length | `src/lib.rs` |
| Long sweeps capped at 256 bytes, and only where the oracle is linear-time (`regex`) or is regexity itself | reaching the SIMD main loops without handing a backtracking oracle a long input | `src/lib.rs`, `tests/fuzz.rs` |
| `backtrack_limit` on the oracle | `fancy-regex` runaway | `src/lib.rs` |
| Bolero `with_max_depth` / `with_iterations` | unbounded input generation and run length | `tests/fuzz.rs` |
| Watchdog: 5 s per case, 2 GiB RSS | anything the above failed to anticipate | `src/watchdog.rs` |

The **haystack cap** is the most effective structural guard, since backtracking
cost is exponential in input length. The **watchdog** is the backstop: it prints
the offending pattern and haystack, then aborts. Aborting is deliberate — a
thread spinning inside a matching loop has no yield point and cannot be
cancelled cooperatively, so whole-process termination is the only reliable
response.

Critically, the watchdog runs under plain `cargo test`. libFuzzer's `-timeout`
and `-rss_limit_mb` only apply under `cargo bolero`, which would leave the
common path unprotected.

To confirm the guard still works after changing limits or the generator:

```sh
cargo test -p regexity_fuzz_tests --test fuzz -- --ignored watchdog_fires
```

Expect a `case timeout` banner naming the pattern, then SIGABRT. A clean pass
means the watchdog has silently stopped working.

## What is deliberately not generated

Constructs that hit *known* divergences are excluded at generation, so they do
not drown out new findings. This list is the record; the exclusion sites are
commented in `gen.rs` and `src/lib.rs`. Divergences that constrain the *oracles*
rather than the generator are under "Oracle limitations" below.

* `$` — backtracking pool only, whose `Pcre` dialect matches before a trailing
  line terminator. The `regex`-compatible pool generates it, because
  `Dialect::Rust` gives `$` the end-of-text meaning `regex` uses.
* `{0}` / `{0,0}` — `regex` drops a trailing zero-quantified group, changing
  capture arity.
* Quantified capture groups — the final-iteration capture span of an
  empty-capable group differs by design; see "Differential parity testing" in
  `docs/DESIGN.md`.
* Backreferences to a still-open group (`(\1a)`) — a three-way dialect split,
  now resolved per dialect but still excluded so the pool's
  behaviour does not depend on which dialect it was generated under.
* Characters exercising the `\w` and case-folding gaps found by this harness.

All of these remain covered by the pinned parity corpus in `regexity_differential_tests`;
they are excluded from *fuzzing*, not from testing.

## Invariants any change to the harness must preserve

Three things must be reconciled before an out-of-process verdict is comparable.
Each is load-bearing: dropping one silently turns real mismatches into noise, or
noise into false findings.

* **Offset units.** `regexity` reports UTF-8 byte offsets, CPython code-point
  offsets, and JavaScript and .NET UTF-16 code-unit offsets.
  `external::to_byte_offset` translates them.
* **Iteration protocol.** The Rust `regex` crate, which `regexity` follows, drops
  an empty match butted against the end of the previous match; JavaScript and
  CPython both report it, and CPython additionally retries the *same* position
  for a longer match. The drivers therefore re-implement the scan rather than
  filtering `finditer` / `matchAll`.
* **Astral characters under Node, .NET and Java.** A `RegExp` without the `u`
  flag matches per UTF-16 code unit, so `\D{2}` matches the two halves of one
  astral character; a .NET `string` and a Java `String` are UTF-16 and behave the
  same way. `regexity` matches over `char`s and cannot express that, so such
  cells are declined rather than compared.
* **Capture groups under Java, out of an atomic group.** `java.util.regex` does
  not unwind capture groups when it backtracks out of an atomic group or a
  possessive quantifier, so `"(?>(a))x|ab"` over `"ab"` reports group 1 as
  `[0,1)` while the otherwise identical `"(?:(a))x|ab"` reports it unset. PCRE,
  .NET and `regexity` all reset it, and `regexity` will not copy the wart, so the
  Java oracle's *capture* verdict is dropped for patterns containing `(?>` or a
  possessive quantifier — `is_match`, `find` and `find_iter`, which is where the
  atomicity rules actually live, are still compared. See `java_leaks_captures`
  in `tests/fuzz.rs`.
* **Build chatter on stdout.** `dotnet run` builds before it runs, and
  `--verbosity quiet` silences MSBuild's progress but not compiler warnings, which
  land on stdout ahead of the response. `evaluate` therefore reads the *last*
  non-empty line rather than the whole stream.

## Oracle limitations

`fancy-regex` is not trusted in two areas. Both are handled structurally — the
generator cannot produce the triggering shapes — rather than by ignoring targets,
so neither costs any coverage of the constructs the pool exists to exercise.

| Area | Constraint |
|---|---|
| Variable-length lookbehind | `fancy-regex` does not appear to explore every length, so it can report a match a correct engine rejects. The backtracking pool is generated under `Dialect::Pcre`, whose bounded-lookbehind rule rejects the unbounded patterns that trigger it. |
| `swap_greed` inside possessive/atomic constructs | `fancy-regex` leaves an inner `??` lazy under `(?U)`, disagreeing with PCRE2. The backtracking pool does not sample `swap_greed`; the `regex`-oracled pool still covers the flag. |

**Triage rule.** Any *future* mismatch reported by `fancy-regex` alone must be
checked against a third engine — PCRE2 via `grep -P`, or Node — before being
believed. Both entries above were resolved this way, and in both cases `regexity`
was correct.
