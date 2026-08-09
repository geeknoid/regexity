# Regexity Design

How `regexity` is put together: the major functional blocks, what each is
responsible for, and how they compose. This describes the *logical* design, not
the file layout — read it to understand why the pieces exist and how a pattern
becomes a matcher, not to find a particular function.

## Contents

- [The central idea](#the-central-idea)
- [The trust model](#the-trust-model)
- [Build time: the compiler](#build-time-the-compiler)
  - [Dialect — choosing the language](#dialect--choosing-the-language)
  - [Parser — syntax to tree](#parser--syntax-to-tree)
  - [Character classes — the set algebra](#character-classes--the-set-algebra)
  - [Reduce — making the tree cheaper](#reduce--making-the-tree-cheaper)
  - [Emit — the CPS transform](#emit--the-cps-transform)
- [Run time: the support library](#run-time-the-support-library)
  - [The `Regex` trait is the seam](#the-regex-trait-is-the-seam)
  - [`Haystack` — one engine, two input types](#haystack--one-engine-two-input-types)
  - [The search layer](#the-search-layer)
- [Composite features](#composite-features)
- [Sans-io push matching](#sans-io-push-matching)
- [Unicode](#unicode)
- [Validation architecture](#validation-architecture)
- [Consequences of the design](#consequences-of-the-design)
- [Module size, and the one file that ignores it](#module-size-and-the-one-file-that-ignores-it)
- [Documentation conventions](#documentation-conventions)
- [Adversarial instruction campaign](#adversarial-instruction-campaign)
- [Measured and declined](#measured-and-declined)
- [A wide alternation dispatches on its first byte](#a-wide-alternation-dispatches-on-its-first-byte)
- [A DFA tier, determinized at build time](#a-dfa-tier-determinized-at-build-time)
  - [Why determinizing at build time is an advantage rather than a hazard](#why-determinizing-at-build-time-is-an-advantage-rather-than-a-hazard)
  - [Two passes, because a DFA forgets its path](#two-passes-because-a-dfa-forgets-its-path)
  - [Mirroring reverses nodes; it cannot reverse bytes](#mirroring-reverses-nodes-it-cannot-reverse-bytes)
  - [A state carries what came before it](#a-state-carries-what-came-before-it)
  - [The alphabet is compressed, and the conditions are part of it](#the-alphabet-is-compressed-and-the-conditions-are-part-of-it)
  - [What it refuses](#what-it-refuses)
  - [How the construction is checked](#how-the-construction-is-checked)
  - [Choosing the tier: what the table has to beat](#choosing-the-tier-what-the-table-has-to-beat)
  - [Emitting the table](#emitting-the-table)
  - [What may be baked, and why that was the hard part](#what-may-be-baked-and-why-that-was-the-hard-part)
  - [What still keeps the corpus out](#what-still-keeps-the-corpus-out)

---

## The central idea

Every general-purpose regex library treats the pattern as *data*: a string
parsed, analysed and compiled into an automaton or bytecode at run time, then
interpreted against a haystack. `regexity` treats the pattern as *code*. The
pattern is a compile-time constant, so all of the analysis happens once during
the build, and what ships is ordinary Rust specialized to that one pattern.

**There is no regex engine at run time.** Nothing in the shipped binary can parse
a pattern, and there is no automaton to interpret. A matcher is a handful of
small functions that call each other.

```mermaid
flowchart LR
    subgraph BUILD["Build time (regexity_macros_impl)"]
        P["Pattern string<br/>+ options"] --> D[Dialect]
        D --> PA[Parser]
        PA --> AST[Node tree]
        AST --> R[Reduce]
        R --> E[Emit]
    end
    E -->|Rust source| G["Generated matcher<br/>(a type + private fns)"]
    subgraph RUN["Run time (regexity)"]
        G --> T["Regex trait"]
        H["Runtime library:<br/>search driver, prefilters,<br/>SIMD, Unicode helpers"] --> T
        T --> U[Caller]
    end
```

Everything left of the arrow happens once, during `cargo build`. Everything right
of it is what the user's program executes.

### Two front ends, one compiler

The pattern can enter through the `regex!` / `regex_set!` procedural macros, or
through a `build.rs` calling `RegexBuilder` under the `codegen` feature. These
are **two front ends over the same compiler** — the macro is a thin syntactic
wrapper that translates macro arguments into builder calls.

This is why the compiler lives in its own crate. A `proc-macro = true` crate can
only export macros, so it cannot offer the pipeline as a normal function that a
build script could call. Splitting the pipeline into a plain library
(`regexity_macros_impl`) that produces a `TokenStream` lets both front ends reach
it, and guarantees the two paths cannot drift apart, because there is only one
implementation to drift.

---

## The trust model

**Regex patterns are trusted developer input.** A pattern is source code: a
developer writes it, reads it in review, and commits it, exactly like the
function it sits in. This holds at *every* entry point — the `regex!` macro
obviously, but equally `RegexBuilder` on the `codegen` path, even though that one
runs the pipeline at run time rather than at compile time. A build script calling
`RegexBuilder` is still a developer's own code compiling a developer's own
pattern.

Two consequences worth stating, because they otherwise get rediscovered:

- **The parse → reduce → emit pipeline is not an attack surface.** It may assume
  well-intentioned input. A pattern that makes the compiler slow, or that trips
  an internal invariant and panics, is a bug to fix on its merits — not a denial
  of service. Panicking on a detected internal inconsistency is therefore the
  correct behaviour, not a vulnerability.
- **Pathological backtracking is a performance cliff, not a DoS.** It is a real
  defect and it is tracked as one, because a developer who writes an innocent
  pattern deserves not to fall off a cliff. But it is bounded by what that
  developer wrote, so it is prioritised as a correctness and performance problem
  rather than a security one.

**Haystacks are the opposite**, and the distinction is the whole point. Input
being searched is untrusted and arbitrary: any byte sequence, any length,
adversarially chosen. The engine must not panic, must not read out of bounds, and
must not require the caller to pre-validate. This is why `Haystack` is sealed over
exactly two types, why the byte engine never assumes UTF-8, and why the streaming
`push` API bounds its own window rather than trusting the producer.

So: **trusted pattern, untrusted haystack.** Where those two meet is where the
care goes.

---

## Build time: the compiler

Five blocks in sequence. Each establishes an invariant the next one relies on.

```mermaid
flowchart TD
    S["Pattern + options"] --> DI["<b>Dialect</b><br/>which constructs exist,<br/>what they mean"]
    DI --> PR["<b>Parser</b><br/>recursive descent"]
    PR --> ND["<b>Node tree</b><br/>+ CharClass algebra"]
    ND --> UP["<b>Unicode resolution</b><br/>bake p-properties to ranges"]
    UP --> RD["<b>Reduce</b><br/>coalesce, specialize,<br/>make atomic"]
    RD --> EM["<b>Emit</b><br/>CPS to Rust"]
    EM --> OUT["TokenStream"]
```

### Dialect — choosing the language

Every regex engine implements a slightly different language. They disagree on
which constructs *exist* (backreferences, lookbehind, atomic groups) and on what
some shared constructs *mean* (`$`, `\w`, `\b`). A pattern copied from one
engine's documentation into another will sometimes fail to compile — and, far
worse, will sometimes compile and quietly match something else.

`Dialect` makes that choice explicit and resolves it entirely at build time.
Selecting a dialect picks a coherent bundle of answers to every such question at
once, expressed as a `DialectProfile` of capability and semantic flags that the
parser consults. Supporting several dialects therefore costs nothing at run time:
the profile is gone by the time code is emitted.

The default is deliberately the most restrictive one. The base profile is named
`linear` and disables backreferences, lookahead and lookbehind; richer dialects
switch capabilities *on* individually. A newly added axis defaults to "not
supported" and has to be enabled deliberately, so the failure mode of adding a
feature is a compile error rather than a silent semantic change.

This block is the reason the whole design can offer per-pattern guarantees: the
language a pattern is written in is known statically, so its properties are too.

### Parser — syntax to tree

A hand-written recursive-descent parser with the conventional precedence —
alternation `|` binds loosest, then concatenation, then quantifiers, then atoms.
It consults the dialect profile at every decision point where engines disagree,
so a construct the dialect does not support becomes a compile error naming it,
rather than being parsed as something else.

Its output is a `Node` tree: literals, character classes, concatenations,
alternations, loops, captures, atomic groups, lookaround, backreferences,
conditionals and anchors.

### Character classes — the set algebra

Classes are modelled as sets of inclusive code-point ranges, with negation,
built-in shorthands (`\w`, `\d`, `\s`), and the set operations different engines
spell differently (`[a-z&&[^aeiou]]`, `[a-z--[aeiou]]`, .NET's `[a-z-[aeiou]]`).

Keeping classes as an explicit algebra rather than as syntax is what lets later
stages ask questions about them — *are these two classes disjoint?*, *is this
class ASCII-decidable?* — which is what the reducer and the scan-strategy
selection are built on.

### Reduce — making the tree cheaper

A bottom-up rewriting pass. The transformations fall into two groups.

**Simplification**, which shrinks the tree and enables better code:

- adjacent literals coalesce into single multi-character nodes;
- adjacent compatible loops merge, and counts multiply through nesting;
- alternations factor out a common prefix, and single-character branches merge
  into one class (`a|b|c` becomes `[abc]`);
- loops over a single character unit become a specialized `SingleLoop`, which is
  the form the vectorized scanners can consume.

**Auto-atomicity**, which is the pass that matters most for worst-case
behaviour. A greedy loop is rewritten as *atomic* — barred from giving back
characters — whenever giving them back could not possibly help, which is decided
by asking whether the loop's first-character set is disjoint from what follows
it. `\d+` followed by a non-digit can never benefit from surrendering a digit, so
it is compiled as a straight scan with no backtrack points at all.

This is what defuses the classic catastrophic patterns: `(a+)+b`, `(a|aa)+a` and
`(\w+\s?)+$` all answer in microseconds where engines without this pass hang. The
pass is a **local, best-effort** rewrite, not a proof: when the first-sets
overlap it declines, and nothing currently certifies that the declined cases are
safe.

A repeated body normally has two possible successors: its next iteration and
whatever follows the outer loop. When the outer loop ends the entire pattern,
only the next iteration can consume another character, so the pass uses the
body's leading set as the follow set for loops inside that body. Combined with
exact ASCII-range-versus-builtin disjointness, this makes the `[a-z]+` and `\s*`
inside `(?:[A-Z][a-z]+\s*){10,100}` atomic. The capitals mirror drops from
980,309 to 710,970 isolated instructions (27.5%), and repeated exact rebar runs
are at least 1.8x faster than `rust/regex`. If anything follows the outer loop,
the pass declines this proof because both continuations would have to be
considered.

One interaction is worth knowing: a captured group's value can be observed by a
later backreference, so when a pattern contains a backreference anywhere, loops
containing captures keep their ability to backtrack. Dialects without
backreferences — including the default — can never hit that restriction.

### Emit — the CPS transform

The emitter turns the reduced tree into Rust in **continuation-passing style**.
Each node becomes a function that matches itself at a position and, on success,
**tail-calls its statically known continuation**. Failure is `None`.

```mermaid
flowchart LR
    A["sloop_3<br/>\d{3}"] -->|success: pos+n| B["one_2<br/>'-'"]
    B -->|success: pos+1| C["sloop_1<br/>\w+"]
    C -->|success| D["accept_0"]
    B -.->|"None"| A
    C -.->|"None"| B
    D -.->|"None"| C
```

The consequence is that **backtracking needs no machinery**. There is no
explicit stack, no saved-state structure, no scheduler: an alternative that fails
returns `None`, and control lands back in the caller, which tries the next
alternative. The call stack *is* the backtracking stack, and because every
continuation is known statically, the optimizer can inline the whole chain.

Positive ASCII literals and classes read one byte directly even for `str`
matchers. A high byte cannot satisfy such a unit, so decoding its Unicode scalar
would only prove a result already known; successful ASCII bytes are one-byte
character boundaries by construction. This applies to both leaves and repeated
units. On rebar's AWS-key grep workload, the resulting matcher retires about
296 million instructions versus `regex`'s 369 million, a 1.25x instruction-count
win.

Greedy single-unit loops also avoid position-by-position give-back when the
continuation has a small exact ASCII first-byte set. They reverse-scan directly
to possible continuation starts. If a capture-free suffix ends in the same
unbounded scan, every successful candidate produces the same span; in that case
the loop instead combines its stop bytes and candidate bytes into one forward
`memchr` scan and never walks the already-scanned run.

Broad continuation classes use the same idea without expanding into a long byte
list. A reusable `RangeScanner` walks backward over the loop's consumed range
and invokes the continuation only at class members. This is especially
important for a shape such as `.*[^A-Z]`: on an all-uppercase haystack the
ordinary loop retries the class at every byte, while the class-aware scan proves
there is no candidate in one tight membership pass. On rebar's quadratic
workload this changes the 100/200/1000-byte cases from 0.69x/0.68x/0.59x versus
`regex` to 1.7–2.5x wins.

Capture-free memoized matchers also retain one failure table for the whole
`count` operation rather than rebuilding it after every non-overlapping match.
Memo entries describe a function and input position, so they remain valid when
the counting cursor advances; successful paths are never memoized.

Captures are threaded through a fixed-size `caps` array as zero-width
open/close markers, with save-and-restore around the continuation call:

```rust
fn capclose_1(bytes: &[u8], caps: &mut Caps, pos: usize) -> Option<usize> {
    let prev = caps[2];
    caps[2] = Some((start, pos));
    let r = accept_0(bytes, caps, pos);
    if r.is_none() {
        caps[2] = prev;   // undo on the way out of a failed branch
    }
    r
}
```

That four-line shape is the entire capture-backtracking mechanism. Right-to-left
matching reuses the same structure with the direction of consumption flipped.

---

## Run time: the support library

The generated code is deliberately *thin*. It contains only what is specific to
one pattern; everything reusable lives in the `regexity` crate as generics that
monomorphize back into pattern-specific code.

```mermaid
flowchart TD
    subgraph GEN["Generated per pattern"]
        E1["Node functions (CPS)"]
        E2["next_start: where to try"]
        E3["Constants: capture count, names"]
    end
    subgraph LIB["regexity crate"]
        S["Search driver<br/>run_forward / run_backward"]
        HP["Prefilters<br/>Substring, Teddy, LiteralSet"]
        SI["SIMD scanners<br/>RangeScanner, CiSubstring, CiTeddy"]
        UH["Unicode + anchors + backrefs"]
        API["Provided trait methods:<br/>find_iter, captures_iter,<br/>replace, split, ..."]
    end
    E2 --> HP --> SI
    E1 --> UH
    S --> E1
    S --> E2
    API --> S
```

### The `Regex` trait is the seam

This is the most important interface in the crate. A generated matcher implements
**8 required methods** — `as_str`, `captures_len`, `static_captures_len`,
`capture_names`, `find_at`, `captures_at`, `captures_read_at` and `count`.
Everything else a caller uses — `is_match`, `find`, `captures`, `find_iter`,
`captures_iter`, `capture_locations`, `captures_read`, `replace`, `replace_all`,
`replacen`, `split`, `splitn` — is a **provided** method written once, in terms
of those primitives.

So the whole user-facing API surface is implemented exactly once, generically,
and the code generator only has to know how to answer "is there a match starting
at or after this position, and where are its groups?". Iteration protocol, empty-match
advancement, replacement expansion and split semantics are not the code
generator's concern, which keeps the emitter small and keeps every matcher
behaviourally consistent by construction.

### `Haystack` — one engine, two input types

`regexity` matches over `&str` and over `&[u8]`. Rather than generating or
maintaining two engines, both are unified behind a sealed `Haystack` trait
implemented only for `str` and `[u8]`.

Matching always runs over **bytes** with byte offsets, so the two cases share all
the scanning, searching and capture logic. The trait abstracts only the small
part that genuinely differs: how to borrow a sub-slice, whether the input is
guaranteed UTF-8 (which controls how positions advance), and how to build an
owned buffer for replacement. `Regex<H>` is generic over it, defaulting to `str`,
and the `bytes` module is a thin set of aliases at `H = [u8]`.

### The search layer

Finding a match is split into two independent questions, and the split is the
main source of the crate's throughput:

1. **Where could a match start?** — `next_start`, generated per pattern.
2. **Does a match begin exactly here?** — the CPS entry function.

The search driver alternates between them: ask for a candidate, attempt a match,
advance and repeat. Because both are passed in as function items, the driver
monomorphizes and inlines into a loop specialized to that one pattern.

The value is in the first question. Answering "where to try next" can use
whole-haystack vectorized scanning, while the match attempt itself is inherently
positional. The emitter picks the strongest applicable strategy at build time:

| Pattern shape | Strategy |
|---|---|
| Anchored at the start | Try position 0 only |
| Leading literal | SIMD substring search |
| Leading case-insensitive literal | Two-probe SIMD scan, then verify |
| Several leading literals | Aho-Corasick / Teddy prefilter |
| Leading class of ≤3 concrete bytes | `memchr` / `memchr2` / `memchr3` |
| Leading character class | SIMD range scan over ASCII members |
| Anything else | Position-by-position |

Prefilter objects that need construction are built once behind a `OnceLock` and
reused for the life of the program.

The same principle applies *inside* the match: a single-character loop ends by
vector-scanning for the first non-member rather than testing characters one at a
time, whenever the class is exactly ASCII-decidable.

### Choosing a strategy: eligibility, then a calibrated cost

Picking a row from that table is two questions, and keeping them apart is what
lets either one change without disturbing the other:

1. **Is a candidate stream sound?** — *semantic eligibility*. A forward prefix,
   a reverse suffix, an inner literal, a folded set, a class pair and the
   no-prefilter floor are each extracted so that every real match start is
   represented. Eligibility also rejects a stream that is simply too broad to be
   worth searching for — one whose expected density is at or above a fixed
   ceiling — so that a candidate which would stop at nearly every position falls
   back to attempting every position directly. Eligibility never consults speed.
2. **Among the eligible streams, which is cheapest?** — a *calibrated cost*.
   Each candidate carries an inspectable `PlanScore` whose components are named
   and separate: candidate density, verifier cost and distance, scanner setup,
   capture publication, an anchoring credit and a reverse-direction penalty.
   Density is estimated from a single **complete 256-byte occurrence rank**,
   computed from documented published frequencies rather than the sparse
   English table it replaces, so a haystack is not assumed to be English and no
   byte falls through to a flat default. The components are packed into one
   priority so that density dominates, then verifier cost, then distance, then
   the layout-sensitive remainder — reproducing the previous comparison exactly
   while giving the later terms a place to break its ties.

Two consequences follow from making the score a value rather than a control-flow
accident. First, every coefficient the model reads — and the complete 256-byte
rank — is regenerated from one documented B3 calibration dataset, with a
disjoint never-trained holdout used only to prove the rank generalizes, so a
calibration run overwrites the numbers wholesale instead of editing thresholds
at call sites. Second, the decision is reported through `CodegenFacts`: not just
the chosen plan's score, but every enumerated *rejected* alternative with its
own components, in selection order. A caller — or F1 — can therefore see not
only *that* one candidate won but *which* others were weighed and by how much,
which no behavioural test could reveal because two candidates with different
scores agree on every haystack. The reported chosen score is exactly the value
selection ordered by; there is no separate diagnostic recomputation that could
drift from the plan that actually runs.

Literal-set candidates are not limited to a fixed ladder of truncation attempts.
Because a SIMD set scanner matches a bounded number of needles in one pass, an
over-capacity set cannot use the fast path until truncation to a shared prefix
collapses it; the planner walks the whole truncation space and takes the longest
truncation that fits, rather than trying a handful of preset lengths and
restoring the original when they lose. That chosen scan set is retained in the
typed plan and is exactly what production lowering searches for — the literals
the cost model scored are never silently re-derived or discarded.

---

## Composite features

**`RegexSet`** composes rather than replaces. A set compiles non-literal
components to independent matchers plus a **shared literal prefilter** built
over the union of the components' literals. One vectorized pass over the
haystack decides which components could possibly match, and only those are run.
For a forward, capture-free pure-literal component, presence is the complete
answer, so no component matcher is emitted and both set APIs trust the shared
prefilter directly. Components with no usable literal have no gate; compatible
fixed-width class sequences can share one Shift-And pass, while the remainder
scan independently.

The pure-literal shortcut was measured against five compiler regimes: 32 pure
literals, 32 literal-poor members, a 16-member mixed set, 160 pure literals, and
the customer-suite route set. Removing redundant pure component matchers cut
generated source by 96.0% for 32 literals, 37.1% for the mixed set, and 97.4%
for 160 literals; compiler instructions fell by 89.1%, 28.0%, and 92.0%
respectively. Literal-poor and route sets were unchanged, and the maintained
runtime set cases moved by at most 0.3%.

**Replacement and splitting** are provided trait methods over `find_iter`, so
they exist for every matcher — `str` and `bytes`, single and set — without the
emitter knowing they exist.

---

## Sans-io push matching

Matching input that arrives in blocks, without ever holding all of it.

"Sans-io" because the library does no io and owns no threads: the caller does the
reading and hands over bytes, so the same matcher works from blocking code, from
an async runtime, or from an interrupt handler. "Push" because the caller drives
it — `push(block)` rather than `read()`.

### Why the engine cannot be suspended

A generated matcher is a set of mutually-calling Rust functions that run on the
native call stack, and the continuation of a partial match *is* that stack. There
is no way to stop one halfway through a haystack and resume it against a later
block without turning the emitted code into an explicit state machine — which
would give up the direct calls and inlining the whole design exists for, and
would tax every ordinary user to serve a push one.

So the engine is never suspended. Push matching is **push at the block level,
pull within a window**: the caller offers blocks, a window layer accumulates
them, and the ordinary matcher runs to completion over contiguous windows via the
existing `find_at`. Nothing on the matching path changes, and a matcher compiled
without `push` is byte-for-byte what it was.

Splitting and replacement templates with no `$` references use a match-only
window walk. Capture-aware templates and closure replacers retain the capture
walk. The same distinction applies to whole-haystack replacement. On the
instruction suite this reduced dense streaming split by 64–65%, sparse split by
6% on the push surface, literal streaming replacement by 36–37%, and batch
literal replacement by 38%. The allocation suite pins push split at zero
allocations and `io::split` at its one fixed read-buffer allocation across dense
and sparse inputs and 4/64 KiB reads.

### The push API is generated, not generic

`regex!(Date, r"...", push)` generates `Date` exactly as it would without the
flag, **plus** an implementation of `Pushable` whose `Date::pusher()` yields a
companion type implementing the `Push` trait. Push
matching is therefore a compile-time property of a pattern, like `bytes` or
`right_to_left`: a matcher not compiled for it simply has no push API, and one
compiled for it carries a window whose size is a constant in the generated code.

The alternative — one generic runtime driver wrapping any matcher — was built
first and replaced. It had to buffer into a `String`/`Vec`, so the footprint was
a runtime question, it required `alloc`, and the retention bound was a number the
caller had to look up and respect rather than something the type already knew.
Generating the type instead makes the window an inline `[u8; N]` with `N` derived
from the pattern: no heap allocation at all, and no growth. (The crate as a whole
still needs `alloc` for `replace` and `split`, which build owned output; pushing
does not.)

The engine itself still lives in the runtime crate as `Window<..>`, so what is
emitted per pattern is a wrapper plus four constants rather than a copy of the
algorithm.

### Only statically-bounded patterns can be pushed

`push` rejects, at compile time, any pattern whose maximum match width or
maximum lookbehind width is not statically known. `\d{3}-\d{4}` is accepted;
`.*` and `\w+` are not, and say so as a build error naming the construct.

This is the same trade `Dialect` makes: refuse to compile rather than quietly
match something else. The alternative — capping unbounded quantifiers at a
window size — was considered and rejected. It would apply to every pattern, but a
run longer than the window would stop matching, so the push matcher and the
ordinary matcher would disagree on the same input. That is precisely the silent
divergence this codebase declines to ship elsewhere, and a caller has no way to
notice it happened.

The cost is real and worth stating plainly: **most patterns cannot be pushed.**
What compiles, though, is exactly correct, and the window is a constant rather
than a guess.

`Node::width()` already computes the bound. It exists to police per-dialect
lookbehind limits and is already conservative in the right direction — anything
it cannot determine reports unbounded — so the gate is a use of existing
analysis rather than new machinery.

### How the window is sized

Widths are counted in characters; the window is bytes. The conversion is
deliberately pessimistic (four bytes per character for `str`, one for `bytes`),
because retaining too much is a memory cost and retaining too little is a wrong
answer.

Three quantities:

- **Match window** — the maximum match width. Nothing older can be part of a
  match that has not already been reported.
- **Leading context** — the maximum lookbehind width, retained *before* the
  earliest reportable start. `^`, `\b` and lookbehind all read to the left of
  the match, so this is separate from the match window and additive to it.
  Floored at two characters, so `\b` and multiline `^` always have something to
  look at.
- **Headroom** — room above those two for new input, which is what makes every
  push able to accept at least one more character and so guarantees progress.

`WINDOW = RETENTION + 3 + clamp(RETENTION * 16, 1024, ..)`, capped at 16 KiB,
where the three bytes cover walking a trim back to a character boundary.

The multiplier is the whole of the streaming-versus-whole-buffer story. A trim
leaves `RETENTION` bytes behind and the next scan re-examines all of them, so a
window of `RETENTION * (1 + k)` scans each pushed byte about `1 + 1/k` times.
The original sizing used a headroom equal to the retention — `k = 1` — which
means *every byte was matched twice*. Redacting a 470 KB log through
`io::replace_all` cost 2.20× the equivalent whole-buffer `replace_all`, and
callgrind attributed it exactly: 11.75M instructions inside `captures_at`
against the whole-buffer path's 6.86M. At `k = 16` that becomes 7.18M, within
4.7% of whole-buffer matching, and the end-to-end ratio falls to **1.04×**.

The multiplier stops paying above 16 (`k = 32` gained a further 1.5%, `k = 64`
was *worse*, as the window left L1). The 16 KiB cap exists because the window is
an inline field of the generated pusher, and a pattern with a large bounded
repeat would otherwise make that type enormous; above the cap the re-scan tax
returns, which is the right trade for a match that long.

What remains of the gap is UTF-8 revalidation. The window lives in a byte array
— the only buffer whose size can be fixed at compile time — so searching it
means viewing it as `&str` again, and `#![deny(unsafe_code)]` leaves no way to
assert validity that was established when the bytes were copied in.

The view is now materialized **once per fill** rather than once per fill per
phase. Each fill searches and then trims, and both halves need the retained bytes
as `H`, so each used to validate the whole window on its own. The fill loops
build the view, hand it to `scan_in`/`stream_in` and then to `trim_in`, and
`trim_in` returns the byte count to discard so that only the buffer move --
`apply_trim` -- happens after the borrow ends. Measured: `push/wide-window`
-3.0%, `push/narrow-window` -2.8%, `io/push-replace-*` -1.2%, `io/replace-all`
-1.0%.

What is left is one validation per fill, which is the floor for a safe
implementation. Removing it needs a different seam -- searching `&[u8]` and
materializing `&str` only for reported spans -- and that residue is the
deliberate price of the crate's `unsafe` policy.

### Three rules that follow from the emitted code

All three are consequences of the matcher being handed a window rather than a
haystack, and each is independently necessary — removing any one of them makes a
chunking disagree.

**A match is withheld until nothing can extend it.** More input might make a
longer match, or a different one: `(a{1,2}?b){1,3}` matches `aab` on `aaba` but
`aabab` on `aabab`. A match starting at `s` is decidable once `s + MAX_MATCH`
bytes are present, that being the furthest it could reach.

**A match ending at the window end is withheld regardless.** `$` compiles to
`pos == bytes.len()`, so it fires at every block boundary. This is *not* implied
by the rule above — `ab$` needs only two bytes, so a two-byte match at offset 0
looks decidable the moment it is found, and is wrong if an `x` follows.

**A match starting at window position 0 is only reportable at absolute offset 0.**
`\A` compiles to `pos == 0`. Once a prefix has been discarded, the search
therefore starts at least one byte into the window, which is also what gives
multiline `^` and `\b` the preceding byte they need.

Leftmost-first is preserved across boundaries by suppressing on absolute offset
against the last reported end, since a window re-scans retained bytes.

### One enumeration rule, three drivers

Leftmost-first, non-overlapping enumeration is one rule, and it lives in
`Cursor::settle` (`src/cursor.rs`). It decides where the next search starts, when
an empty match is suppressed, and when the walk cannot go on — and it is shared
by `find_iter`, `captures_iter` and the push window rather than written once per
API. Three copies of a rule this fiddly is three chances to disagree about which
matches exist, which is a wrong answer that no type checks.

What differs between the in-memory and incremental paths is not the rule but how
much input the caller has, and that is the `Extent` parameter. `Complete` — the
whole haystack — answers "is this match decided?" with a constant `true`, and is
a zero-sized type, so the in-memory path pays nothing for the distinction once
monomorphized. `Partial` carries `MAX_MATCH` and the end-of-input flag and
applies the two finality rules above.

Two things deliberately stayed *out* of the shared core, both for measured
reasons:

- **Exhaustion.** Whether running out of matches is permanent belongs to the
  driver: an incremental window must find more once more input arrives, and a
  counting loop simply stops. Only an `Iterator`, which may be polled after it
  ends, needs to remember, so the latch lives in `FusedCursor`. Holding it in the
  core made every counted match pay a load, a branch and a store — 3.8% on
  `class/stop-1`.
- **`count_matches`.** It keeps its own loop; see the comment on that function
  for the nine variants tried and why each cost one instruction per match in the
  `memchr`-driven class scans. It is pinned to the shared rule by
  `count_agrees_with_the_shared_cursor` rather than trusted to match it.

Consolidating the other three made `surface/find-iter` 2.8% cheaper and
`surface/captures` 3.5% cheaper, because the shared rule drops a dead
end-of-input branch the iterators had been carrying.

### Why in-memory and push matches are different types

`Matches` yields `Match<'h>`, which borrows the caller's haystack and so may
outlive the iterator. A push match borrows the matcher's own window, which the
next `push` overwrites, so it cannot. That is the difference between an iterator
and a lending iterator, and no amount of shared plumbing removes it — it is why
`Push::push` reports through a `FnMut(PushMatch<'_>)` callback instead of
returning an iterator. Sharing the *rule* is possible and worth doing; sharing
the *item type* is not.

### What cannot be pushed, and why it refuses rather than degrades

Two capabilities have no incremental form, and both say so at compile time
rather than offering a method that quietly answers a different question.

**`right_to_left` + `push`.** A backwards search starts from the end of the
input, which is not known until the last block has arrived. The only honest
implementations are to retain everything — which defeats the bounded window that
is the point — or to report matches in an order that is not the one the
right-to-left matcher would produce. It is rejected in `check_options`.

**`regex_set!` + `push`.** A set answers which of its patterns matched, and its
scan loop drives its components directly rather than through a window, so there
is no single match to withhold or report. It is rejected in `apply_set_flag`
with its own message, not the generic unknown-flag one, because the flag is real
and only its meaning is missing.

In both cases the refusal names the reason and suggests what to do instead. That
is the same trade `Dialect` makes and the same one unbounded patterns get:
refusing to compile is a cost the caller can see, while a silent difference in
which matches exist is not.

### Replacing and splitting a stream

Replacement is *easier* than search here, because its output is inherently
left-to-right: once a match is final, every byte before it can be flushed. It
gives up the `Cow` borrow — a push replacer always writes — and it inherits the
same finality rules as search, because emitted bytes cannot be retracted.

**The flush point is a proof the window already had.** `trim` discards a byte
once its position is proven to start no match: `p + MAX_MATCH` bytes are retained
and the scan passed over it, so every match that could have begun there was
wholly present and would have been found. That is the same proof that makes the
byte *emittable* — it will never be revised — so the streaming drivers write
exactly where search discards, and both go through one `trim`. Search passes a
sink that throws its bytes away rather than getting a second copy of the
function.

**The sink is a callback, not `io::Write`.** `io::Write` does not exist in
`no_std`, and it is fallible, which would put a `Result` on a core that has
nothing to fail at. So output goes to a `Sink`: one infallible `write(&H)`. A
sink over real io holds the first error and produces it at the end, which keeps
the fallibility at the edge where it belongs.

**Splitting is the same driver with a different thing to do at a match.**
Replacement writes the replacement; splitting ends a field. Both write the text
between matches and drop the match itself, so they are one function parameterized
by a callback rather than two loops that could disagree about where a field
starts. A field is the text *between* matches, so unlike a match it has no bound
and cannot be buffered — it reaches the sink in whatever pieces the blocking
produced, and `Sink::end_field` is the only thing that says where one ends. A
sink that is a single stream leaves that empty, which concatenates the fields and
strips the delimiters — exactly what writing a split stream to a file should
mean.

**Template expansion is shared with the contiguous path.** `Replacer` writes into
a `Sink` rather than an owned buffer, and `String`/`Vec<u8>` are sinks, so
`replace_all` and the streaming replacer run the same expander. `$1` cannot mean
one thing in memory and another over a stream, because there is only one
implementation of what it means.

That expander is compiled once per call, not once per match. `Template::compile`
walks the template text once and records a `Step` per literal run and per
reference, resolving the UTF-8 and the number-versus-name question there; the
per-match work is then a walk of that list. A template with no `$` in it compiles
to an empty step list -- no allocation, and expansion is a single write. The
compiled form is reached through `Replacer::as_template`, a hidden, defaulted
accessor: replacers that are template text hand it over, replacers that are
closures do not, and no public type is added for what is an internal
representation. On `([a-z]+)=([0-9]+)` with the template `${2}:$1` this is
-16.2%; on a `$`-free template the two shapes differ by nothing measurable, which
is the point -- the cost removed was the parse, and there was none to remove.

`Template::expand` carries `#[inline(always)]`. Plain `#[inline]` produced a
byte-identical binary and out of line it cost 10.6%: the per-match loop wants the
step walk in it, not a call.

One cost is deliberate: the streaming walk builds `Captures` even for splitting,
which never reads them. One walk that provably cannot drift from the search walk
is worth more than the groups a delimiter pattern usually does not have.

### The io layer is a shim, not the path

`std::io` adapters exist because the reason most people reach for incremental
matching is a file or a socket, and without them every such caller hand-writes
the same read loop. They add no matching logic: a reader on one side, a sink over
a writer on the other, and the same push methods in between. `no_std` callers
drive those methods directly and lose nothing.

Two things it settles. Errors are `io::Error`, because the core cannot fail and
every failure therefore came from the reader or the writer and already has a
type. And the block size is an io decision — how much to ask the OS for — not a
pattern one, so it defaults to 64 KiB rather than being derived from `WINDOW`,
which measures something else entirely.

A read can stop part-way through a character, so for `str` matchers the layer
hands over the longest complete prefix and carries the remainder into the next
block. Bytes that are malformed rather than merely truncated are `InvalidData`,
as is an input that ends mid-character.

### Testing

Push matching needs no external oracle, which is unusual. It is a **metamorphic**
property against `regexity` itself: for every pattern and haystack, pushing the
haystack in blocks must produce exactly what one whole-haystack call produces,
for *every* way of cutting it into blocks. A boundary bug is by construction a
chunking that disagrees, so enumerating split points finds the entire bug class
rather than a sample of it.

Replacing and splitting get the same treatment, and need it: the search property
compares *spans*, and says nothing about the bytes between them. A driver that
found every match correctly could still flush a gap twice, or drop the tail. The
long-input case is load-bearing there — short haystacks never slide the window,
and sliding it is what the flush depends on.

The `bytes` haystack earns its own enumeration rather than being assumed to
follow `str`. It is what found the end-anchor rule above: over `str` the
four-bytes-per-character conversion is pessimistic enough that the extension rule
happens to also withhold end-anchored matches, so the missing rule was invisible
until the same patterns ran with a one-byte-per-character window.


---

## Unicode

Unicode support is resolved as far as possible at build time, because the pattern
is known then and the tables are not needed afterwards.

`\p{...}` properties — scripts, script extensions, boolean properties and `age` —
are looked up during code generation and **baked into concrete code-point
ranges** emitted as plain range comparisons. The property data crate is a
build-time dependency only; the shipped runtime carries no Unicode property
tables for them. This is gated by the `unicode-bool`, `unicode-script` and
`unicode-age` features, so a program pays only for what its patterns use.

General categories and named blocks are resolved at run time instead. A category
cannot be baked into ranges the way a script can — `Lu` alone is 651 disjoint
ranges — so the *name* is resolved at build time to a 30-bit category mask and
the runtime tests it with a shift and an AND, rather than re-parsing a string per
character.

### Which Unicode source is authoritative for which question

Four sources answer membership questions, and codegen is only sound where the
ones it trusts agree. Each owns a distinct question:

| Source | Authoritative for |
|---|---|
| `icu_properties` (build time) | Scripts, script extensions, boolean properties and blocks, baked to ranges. |
| `regex-syntax`'s age table (build time) | `age=`, which `icu_properties` 2.x does not ship. |
| `unicode-general-category` (run time) | The general category of any scalar value. **The single authority for `\p{...}` membership.** |
| `ASCII_CATEGORY_BIT` (build time) | The general category of the 128 ASCII scalars — 128 values no Unicode release will change, settled here so they are *exact*, not approximated. |

The last two must agree, and that is what lets the scan and prefilter heuristics
derive SIMD ASCII ranges from a `\p{...}` class at all — the earlier
`char`-predicate approximation under-reported (`\p{Sc}` missed `$`), which would
have skipped valid start positions.

Outside ASCII there is **no build-time general-category data**, and the
`char`-predicate fallback used there is an approximation that diverges from the
runtime in *both* directions: `\p{P}` under-reports every non-ASCII character
because `std` has no Unicode-punctuation predicate, and `\p{Lu}` over-reports
`Ⅰ` (U+2160, category `Nl`) because `is_uppercase` tests the `Uppercase`
*property*. Neither direction is safe everywhere, so each consumer is gated to
the window it can actually justify: disjointness and the range scan refuse a
`\p{...}` class outright, while the prefilter accepts one because it only ever
queries the ASCII half. `char_class::tests::runtime_agreement` pins every one of
these agreements, both divergence witnesses, and each gate.

Case-insensitive matching implements Unicode **simple** case folding, matching
every engine `regexity` models. Folding orbits are computed at build time where
the class is static, and shared verbatim between the compiler and the runtime so
the two cannot disagree.

---

## Validation architecture

Because the output is generated code, the risk profile is unusual: a bug is
likely to affect one pattern shape rather than the engine as a whole. The
validation strategy is correspondingly built around **differential testing**
against independent implementations, in layers.

```mermaid
flowchart TD
    A["Unit tests<br/>parser, reducer, emitter internals"] --> B
    B["Parity corpus<br/>curated patterns vs the regex crate"] --> C
    C["AT&T POSIX suite<br/>568 standard cases"] --> D
    D["Differential fuzzing<br/>generated patterns vs 4 oracles"]
    D --> E["Mutation testing<br/>cargo-mutants over the workspace"]
```

Five oracles run in the fuzz harness: the `regex` and `fancy-regex` crates
in-process, and Node, CPython and .NET as subprocesses. Multiple oracles are
necessary because no single engine implements every dialect — a backtracking
construct that `regex` cannot express is checked against `fancy-regex` or
PCRE-family behaviour, and the JavaScript, Python and DotNet dialects are checked
against the actual engines, which is the only way to be sure a dialect claim is
true.

Because patterns are compiled at build time, the fuzzer cannot synthesize new
ones at run time. The pattern pool is generated by the harness's own `build.rs`
and compiled; fuzzing then varies the *haystack* against that fixed pool.

Constructs with known cross-engine divergences are excluded at generation rather
than filtered afterwards, so a real finding is never buried in noise. The fuzz
crate's README is the reference for what is excluded and why, and for the
invariants that make an out-of-process verdict comparable at all.

### Differential parity testing

The primary oracle is the `regex` crate. For a curated corpus of shared-feature
patterns, `is_match`, `find`, `find_iter` and `captures` must agree
byte-for-byte. Only two divergences are sanctioned, and both are carved out and
pinned by explicit tests: the captured span of an empty-capable quantified
group's final iteration, and case folding — `(?i)` implements Unicode *simple*
folding, as every engine `regexity` models does, and full folding (`ß` ≡ `ss`) is
deliberately not implemented.

Dialects without a runnable oracle are handled differently. The `\w`, `\d` and
`\s` sets for `Java` and `DotNet` were derived by a one-shot exhaustive sweep —
classifying every scalar value with `Regex.IsMatch(s, @"^\w$")` on .NET 8 and
`Pattern.matches("\\w", s)` on JDK 21 — then pinned as *definitions* rather than
as baked range tables, so the assertions survive a Unicode table regeneration.
`Go`'s profile is RE2's and is covered by the `regex` oracle directly.

`DotNet` has since graduated from that treatment to a continuous oracle. It was
worth the CI dependency because it is the richest dialect and because `regexity`
adopts .NET semantics as its tiebreaker where references disagree, which made it
the one dialect whose correctness everything else leans on and nothing checked.

**`Java` is deliberately not followed.** The reasoning is that the argument which
justified .NET does not transfer. `Java`'s profile differs from `DotNet`'s only in
its character-class definitions and its anchor set — it adds no construct that is
not already oracled — so a JVM subprocess would re-check constructs three other
engines already cover, in exchange for a second heavyweight toolchain in CI. The
part that is genuinely Java-specific is exactly the part the one-shot sweep above
already pins as assertions. If `Java` later grows constructs of its own, this
decision should be revisited; the `dotnet_oracle/` project is the template.

That approach generalizes: where an oracle cannot be run continuously, run it
once, and encode the result as an assertion about meaning rather than a snapshot
of data.

---

## Consequences of the design

The design's advantages and its limitations come from the same root, and are
worth stating together.

**What it buys.** No parsing, compilation or automaton construction at run time,
and no lazy-DFA warmup. Pattern-specific code the optimizer can see through
entirely, so classes lower to inline comparisons and loops vectorize. Invalid
patterns are build errors, not runtime `Result`s. Dialect differences cost
nothing because they are resolved before the program exists. And analysis
results, such as how much lookbehind a pattern needs, are available as
compile-time constants — something a runtime engine can only compute
dynamically.

**What it costs.** Patterns must be known at build time; there is no way to
construct one from user input. Each pattern is a separate compiled matcher, so
build time grows with the number of patterns. And matching is backtracking, so
the linear-time guarantee a simulation-based engine provides does not hold in
general — auto-atomicity defuses the common catastrophic shapes, but that is an
optimization rather than a proof.

The most interesting consequences are where a constraint turns out to be an
advantage. Knowing the pattern at build time is usually described as the
limitation of this approach; it is also what makes it possible to compute a
retention window for chunked input, to publish a per-pattern backtracking
guarantee, and to refuse to compile a pattern that cannot honour one.

---

## Module size, and the one file that ignores it

Modules are kept to a reviewable size, and every compiler stage that grew past
one is split along the seams it already had: `parser/` by grammar layer,
`reduce/` by rewrite family, `emit/emitter/` by the construct being emitted,
`char_class/` by model, folding, and membership. Test modules follow the module
they test, so a reader who opens `reduce/repeat.rs` finds
`reduce/tests/repeat.rs` next to it.

`crates/regexity/src/helpers/unicode.rs` is a deliberate exception. It is
almost entirely generated range tables, and there are no seams in it — any
split would be an arbitrary cut through a data file, producing churn in exchange
for a smaller number. Judge it by whether the generator is correct, not by its
line count.

---

## Documentation conventions

Doc examples use `?` wherever the fallibility is incidental — the `RegexBuilder`
examples return `Result` and propagate rather than unwrap, as
[C-QUESTION-MARK](https://rust-lang.github.io/api-guidelines/documentation.html#c-question-mark)
asks.

They deliberately keep `.unwrap()` in one place: on the `Option` returned by
`find` and `captures`. There the `Option` *is* the thing being demonstrated —
that a search can fail to match — and an example reads better as

```text
assert_eq!(Word.find("12 apples").unwrap().as_str(), "apples");
```

than wrapped in a `Result`-returning function whose error type exists only to
satisfy the `?`. The guideline's intent is to stop examples teaching people to
unwrap errors they should handle; a match that may not exist is not such an
error. This is a considered departure, not an oversight.

Every public item carries a worked example
([C-EXAMPLE](https://rust-lang.github.io/api-guidelines/documentation.html#c-example))
with one deliberate exemption: **`RegexBuilder`'s uniform boolean setters**.
Fifteen of its nineteen setters have the identical shape `fn(self, yes: bool)
-> Self` and set exactly one flag; `case_insensitive`, `multi_line`,
`dot_matches_new_line`, `ignore_whitespace`, `swap_greed`, `crlf`, `unicode`,
`octal`, `ecma_script`, `right_to_left`, `bytes`, `push` and `reduce` differ
only in which. Fifteen near-identical fences would obscure the four setters
that genuinely need one, so the type-level documentation carries a chained
example covering the shape, and individual examples are reserved for the
setters whose argument is not a bool and whose effect is not local:
`visibility`, `attributes`, `runtime_path`, `dialect` and `line_terminator`.

The setters that *change the generated type* — `bytes` and `push` — are covered
by the type-level example and by `push`'s own error case, because their failure
modes are the ones a reader will actually hit.

---

## Adversarial instruction campaign

The three adversarial registries feed one Gungraun harness,
`stress_gungraun`. Setup compiles the `regex` control and materializes the
haystack outside Callgrind's collection window; the measured functions run both
engines with matching case IDs. Inexpensive cases are amplified enough to keep
fixed harness costs negligible. CI saves a merge-base Gungraun baseline and
rejects instruction regressions above 1%.

The optimization campaign froze the original shared counts, profiled each
strategy cohort, and produced the following final counts. A negative delta is an
improvement.

| Case | Before | After | Delta |
|---|---:|---:|---:|
| `nested-unicode-repeat` | 92,012 | 91,168 | -0.9% |
| `dense-lazy-suffix` | 150,747 | 150,300 | -0.3% |
| `ambiguous-bounded-repeat` | 11,053 | 9,118 | **-17.5%** |
| `credential-alternation` | 1,058,346 | 1,058,297 | 0.0% |
| `nested-nullable-repeat` | 9,897 | 8,251 | **-16.6%** |
| `alternating-unicode-classes` | 2,445,864 | 2,335,108 | -4.5% |
| `nested-ascii-repeat` | 47,925 | 47,887 | -0.1% |
| `ordered-overlapping-alternation` | 367,854 | 367,830 | 0.0% |
| `optional-chain-failure` | 9,323 | 9,063 | -2.8% |
| `greek-number-pairs` | 435,442 | 435,204 | -0.1% |
| `combining-mark-runs` | 223,269 | 223,164 | 0.0% |
| `unicode-casefold-repeat` | 222,701 | 222,551 | -0.1% |
| `unicode-word-boundaries` | 10,539,827 | 6,660,821 | **-36.8%** |
| `ambiguous-word-repeat` | 12,161 | 10,229 | **-15.9%** |
| `colon-hex-structure` | 606,963 | 607,223 | 0.0% |
| `nested-domain-loops` | 222,345 | 222,102 | -0.1% |
| `bounded-lazy-log-prefix` | 320,862 | 319,819 | -0.3% |
| `repeated-keyword-alternation` | 117,468 | 117,276 | -0.2% |
| `capture-heavy-failure` | 63,929 | 63,691 | -0.4% |
| `folded-header-loop` | 223,270 | 223,420 | +0.1% |
| `nullable-ambiguity` | 117,233 | 115,457 | -1.5% |
| `long-fixed-ascii` | 822,046 | 822,284 | 0.0% |
| `escaped-field` | 222,670 | 222,291 | -0.2% |
| `multiline-record` | 1,539,502 | 1,539,341 | 0.0% |
| `negated-unicode-runs` | 223,347 | 223,105 | -0.1% |
| `numeric-address` | 222,437 | 222,324 | -0.1% |
| `shared-prefix-boundaries` | 1,043,771 | 1,044,092 | 0.0% |
| `optional-separators` | 222,457 | 222,086 | -0.2% |
| `captured-assignments` | 1,023,818 | 1,024,325 | 0.0% |
| `large-literal-set` | 2,156,589 | 2,156,255 | 0.0% |

Three general changes survived measurement:

- Required one-byte rejection now calls an always-inlined `contains_byte`
  helper rather than constructing a generic stop-set scan. This removed
  15.9-17.5% from the three DFA failure cases.
- The fixed Unicode letter/number scanner no longer classifies the first letter
  of every candidate twice, reducing `alternating-unicode-classes` by 4.5%.
- Exact `\b(?:\w{n}\W){m}\w{n}\b` structures use a word-boundary-start scanner
  instead of retrying the general CPS matcher at every character. This removed
  36.8% from `unicode-word-boundaries`.

The other targets are closed as not worth forcing. Callgrind showed that many
late-failure cases have already collapsed to one `memchr` scan for an absent
required byte; replacing it with `slice::contains` cost roughly 7-8 times as
many instructions. The remaining literal, Teddy, class-run, line-start,
Shift-And, capture, and literal-set cases spend their time in the backend chosen
specifically for that shape, so removing 15% requires a new backend algorithm,
not matcher bookkeeping. Two such substitutions were measured:

- A two-word 128-bit Shift-And state increased `long-fixed-ascii` by 16.1%;
  eager DFA selection for the same 65-128-position structure increased it by
  212%.
- Searching the suffix first and recovering Unicode pair starts backward
  increased `alternating-unicode-classes` by 181.9%, because suffix candidates
  were common enough to make repeated UTF-8 recovery more expensive than the
  forward scan.
- Replacing `memmem` for the eight-byte PNG signature with a first-byte
  `memchr` plus fixed-window verification increased the customer benchmark from
  about 1.40 us to 2.61 us. Bypassing the generated verifier while retaining
  `memmem` saved only 0.4% of retired instructions and no measurable wall time.
  The 1.01-1.02x result against `regex` is therefore the parity floor of both
  engines using the same backend, not an outstanding matcher mechanism.

Small positive movements in the table are below the harness's noise threshold
and are not treated as regressions. Forcing bespoke code into the remaining
cases after the measured alternatives lost would increase code size and
maintenance risk without evidence of a runtime win.

Changing generated guards also moved the older 129-case shared feature binary
enough to trigger large apparent regressions. Five representative losses were
remeasured in isolated binaries at clean `HEAD` and at the optimized tree:
`prefilter/literal-set-miss` differed by 11 instructions, `run/min-4` by 4,
`loop/single-lazy` improved 0.8%, `anchor/start` improved 2.4%, and
`io/push-replace-4k` differed by 0.003%. The shared movements were therefore
link-layout and inlining artifacts; its baseline was refreshed to the current
layout rather than treating those numbers as matcher regressions.

The eager DFA was also being constructed before the emitter asked whether its
table could beat the existing matcher. Moving the same cost predicate ahead of
construction reduced `rfc3339` from 912 million to 5.0 million compiler
instructions, `apache-log` from 5.02 billion to 5.1 million, and
`mandatory-1000` from 2.56 billion to 2.0 million. Strategy tests still select
the DFA for the wide-alternation, bounded-ambiguity, capture-resolution and
Unicode-boundary cases it exists to accelerate.

---

## Measured and declined

Five standard performance recommendations were measured here and deliberately
not adopted. All are recorded so they are not re-proposed on general principle.

### Pathological generated lookaround patterns remain warnings

The rotating fuzz corpus has produced two patterns that take roughly the
watchdog's ten-second reporting threshold across the complete sweep: a lazy
word loop followed by a lookahead, and a lazy dot loop repeatedly entering a
variable-width lookbehind. Both return correct answers. The first would require
assertion-aware follow analysis to make its inner loop atomic; the second would
require a search-scoped cache for variable-width lookbehind results. Neither is
a local optimization, and suppressing those constructs in the generator would
hide valid language combinations.

The sweep therefore continues to print every `REGEXITY-SLOW-CASE` with its
pattern and elapsed time, but slow cases alone no longer fail the correctness
run. Wrong answers and harness failures still fail normally. This keeps the
cost visible without making every scheduled sweep an expected failure.

### Candidate selection is a calibrated cost model; lowering keeps local gates

An earlier design rejected a global strategy score after the rebar campaign, on
the grounds that search cost depends on haystack length, alphabet and match
density — none of which is known when a static pattern is compiled — and that
several isolated “stronger” strategies lost in the complete binary because their
extra code changed LLVM's inlining. Both observations still hold, and P4
resolves them rather than contradicting them.

Start-position **candidate selection** now goes through the single calibrated
cost model described under [*Choosing a strategy*](#choosing-a-strategy-eligibility-then-a-calibrated-cost):
semantic eligibility first, then one packed `PlanScore` per candidate, ordered
by a stable key. This is not a score guessed from structure alone. The rejected
proposal tried to predict absolute runtime; this model only *ranks* candidates
that are all sound supersets, keeps the byte rank as one input rather than
assuming a haystack's alphabet, and defers the two facts a compiler cannot know
— machine-code footprint and the true haystack distribution — to guardrails and
to CI. Every coefficient and the complete 256-byte rank are regenerated from the
documented B3 calibration inputs, so retuning is a data change, not an edit to a
threshold at a call site.

Two things stay deliberately outside that model:

- **Machine-code footprint and layout** remain a P5 guardrail, not a selection
  term. A candidate that wins on retired instructions can still be rejected or
  rerouted when its emitted code destabilizes unrelated matchers — the concern
  the rebar campaign surfaced — but that is a budget check applied after cost
  ranking, not a competing score.
- **Lowering-detail gates** remain local to code generation, because they choose
  *how* to emit an already-selected candidate rather than *which* candidate
  wins. Which rare byte a literal scan probes, the reverse-inner backward-walk
  bound, the SIMD-vs-classifier class-scan cutoff, the UTF-8 needle count and
  minimum length, the Shift-And state cap, the DFA admission floor and the
  alternation-switch caps are all of this kind. They are fed by the planner's
  selected candidate and never re-decide it.

`CodegenFacts` now reports more than the chosen strategy: it carries the chosen
candidate's authoritative `PlanScore` **and** every enumerated rejected
alternative with its own components, so a decision is inspectable without a
behavioural test — two candidates with different scores agree on every haystack.
The feature instruction suite maintains hit and miss cases for candidate
scanners, plus dense and sparse class/run families around their boundaries;
rebar is the complete-binary differential gate. Not every strategy has
meaningful “dense/sparse/miss” variants: anchored-start and line-start scans, for
example, have no candidate-density choice. New matrix cells are added when a
differential loss exposes an unmeasured boundary rather than manufacturing
inapplicable cross-products.

The exhaustive rebar models were tested as a second possible abstraction
boundary. A generated `count_span_bytes` loop is retained: in the complete
35-matcher binary it reduced `date/ascii` from 13,095,039 to 12,751,757
instructions and `date/unicode` from 13,267,939 to 12,752,960. Generic direct
line and capture drivers were rejected. They moved `ruff-noqa/tweaked` from
155,060,336 to 321,779,122 instructions, `aws-keys/full` from 104,139,190 to
268,645,021, and `aws-keys/quick` from 122,301,098 to 284,611,854. Those models
therefore keep the adapter loops that preserve each generated matcher's
strategy-specific inlining and capture-buffer reuse.

### A backend-level portfolio sits above candidate selection (P7, in progress)

The candidate cost model above ranks *start-position* candidates for one
already-chosen backend. A second, coarser decision -- which **backend**
(the eager DFA table, the generated Pike-VM floor, Shift-And, a runtime
literal kernel, or the CPS matcher) actually lowers a given operation -- has
historically been made by a first-present `if`/`else let` chain in
`emit/regex.rs`: the first specialized recognizer or tier whose structural
preconditions hold wins, with no comparison against what else might have
applied and no record of why an alternative did not run.

`emit::plan::candidate` introduces the vocabulary for a real comparison at
that layer: a `PlanCandidate` (an `OperationPlan` plus a `ComplexityBound`,
a calibrated `PlanScore` and a `PlanSizeEstimate`), a `BackendDecline` enum
naming *why* a backend did not run (structural refusals such as
`Backreference`/`Lookaround`/`TooManyStates`, versus a cost refusal,
`NotCompetitive`), and a `BackendPortfolio` that `CodegenFacts::backends`
reports: the chosen backend plus every other one attempted, in order, each
with its outcome. `RegexBuilder::force_backend` is the test-only seam this
selection boundary needed for T1/B8/B9: it selects a specific backend
regardless of whether it would ordinarily win, and reports a decline rather
than failing the build when the requested backend cannot accept the
pattern at all.

The **count** operation is lowered from such a comparison rather than from a
chain. `emit::plan::count` takes one `CountCandidateSpec` per count family --
a typed `CountPlanSpec` lowering descriptor, the `ComplexityBound` that
descriptor proves, a cost curve and the offer rank -- rejects any family whose
worst case is above the operation's `ComplexityFloor` while a family that
meets it exists, and only then minimizes predicted work. `emit::count` holds
the token bodies and lowers exactly the winner; every loser's body is dropped
whole and its `BackendDecline` reported. Migration is behavior-preserving by
construction: every family is offered at the one authoritative required
candidate's score, so their cost terms tie and the offer rank -- which is the
order the former chain tried them in -- decides between them. What the
comparison already changes is the two decisions that do not tie: an unbounded
continuation-passing family is refused outright whenever a bounded family
applies, and the cost *curves* are compared per haystack band.

The primary matcher has the same refusal, applied after selection rather than
during it: `emit::regex`'s `bounded_floor` re-lowers through the Pike-VM floor
any pattern whose selected backend is the continuation-passing matcher and
whose `CpsWorkBound` is `Unbounded`, reporting `PlanBackend::Cps` declined with
`BackendDecline::UnboundedWorstCase`. See P8 below for why it is the last word
rather than a branch in the chain.

This is still reported as *in progress*. The primary matcher's own
specialized-recognizer branches -- the ~30 that pick a prefilter shape, a span
matcher or a reverse walk for `find` -- still commit before the portfolio sees
them and report a single-candidate placeholder. See
`crates/regexity/docs/TODO.md`'s P7 entry for the precise remaining scope.

### Every public operation selects independently (P11, in progress)

`is_match`, `find`, `count`, `captures`, replacement, `split` and `push` have
different information requirements, so `emit::plan::operation` makes each one a
planning unit rather than a projection of one selected search. A
`RegexOperation` declares its own `OperationInformation` (does it need a span?
capture groups? every match? output traversal?), its own `PlanRequirements`
projection and its own `ComplexityFloor`; `CodegenFacts::operations` reports an
`OperationPortfolio` per operation, holding the plan it lowered from, every
backend it attempted with a structured decline for each loser, and the
size-band dispatch it generated.

The capture rule is enforced structurally rather than by convention.
`RegexOperation::erase_captures` strips the capture layout, the capture-replay
fallback and the capture-side-effect requirement from every operation that
publishes no groups, and `OperationPortfolio::new` -- the only constructor --
applies it and asserts the postcondition. The same rule runs in the reporting
direction: a capture-publishing operation declines every capture-erased tier
(the eager and lazy table walks and the span matcher; the Pike floor and the
reverse walk left that set once they gained a lowering that writes slots)
instead of listing it as an alternative it could have taken. Operations share
facts, analysis and generated subprograms; they never share a selection.

### Generated dispatch may differ by haystack size (P13, in progress)

A candidate with a large setup cost and a small per-byte cost loses to a cheap
direct matcher on a short haystack and beats it on a long one.
`PlanCandidate::work_equation` already states that trade-off symbolically, so
`emit::plan::regime` takes the crossing at compile time: three monotonic bands
(`SHORT_BAND_MAX_LEN` = 256 and `MEDIUM_BAND_MAX_LEN` = 4,096, the corpus
regimes), a winner chosen per band, and a dispatch generated only when the
per-band winners differ *and* the margin exceeds the `DISPATCH_ARM_COST`
charged to every arm. Arms are capped at `MAX_DISPATCH_ARMS`, adjacent bands
that chose the same family collapse into one arm, and the final arm is
unconditional, so a generated dispatch is a bounded compare-and-jump rather
than a runtime strategy table. `emit::count::emit_banded_count` composes the
arms by renaming the `count` item each family's body declares, rather than
nesting each body in its own module: several of these bodies resolve `super::`
paths to a sibling of the matcher module, and one more level of nesting would
silently retarget them. A family whose body is not one `fn count` declines to
be an arm, and the reported dispatch is downgraded with the tokens.

The dependency on P14 runs one way only. `CpsWorkBound::work_bound` answers
"what does this continuation-passing candidate cost over a haystack of at most
this length"; the band planner supplies each band's maximum and admits a CPS
candidate into that band only when the answer is no worse than the best proven
alternative's worst case there. Nothing in `cps_bound` knows a band exists.

### A generated Pike-VM is the linear-time floor beneath the DFA tier (P8, in progress)

The eager DFA tier (below) determinizes at build time, which is exponential
in the worst case even though the blow-up costs the compiler nothing -- it
just declines and falls back. `crate::dfa::pike` adds a second lowering of
the same Thompson NFA (`crate::dfa::nfa`, unmodified and reused rather than
duplicated) that never determinizes at all: it flattens the NFA into a
static program and `regexity::helpers::nfa` -- shared verbatim with the
compiler exactly as the DFA runtime kernel already is -- walks it with a
classic Pike VM, an explicit active-thread list epsilon-closed one byte at a
time. That makes construction unconditionally safe (nothing here can exceed
a state budget the way subset construction can) at the cost of an
`O(haystack bytes × program states)` bound instead of the table's `O(haystack
bytes)` one; the Pike VM is the floor beneath the table, not a competitor to
it. Because the runtime crate is `no_std` + `alloc`, and this file is shared
with the (plain `std`) compiler crate exactly the way `helpers::dfa` is, it
needs its own `alloc::vec::Vec` import where `helpers::dfa` needed none at
all (a table walk allocates nothing; a Pike VM's active-thread list is the
one place this tier allocates).

The capture-erased form (`is_match`/`find`/`find_iter`/`count`) emits through
`emit::nfa`, using the same `run_from` contract and the same generic
`impl_regex!` iteration every other backend uses. Beside it is the **tagged**
form: `crate::dfa::pike::compile_tagged` asks `crate::dfa::nfa::build` for its
`captures` mode, which surrounds every `Node::Capture` with the `Save` pair the
one-pass tier already relies on, and `helpers::nfa::find_span_captures` carries
a slot vector per active thread. A pattern with groups is lowered from that
form and publishes them directly, with no span-then-replay wrapper.

That second form is not a convenience, it is what makes the floor *total*
across the public API. One-pass (P9) declines exactly ambiguity, so an
ambiguous regular expression -- `(a|ab)(c|bc)` is the smallest example -- would
otherwise have no bounded backend at all for `captures`, `replace` or `split`.

The tagged walk stays bounded because it keeps **one history per program state
per position**, not one per live path. Two threads that reach the same state at
the same position are indistinguishable to everything downstream of it, so only
the higher-priority one's history can ever surface; the epoch stamp that
already deduplicates states does the whole job, and memory is `O(states ×
slots)`. The epsilon closure is an explicit `Visit`/`Restore` frame stack
rather than recursion, so its depth is a property of the program rather than of
the haystack, and a `Save`'s write is undone exactly when the sub-tree below it
is finished with.

This backend declines exactly what `crate::dfa::nfa` declines (backreferences,
lookaround, atomic groups, conditionals, `\G`, `\K`, subroutine calls, an
oversized program), plus right-to-left search, which is not yet wired to the
mirrored tree.

**Where an unanchored search may begin.** The program is anchored -- it carries
no self-restarting `(?s:.)*?` prefix the way the DFA tier's automaton does, so
the restart rule lives in the loop rather than in the program's structure, and
the loop is therefore what has to honour the haystack's alphabet. `PikeTables`
carries the matcher's own `str`-versus-`&[u8]` mode (packed by
`emit::nfa::emit_pike_tables` from `EmitContext::bytes`), and over a `str`
`find_span`/`find_span_captures` inject a seed only at UTF-8 character
boundaries. Stepping one byte at a time instead offered the program starts
interior to a character, which a zero-width assertion can accept: `a|(?-u:\B)`
on `a\u{e9}`, resumed after the `a`, reported an empty match at byte 2 --
between the two bytes of `é` -- and `Match::as_str` then panicked on a range no
`str` can be sliced by. A byte matcher still restarts at every position, since
there every position is a legal start. `emit::onepass`'s restart driver and
`helpers::onepass::find_unanchored` carry the identical rule for the same
reason (P9), through `helpers::onepass::next_start`.

**Ordinary selection reaches it as a safety floor.** `emit::regex`'s
`bounded_floor` runs after the whole selection chain and overrules exactly one
outcome: a pattern whose `CodegenFacts::backends::chosen` is the
continuation-passing matcher and whose `CpsWorkBound` is `Unbounded` -- a
general loop whose body can re-enter itself at one position, which no
polynomial ceiling covers. For those, and only for those, the Pike program is
emitted instead and `PlanBackend::Cps` is reported declined with
`BackendDecline::UnboundedWorstCase`. The floor is deliberately last rather
than a branch in the chain: the chain's whole job is to find something better
than the floor, and `backends.chosen` is the answer to exactly that question --
a table walk, a literal scanner, a bit-parallel automaton, or the
continuation-passing matcher, which is how "nothing better applied" is spelled.
Reading `plans.find.backend` instead would misfire, because the eager DFA route
reports a table walk as chosen while its operation plan still names whichever
candidate source the required fact implies. Forcing is exempt (a test that asks
for `Cps` gets `Cps`) and so is `heuristics(false)`, whose promise is that every
position is attempted in order.

**The modes the floor cannot be lowered into are refused, not excused.** The
program this tier builds is forward and left-to-right. A right-to-left matcher
would need a mirrored program walked backward from each candidate end with
leftmost-first priority *and* capture slots -- a third runtime loop, since
neither `find_span_captures` nor `find_start` answers that question -- and a
`push` matcher would need one that suspends and resumes across window refills.
Until one exists, those two builders compile no program, so `bounded_floor`
finds nothing to lower into and used to emit the unbounded search anyway. They
now refuse the *configuration* instead:
`RegexBuilder::refuse_unbounded_without_a_floor` reports an ordinary
`CompileError` for a pattern the Pike tier's language admits whose `CpsWorkBound`
is `Unbounded`, under the floor's own two exemptions (`force_backend`,
`heuristics(false)`). The pattern is fine and the mode is fine; the pair has no
bounded lowering, and saying so at build time beats shipping a matcher a
haystack can drive arbitrarily.

A non-regular pattern compiles no Pike program at all, keeps the CPS matcher,
and is bounded instead by P14's own frame and memo budgets. That is the exact
division the guarantee needs: *every regular AST* is bounded -- lowered onto
this floor where the mode allows it, refused where no mode does -- and the
unbounded escape hatch survives only where the language itself is not regular.

What keeps this *in progress* rather than *done* is verification the
environment this was built in could not perform: its correctness rests on
hand-traced execution against the `regex` oracle (recorded as `dfa::pike`'s and
`helpers::nfa`'s own unit tests) and on the T1 forcing pool compiling, rather
than on an actual differential-oracle *run* -- `cargo test` and every other
runtime test suite were off-limits in that environment.

### A one-pass floor publishes captures directly, without a subset it cannot prove deterministic (P9, in progress)

`crate::dfa::onepass` builds the same kind of state-set automaton
`crate::dfa::determinize` does -- the epsilon closure of an NFA state,
split by the four-way previous-byte context every look-around condition
needs -- but where that tier *merges* every alternative willing to consume a
byte into one target set, this module *requires* there be only one and
declines with a constructive witness (the colliding byte range,
`BackendDecline::Ambiguous`) the moment two alternatives would both accept
it. `a*b` has that property; `a*a` does not, and is declined rather than
silently falling back to a syntax whitelist's guess.

That property is what lets the tier publish captures with no thread list at
all: one cursor is the whole search state, because there is never a second
live alternative whose history could compete. `dfa::nfa::build` grew a
`captures: bool` mode, which P8's tagged Pike form later took up too (there,
several histories *do* compete, and the walk keeps one per state per position
rather than one per path). Every remaining caller uses the flag off (a
harmless,
structural extension: `Node::Capture` compiles to a pair of `Save`
pseudo-states around its child only when the flag is on, and every existing
consumer -- `determinize`'s closure and `pike`'s flattening -- treats a
`Save` state it is never actually given as a transparent epsilon rather than
needing a new case they cannot exercise). Every epsilon walk `onepass`
performs threads the `Save` writes it passes through alongside the states it
collects, in priority order; once the one-pass property holds, there is
exactly one path to any reachable point in the program, so those writes are
never in competition with a different history the way a general NFA's would
be, and nothing has to be rolled back. `emit::onepass` lowers the identical
`OnePassProgram` two ways -- a literal `match` arm per state below a small
state-count threshold, or the same kind of packed disjoint-transition table
P8's tier uses above it -- and `regexity::helpers::onepass` is the runtime
kernel the packed form (and, through `find`/`find_unanchored`, the direct
form's own restart driver) shares with the compiler, exactly as
`helpers::nfa` already is.

Eligibility does not by itself decide *where* a search may start: a program
is anchored, like P8's, and assumes its caller already knows where to begin --
and, like P8's, its restart driver seeds only at UTF-8 character boundaries
over a `str`, through the shared `helpers::onepass::next_start` both lowerings
step by. `emit::regex::onepass_plan_candidate` reports
`ComplexityBound::LinearBytes`
only when the pattern proves its own start (`anchored_to_start`); every other
pattern still gets a candidate, but one that declares
`ComplexityBound::LinearWithRestart` instead of hiding the restart behind a
per-position linear claim, per P9's own requirement.

What keeps this *in progress* is the same missing verification P8 names:
reachable only through `RegexBuilder::force_backend(PlanBackend::OnePass)`,
with its correctness resting on `dfa::onepass`'s own hand-traced tests
against the `regex` oracle rather than a differential-oracle run this
environment cannot perform.

### A reverse backend searches backward from a fixed end instead of forward from an unknown start (P10, in progress)

A wholly end-constrained pattern -- one whose every accepting path passes
through an exact `\z` (`AnchorKind::End`) or a `\Z`/`$`-outside-multiline
anchor (`AnchorKind::EndZ`) -- has a match end the haystack alone fixes:
`bytes.len()`, or one byte earlier when the input ends with the line
terminator. `crate::dfa::compile` already builds a reverse automaton for
every pattern the DFA tier accepts, for exactly the purpose of recovering a
forward match's start (see that module's own docs); this item's whole
contribution is recognizing that, for such a pattern, the position to run
that reverse walk from is already known before a single byte of a long miss
is read, so there is nothing to scan forward for at all.

**Three backward engines, one driver.** An eager mirrored table is the best
answer where determinization succeeded -- one lookup per byte, nothing beats
it -- but it cannot decline gracefully, and before this was generalized a
refused table took the whole reverse candidate with it and the pattern fell
back to scanning forward from byte zero. So `crate::dfa::reverse` compiles the
mirrored program *without* determinizing it, from the same
`crate::dfa::nfa::build` construction the eager tier's own reverse pass uses,
flattened by the same `crate::dfa::pike::flatten`. `RegexBuilder::analyze`
picks whichever engine the pattern affords, reusing an artifact it already
built wherever one exists:

| engine | runtime | bound | chosen when |
| --- | --- | --- | --- |
| eager mirrored table | `helpers::dfa::find_start` | `O(bytes)` | the ordinary DFA candidate built one |
| mirrored program + per-call cache | `helpers::lazydfa::find_start` | amortized `O(bytes)`, worst case `O(bytes × states)` | program is at least 24 states |
| mirrored program, no cache | `helpers::nfa::find_start` | `O(bytes × states)` | narrower than that, where a cache costs more than the closure it saves |

The lazy tier's reverse half *is* the program `crate::dfa::reverse::compile`
would build, from the same mirrored tree with the same arguments, so
`ReversePlan` takes it rather than compiling a third copy; a standalone compile
runs only when that tier declined for a reason of its *forward* half. All three
answer the identical question -- "where does the match ending here begin,
searching no earlier than `from`" -- so `emit::reverse` writes the code around
the call once.

`helpers::nfa::find_start` is the new one of the three, and it is deliberately
**longest**, not leftmost-first: the earliest start is the longest reverse
match, so it records every position a `Match` was reachable at and truncates
nothing, exactly the asymmetry `crate::dfa::determinize` bakes into the eager
reverse table at compile time. Its look conditions read the byte to the *right*
of the position as the preceding one, because `reduce::mirror` has already
swapped `\A`/`\z` and the word-edge assertions to suit a reversed stream --
the same convention `helpers::dfa::find_start` selects its start-state context
by.

**Forward confirmation.** Reversal establishes the span and nothing else. With
the end pinned by the anchor and the start pinned by leftmost, greedy and lazy
quantifiers cannot disagree about that span -- but they can and do disagree
about which capture history produced it, and the backward walk visited the
pattern's alternatives in mirror order rather than in priority order. So a
pattern with groups gets a forward ordered confirmation inside the span
reversal already reduced to: the one-pass machine where the pattern affords
one, and the tagged Pike walk (P8) otherwise. That confirmation reads only the
span, so the candidate stays linear, and it is priced as part of the candidate
rather than treated as free -- `reverse_plan_candidate` reports
`CapturePlan::Inline` and `ValidatorPlan::SpanThenCaptures` for exactly those
patterns.

Because this candidate's value proposition (search backward from a fixed
position) is unrelated to the ordinary DFA candidate's own cost heuristic
(`dfa_beats_the_alternative`, a forward-table-walk judgement),
`RegexBuilder::analyze` does not gate it on that heuristic, nor on the DFA
tier's language check, which the mirrored build re-derives more precisely
anyway. What it does still refuse is right-to-left search, a `push` matcher,
and `heuristics(false)` -- the last because that flag promises every position
is attempted in order, and a walk backward from the end attempts exactly one.

**Priced as a pair, and selected by that price.** `reverse_plan_candidate`
reports the constant factor of *both* traversals -- the backward walk's (one
lookup per byte for a determinized table, the program's state count for either
undeterminized driver) plus the confirmation's (one per byte for a one-pass
machine, its state count for the tagged Pike walk) -- and scores the
confirmation as this candidate's verification cost and its group publication as
the capture term. A candidate that named only its backward half undercut every
forward candidate it was compared against by exactly the work it left out.

With a price, the candidate competes in ordinary selection rather than waiting
for `force_backend`. `emit::regex`'s chain reaches it just below the eager
table -- which wins where it applies, being one lookup per byte with no
confirmation -- and takes it when two things hold: the pattern's own start is
not already anchored (there the forward matcher attempts one position too, so
reversal saves no scan), and the authoritative forward candidate offers no
narrowing at all (`RequiredContent::None` past the eligibility floor: no
leading literal, no first set worth scanning for). That is exactly the shape
P10 exists for -- `[a-z]*\z` re-reads the whole haystack from byte zero to
learn what its last byte already implied -- and it leaves every pattern with a
literal or class to scan for on its forward route. The win is then a real
comparison: the candidate must prove a per-byte worst case (P12's floor, asked
before cost) and cost less than `required_facts.selection`, and the emitted
facts report a compared `BackendPortfolio` rather than an unconditional one.

**What is still outside this backend.** A dialect's multi-terminator `\Z`
(`AnchorKind::EndZAny`) is not a candidate source: its end position is not
always one of exactly two byte offsets the way `AnchorKind::EndZ`'s is, and
`RegexBuilder::analyze` filters it out of `end_anchor_kind`'s result
explicitly rather than attempting a compile that would answer some haystacks
wrong. `AnchorKind::EndZ` itself reaches `emit::reverse` only in principle
today: every automaton tier declines it outright, because a one-byte lookahead
cannot evaluate it (`crate::dfa::nfa`'s `Unsupported::LineAnchor`), so the
two-position search `emit_reverse` emits for it is written for the tier that
one day accepts it rather than for one reachable now.

Unlike P8 and P9, this backend's *shape* rests on machinery
(`CompiledDfa.reverse`, `find_start`) the DFA tier's own tests already
exercise; what is newly unverified is the mirrored-program walk and the
forward-confirmation call site, covered by `dfa::reverse`'s own oracle tests
and by the T1 forcing pool rather than by a differential-oracle run this
environment cannot perform.

### A bounded lazy DFA determinizes on demand, behind a per-call cache ceiling (F2, in progress)

The eager DFA tier (`crate::dfa::determinize`) enumerates every reachable
subset-construction state at build time; that is free to abandon on a
blow-up (`Unsupported::TooLarge`/`TableTooBig`), but it still means the tier
covers only patterns whose *full reachable state count* is itself small. The
Pike-VM floor (P8) never determinizes at all, so it never blows up, but it
pays a fresh epsilon-closure walk on every byte -- including bytes that
revisit a state it has already closed moments earlier.

`crate::dfa::lazy` and `regexity::helpers::lazydfa` add the middle tier: a
DFA state (an ordered, deduplicated set of pending program positions, paired
with the left-context class a look condition needs) is discovered and its
whole transition row computed the first time a search reaches it, then
served from a `BTreeMap`-backed cache for as long as that cache has room. The
cache is sized once *per search call* -- there is no cross-call persistence,
no warmup phase, and no eviction policy to reason about -- and once its
ceiling (`MAX_LAZY_CACHE_STATES`, 256 states per direction) is reached, a
newly discovered state is simply not remembered: its one needed transition is
still computed directly, at the same per-byte cost the Pike-VM floor already
pays for every byte, rather than the search failing, hanging, or growing the
cache without bound.

Both directions are needed for the same reason the eager tier needs both: a
DFA state has forgotten the path it took to reach it, so a forward pass over
an *unanchored* program (built exactly like the eager tier's own forward pass,
with the self-restart loop as the automaton's own lowest-priority
alternative) finds where a match ends, and a reverse pass over the *mirrored*
pattern's program (built anchored, exactly like the eager tier's reverse
pass) walks backward from that fixed end to recover where it began. Both
programs are flattened via `crate::dfa::pike::flatten` -- the identical
function P8's own Pike-VM programs go through -- so this tier's closure and
truncation rules cannot drift from the ones that function's own tests already
exercise; only the *driver* on top (a lazily-populated cache instead of an
always-walked thread list) is new.

**What this slice does not implement.** Capture publication: like the eager
table tier, this backend is capture-erased, and a captured pattern declines it
(`BackendDecline::CapturesUnsupported`) rather than emitting a module whose
`NCAPS`/`NGROUPS` disagree with the pattern's real group count. Unlike the
Pike-VM floor beside it, no tagged form is built here: a lazily determinized
subset has merged the alternatives whose capture histories differ, which is
precisely what the tagged Pike walk keeps apart.
Ahead-of-time specialization of frequently-entered states (the TODO item's
"Regexity can spend additional build time precomputing high-value states");
this slice's cache is populated purely by what one search call visits, with
no build-time seeding. And, like P8's Pike-VM floor and P9's one-pass tier,
this backend is reachable only through
`RegexBuilder::force_backend(PlanBackend::LazyDfa)`: its correctness rests on
hand-tracing the runtime driver's closure/step algorithm against the
identical rules `dfa::determinize` and `dfa::pike` already rely on (see
`regexity::helpers::lazydfa`'s own module docs and tests), not on a
differential-oracle run, because the environment this was built in cannot
execute one.

### A symbolic work equation and a static CPS bound sit above the per-candidate score (P12/P14, in progress)

`ComplexityBound` (`crate::emit::plan::candidate`) already names *what shape*
of work a candidate does -- linear, linear-times-states, restart-multiplied,
or unbounded backtracking -- independent of the calibrated `PlanScore` a
candidate is ranked by. Two gaps this slice narrows, without touching how
candidates are *selected* (which remains `PlanScore` alone, exactly as
before):

First, that shape was computed by every `*_plan_candidate` function (P8's
`nfa_plan_candidate`, P9's `onepass_plan_candidate`, P10's
`reverse_plan_candidate`, and F2's `lazydfa_plan_candidate`) but discarded the
moment it reached `primary_backend_portfolio`: `BackendAttempt` carried only a
`PlanScore`, so `CodegenFacts` could report *how expensive* an alternative
was but never *what shape of guarantee* it carried. `BackendAttempt` now
carries its own `ComplexityBound` alongside the score, defaulting to
`ComplexityBound::Unspecified` for every backend still recorded through
`BackendPortfolio::unconditional` (the ~30 count-kernel families P7 has not
migrated yet) rather than silently defaulting to a bound -- favorable or not
-- nothing computed. `PlanCandidate::work_equation` turns a candidate's score
and bound into one `WorkEquation`: `expected_total(n)` and, where the bound
proves one, `worst_case_total(n)`, so a caller reads one coherent equation
over haystack length instead of recombining a scalar and a shape by hand.

Second, `crate::emit::plan::cps_bound::CpsWorkBound` gives the CPS backend
the "static `work_bound(max_haystack_len)`" P13 depends on and P14 calls for,
built entirely from ambiguity analysis `emit::analysis` already had:
`has_ambiguous_general_loop` (a general loop that can re-enter itself at more
than one input position -- the catastrophic-backtracking shape no chained-point
count bounds) reports `CpsWorkBound::Unbounded`; otherwise
`unbounded_ambiguity_exponent`'s own already-justified exponent algebra gives
a polynomial degree (`ComplexityBound::PolynomialBytes`), with the unanchored
search's own `O(n^2)` as the zero-ambiguity baseline. `primary_backend_portfolio`
and `emit_forced_backend`'s `Cps` arm both now report this real bound for the
CPS entry instead of `Unspecified`.

**What this slice does not implement.** P12's full acceptance ask -- rejecting
any plan whose worst-case bound violates an operation's safety floor before
minimizing expected cost, and gating calibration so a worse complexity class
can never win outside a documented, bounded crossover range -- is not wired
into selection anywhere; `WorkEquation` and the newly-threaded
`ComplexityBound`s are visible through `CodegenFacts` but do not yet feed
back into which candidate is chosen. P13's consuming half of `CpsWorkBound`
-- a generated haystack-size band that reads `work_bound(max_haystack_len)`
to decide whether CPS is admitted into that band -- does not exist yet either:
no dispatch arm this slice adds calls `CpsWorkBound::of` or `work_bound`
outside its own tests and the two reporting call sites above. Both remain
exactly the outstanding work their TODO items describe.

### Emission budgets use structural units

Generated source bytes are measured and gated, as is isolated linked `.text`,
but neither is available when the emitter must decide whether to expand a
candidate. Token spelling is also a poor predictor of machine code: the two
maintained size baselines deliberately disagree by large factors. Strategy
selection therefore budgets the structural unit that causes each expansion:
512 emitted matcher functions, 64 Shift-And states, 256 alternation dispatch
entries, 64 first-byte members, and 4,096 pure-literal expansions. Crossing a
budget selects the corresponding counted, table-driven or general fallback.

This is a hard bound rather than a byte estimate fitted to one compiler. The
codegen-size and linked-text baselines cover small, medium and deliberately
oversized patterns, while `regress_emit_budget` proves that repeat count and
nesting stop increasing emitted functions after the budget is exhausted.

Instruction counts below are from `valgrind --tool=callgrind`, which is
deterministic — repeat runs on this machine agree to within 0.004%, so these
differences are real rather than timing noise. Wall-clock measurement was
useless at this scale: the compile-time benchmark's own total varies between
5.1 ms and 8.5 ms run to run, a ±40% spread that swamps everything below.

**A faster hasher** ([M-FAST-HASHER](https://microsoft.github.io/rust-guidelines/guidelines/performance/#M-FAST-HASHER)).
There are no hash maps on the matching path at all — every `HashMap` and
`HashSet` in the workspace is in the compile-time pipeline — so this could only
affect macro expansion. Under callgrind, all hashing together is 10,718 of
50,604,844 instructions for the full codegen benchmark: **0.021%**. Replacing
SipHash could recover a fraction of that. Not worth a dependency.

**Preallocating vectors** ([M-INITIAL-CAPACITY](https://microsoft.github.io/rust-guidelines/guidelines/performance/#M-INITIAL-CAPACITY)).
`with_capacity` is already used where the size is known. Of what remains:

- *Codegen.* Vector growth is 2.56% of the codegen benchmark, but nearly all of
  it is inside `proc_macro2`'s token-stream building. Growth of vectors this
  crate actually declares is 0.012%.
- *Runtime.* The one real candidate is `find_all` in `helpers/search.rs`, which
  accumulates every match of a right-to-left scan. On a match-dense haystack,
  preallocating `n / 4` slots does win **1.29%** — but the final match count is
  not knowable in advance, and the only available estimate derives from
  haystack length. For a 1 MB haystack containing two matches it reserves a
  quarter-million `Match` slots — several megabytes — to hold two. Clamping the
  estimate to a defensible ceiling keeps memory bounded but gives back nearly
  all the gain: **0.16%** on the dense case, under the 1% threshold this repo
  treats as noise, and measurably *negative* on the sparse one.

The tradeoff is the finding: the win is only available at a memory cost out of
proportion to it, so `find_all` keeps `Vec::new` and its amortized growth.

**Eliminating the capture pre-scan.** `parse_with` walks the pattern once
before parsing it, purely to learn the total capture-group count, and then
reconciles that total against what the parser itself counted. The obvious
optimization is to fold the count into the parser's own traversal and delete
the pre-scan. Instrumented under callgrind, a pre-scan costs **352 to 2,000
retired instructions**, against **727,000 to 9,700,000** to compile the
patterns in the codegen benchmark — between **0.02% and 0.05%** of compilation.

The cost of taking it is disproportionate. The capture total is not a
statistic: it is what disambiguates an octal escape from a backreference, so
the two walkers disagreeing changes *parsing decisions*, not a counter. The
reconciliation assertion turns that divergence into a loud build failure, and
merging the walkers is precisely what removes the second opinion that makes the
assertion possible. A 0.03% saving does not buy the removal of a correctness
guard.

**Fusing the leading-run scan with the loop it confirms.** The `ClassRun` start
optimization refuses a position whose class run is shorter than the pattern's
minimum repeat, which turns a dense wide class such as `[A-Za-z0-9+/]{32}` from
O(n · min) into O(n) — the redaction benchmark went from 0.09× the `regex`
crate to 1.01×. Where every candidate *succeeds*, though, the scan was pure
overhead: it confirmed a run that the matcher's own loop then re-walked, which
cost `[a-z]{40}` over all-lowercase text **+22.5%**.

The fix is to let the loop believe the scan. `next_start` confirms exactly `min`
member bytes before returning a position, so the loop that `min` came from can
enter with `min` characters already consumed. That needs no channel at runtime,
because the number is a constant of the pattern: the emitter simply emits a
second copy of the loop whose prologue is `end = pos + min, count = min`
(`emit/emitter/loops.rs`), and hands it to `run_forward` in place of the plain
entry point (`emit/regex.rs`). What it needs instead is three conditions, each
of which the emitter checks rather than assumes:

* **Only `run_forward` may use it.** It is the one caller that attempts a match
  exactly where `next_start` said to. The module's public `entry` — which
  `push` and the reverse search enter at positions of their own choosing —
  stays unfused.
* **Only the loop the scan speaks for.** The confirmed run is a fact about the
  class the scan was built from, so the emitter matches the loop by the
  *address* of its class node, not by an equal class found elsewhere.
* **Only an all-ASCII class.** The scan confirms bytes and the loop counts
  characters, so the two agree only when no member is multi-byte. A class that
  also takes high characters (`include_high`) is not fused.

If the confirmed loop turns out not to be the entry point — under a capture, say,
whose own state must run first — the fused copy is dropped again rather than
emitted dead.

The measured result, on the feature suite: `loop/bounded-large` (`[a-z]{40}`
over all-lowercase, the case that motivated this) **1,888,671 → 360,414, 5.2×**;
`loop/bounded-small` and `prefilter/none-hit` −43.6%; `run/min-4` −52.0%,
`run/min-8` −50.3%, `run/min-16` −50.1%, `run/word-8` −25.2%, `run/min-32`
−14.9%; the four `io/*` replace cases −15% and the two `push/*` cases −27% and
−36%. No case regressed. The second loop copy costs build time: the largest
move in the `codegen` target's Gungraun results is `class-heavy` at +1.0%.

**Vectorizing variable-width byte runs.** For a variable repeat with a minimum
of at least eight bytes, `RangeScanner::find_run` classifies a 32-byte AVX2
window once and intersects shifted membership masks to identify every start
with `min` consecutive members. Windows overlap by `32 + 1 - min`, so no valid
start can fall between them. Exact repeats retain the scalar window: applying
the mask strategy there made large fixed minima advance by as little as one
byte and caused severe regressions.

This changed `rebar/words-long-en` from **571,702 to 251,691 retired
instructions (-56.0%)** and its exact wall time from about **192 us to 16.4
us**, versus **155.4 us** for `rust/regex` (about **9.5x faster**). The
unbounded English-word case also improved by 44.3%, while the complete
instruction-count suite had no regression above 1%.

**Counting the run in characters when no byte can.** The scan above is a byte
scan, so it needs a byte test that decides membership. A `\p{...}` class gives
it neither half: its ASCII membership is only approximated at compile time, and
it takes some high characters and not others, so no byte test can say whether a
byte continues the run. Such a class used to fall all the way back to
`FirstSet`, which throws the run requirement away — and the requirement is
exactly what makes the pattern slow without it, since every rejected position
then pays the whole minimum before failing. The cost was linear in the minimum,
which is that redundancy and nothing else: `\p{L}{8,13}` over Russian text cost
**4,845,555** retired instructions and `\p{L}{16,20}` **8,312,427**.

So the requirement is kept and a decode is paid for it (`CharClassRun`). The
skip is the whole point and it survives the change of unit: if the member run
starting at *s* is shorter than the minimum, then the run starting at any
character *inside* it is shorter still, so all of those positions fail for the
same reason and the next candidate is the character after the one that stopped
it. Each character is visited a bounded number of times where the unscanned
search visits it `min` times. The count is bounded at `min` for the same reason
the byte scan bounds its window — counting to a run's true end would be
quadratic on a haystack that is one long run, and nothing is lost, because the
only outcome that skips is a short run and a short run ends within the bound.

The scanner now returns both the candidate start and the byte endpoint of the
confirmed characters. A dedicated `run_forward_confirmed` handoff passes that
endpoint only to the fused entry loop; every other start scanner retains its
single-offset return. This is required for UTF-8 because `start + min` is not a
character endpoint. General-category `Letter` runs also classify common
Cyrillic UTF-8 sequences directly and fall back to the complete category table
for every other scalar. An exhaustive scalar test pins that fast path to the
same answer as `unicode-general-category`.

Measured in isolation: `rebar/letters-ru` **2,353,116 → 1,015,481, −56.8%**
from the previous scanner and **−79.0%** from the original 4,845,555 path.
Seeding the run count with the character that opened it avoids classifying that
character twice. The exact rebar workload now runs in **606–659 us** versus
**638–664 us** for `rust/regex`, where it was initially 3.6x slower.

Two other ways out were rejected before this one. *Runtime adaptation* —
disabling the scan once it stops paying — fails because `next_start` is called
once per match, not once per search, so a counter in the hoisted closure resets
constantly; a process-wide atomic would work but makes results order-dependent
and would break the determinism the instruction-count baselines rest on.
*Widening `next_start`'s `Option<usize>` return* to carry the run end through
the shared macro interface would fuse loops this scheme cannot, but it puts a
second word in the return of every start scanner, including the patterns that
have nothing to say in it.

### Shrinking the capture-slot array

`Caps<N>` is `[Option<(usize, usize)>; N]` — 24 bytes for 16 of payload, since
`Option<(usize, usize)>` has no niche — and it is re-initialised to all-`None`
inside the start-position loop, once per candidate start. `N` is not the
capture-group count but every internal slot as well: bounded-loop counters,
nullable-loop progress marks, atomic-group saves. Packing a slot into 16 bytes
with a sentinel, so that a third of that reset disappears, is the obvious move.

It was measured first, and there is nothing there. The test is a pattern that
fails at every byte with no prefilter to skip anything — `(?s)(.)[^y]` over
200,000 bytes of `y`, so the reset is paid once per byte — with unreachable
capture groups appended to raise `N` without changing what is matched. Retired
instructions, whole program:

| extra groups | 0 | 8 | 16 | 24 | 32 | 40 | 44 | 48 | 52 | 60 |
|---|---|---|---|---|---|---|---|---|---|---|
| Ir (M) | 5.085 | 5.087 | 5.085 | 5.085 | 5.088 | 5.087 | 5.085 | 4.488 | 15.688 | 16.489 |

Up to about 49 slots the reset costs **nothing at all** — the numbers agree to
0.06%, which is the noise floor of a deterministic tool. LLVM inlines the entry
function into the start loop and sees that a failing attempt reads none of those
slots, so the initialisation is never emitted. Past that count it gives up and
emits a real per-candidate `memset`, and the cost appears all at once: about one
instruction per slot per candidate.

So the packing would buy zero on every pattern below the cliff and about a third
of a cost that only exists above it. `([a-z]+) ([a-z]+)`, the suite's capture
case, has `NCAPS = 3`. The extra arithmetic on every slot read and write would be
paid by every pattern, and the sentinel is not free to choose either: `(0,
usize::MAX)` is a *stored* value in loop-counter slots, so the encoding has to be
checked against every slot kind the emitter allocates rather than against capture
groups alone.

Hoisting the array out of the start loop and clearing it lazily would remove the
cost above the cliff outright, but it trades an invariant the generated code gets
for free — every attempt begins all-`None` — for a clear that must be provably
complete on every failure path, including the backtracking paths that restore
saved slots. Against a cost that no realistic pattern pays, that is not a trade
worth making. If a pattern ever does cross 49 slots and complain, this is the
answer to reach for.

The `caps/groups-{2,8,16,32}` cases vary `N`: one pattern shape,
`token=` followed by the same 32 characters of the same class cut into 2, 8, 16
or 32 groups, so the scanning work and the match count are identical across the
four — 175 matches each — and only the slot count moves. They cost 228,824 /
300,015 / 358,602 / 491,774 instructions, about 45–70 per extra group per match,
rising smoothly. They measure the *recording and reading* of slots, not the
per-candidate reset the table above is about: they have a literal prefilter and
therefore very few candidates.

The instruction-count suite pins all three generated search loops immediately
below and above 49 internal slots:

| entry loop | 24 extra groups | 26 extra groups |
|---|---:|---:|
| forward (`caps/reset-*`) | 1,572,478 | 1,572,480 |
| confirmed forward (`caps/reset-confirmed-*`) | 1,973,610,250 | 1,973,741,323 |
| right to left (`caps/reset-rtl-*`) | 2,621,063 | 2,621,063 |

The ordinary cases use `(?s)(.)[^y]`; the confirmed-forward cases begin with
`[a-z]{4}` so the class-run scanner hands almost every position in the all-`y`
corpus to `run_forward_confirmed`; and the .NET right-to-left cases exercise
`run_backward_from`. The former cliff is absent on the current toolchain in all
three loops: LLVM eliminates the reset on both sides of the boundary. Keeping
each pair in the baseline means a compiler or codegen change that restores a
per-candidate clear is visible rather than rediscovered by accident.

### What a search costs in memory

Right-to-left iterators materialize matches before yielding them in text order,
so their peak memory is linear in match count as well as input length. The
checked-in 1/64 KiB scaling cases make that cost explicit:

| operation | dense 1 KiB / 64 KiB | sparse 1 KiB / 64 KiB |
|---|---:|---:|
| match iteration | 33,792 / 2,162,688 B | 1,280 / 98,304 B |
| capture iteration | 230,400 / 14,745,600 B | 2,816 / 294,912 B |
| literal replacement | 68,608 / 4,390,912 B | 2,528 / 187,072 B |

The corresponding instruction baselines cover the same matrix. Capture
iteration is deliberately the expensive arm because every retained result owns
its capture slots; literal replacement uses the capture-blind `Match` path.
Exact peak-byte gates and the instruction gate make any change in either slope
visible.

`tests/allocation.rs` counts allocation calls and bytes at fixed input sizes,
which is the instrument for the guarantee it holds: that pushing allocates
nothing however long it runs. It says nothing about the one allocation whose
size *scales with the input*. `Memo::allocate` is `vec![0; stride * points]` —
`points × ⌈(len + 1) / 64⌉` words, zeroed eagerly — taken on the ambiguous path,
which is the path an adversarial input steers into.

`benches/memory.rs` prices it, with a global allocator that tracks live bytes and
remembers the high-water mark rather than accumulating. Peak, not total: what an
embedded or streaming user needs to know is the maximum resident, and a
cumulative counter cannot report it because it never subtracts.

| haystack | 1 KB | 64 KB | 595 KB |
|---|---|---|---|
| unambiguous pattern | 1,024 | 65,536 | 609,280 |
| ambiguous, memoized | 3,064 | 188,536 | 1,751,800 |

The control row is the haystack and nothing else. The difference is the table:
fifteen memo points at one bit per position, so 1.9× the haystack at every
length. That is the number to weigh a lazily-populated alternative against.

Unlike every other benchmark here these numbers are gated *exactly*, and against
the checked-in file rather than against a merge base. Bytes requested by this
crate are a property of the code, not of the host, the SIMD arm or the
compiler's inlining decisions, so there is nothing to smooth over and a runner
reproduces a developer machine byte for byte. The job lives in `nightly.yml`
rather than `ci.yml` because changing search memory should be a decision, not a
blocked pull request.

### Baking the scanner into generated code

A generated matcher reaches its byte-class scanner through a module-level
`OnceLock`: the ranges are literals in the token stream, but `RangeScanner::new`
turns them into a heap allocation behind a lazy cell, so every scan pays an
atomic acquire load, a pointer chase to the cell and another to the boxed slice.
The ranges are known at compile time, so a `const fn` constructor and a plain
`static` look like free money -- and the short-input regime is where this crate's
two worst published results live (`is_match` on an address at 0.52x, on a UUID at
0.68x), which is exactly the regime where per-call setup would dominate.

Measured before implementing. An already-initialised `OnceLock::get_or_init`
costs **8 instructions** per access, measured on its own over a million accesses
with hoisting suppressed. Against the four cases the change was supposed to move:

| case | instructions per call | scanner calls per call | `OnceLock` share |
|---|---:|---:|---:|
| `class/range-ascii-short` | 1,268 | 5 | 3.2% |
| `prefilter/substring-short` | 352 | 0 | 0% |
| `surface/is-match` | 196 | 0 | 0% |
| `length/uuid-accept` | 952 | 0 | 0% |

Three of the four never touch a `RangeScanner` at all. `prefilter/substring-short`
spends 26% of the whole program in `memchr`'s `memmem` searcher;
`length/uuid-accept` is an anchored pattern, so there is no start scan to
accelerate, and 18.6% of that program is `Lines::next` walking the corpus. On
`surface/is-match` the entire construction of the scanner -- once, for the whole
run -- is 173 instructions. **Per-call setup is not where the short-input gap
lives**, which was the question worth answering.

The 3.2% upper bound on the one case that does use a scanner would not be
recovered in full either. `Path` folds in the backend chosen by
`std::is_x86_feature_detected!`, which is a runtime answer by construction, so a
`const` scanner cannot carry it: the lazy cell moves to a process-wide backend
cell rather than disappearing. What is left after that is the pointer chase and
letting LLVM see the range count -- against a public API addition and a
restructuring of a SIMD type that is property-tested against a scalar oracle.

## Capture helpers are not generic over the capture count

`build_captures` and `fill_locations` (`helpers/search.rs`) accept
`&[Option<(usize, usize)>]`, not `&Caps<N>`. They were once generic over the
capture count purely because that is the type the generated matcher holds, and
neither ever used `N` for anything: both walk the slots as a slice. The `const
N` therefore bought nothing and cost one instantiation of each helper per
distinct capture count per downstream crate.

Collapsing them to a slice is a win on both halves at once, which is not what
outlining shared code usually does. A twenty-pattern downstream crate builds
cold in 8.36 s rather than 8.65 s (-3.4%) and links 1,480 fewer bytes. Runtime
*improves* rather than paying the expected extra-call penalty --
`surface/captures` -6.5%, `surface/replace-template` -7.2%, `surface/replace-all`
-3.6%, `io/push-replace-*` -3.3%, `io/replace-all` -3.2%, with nothing regressed
-- because one shared copy of each helper stays hot in icache and inlines
uniformly, where several near-identical copies did not.

The other capture-count generics in that module stay generic. `run_forward`,
`run_backward_from`, `count_matches`, `for_each_match_rtl` and `count_matches_rtl`
are generic over the *function items* of the pattern they drive as well as over
`N`; they are per-pattern by construction, and de-monomorphizing them would mean
an indirect call into code that can no longer specialize on the matcher. That is
the runtime risk the item warned about, and it applies to those five and not to
the two capture helpers.

## Whole-match APIs erase large capture arrays

Forward patterns with at least sixteen capture groups emit a second matcher with
the captures erased. `find`, `find_iter`, and `count` use that matcher because
they need only the whole-match span; capture-producing APIs continue through the
original matcher. Backreferences and capture conditionals exclude the
optimization because erasing the state they read would change the language.
The threshold limits duplicated generated code to patterns where capture-array
traffic is large enough to justify it.

This distinction matters for combined real-world patterns. The 88-pattern Veryl
lexer alternation carried 89 capture slots through every `count-spans` match
before the split. One Callgrind execution spent 14,784,799 instructions, 29.0%
of the program, in `memcpy`. The span-only path removes `memcpy` from the
reported profile and reduces the total from 50,959,368 to 25,812,166
instructions. Isolated wall time falls from 6.88 ms to 3.93 ms, versus 5.66 ms
for `regex-automata`, turning a 1.75x loss into a 1.44x win. The same mechanism
also removes the large capture-array cost from the 96-pattern Nosey Parker
alternation, although its remaining branch-dispatch work still requires a
shared multi-pattern engine.

## The case-insensitive backreference probe, fused; the codegen half, refused

`ascii_ci_eq` (`helpers/backref.rs`) made three passes over the two spans it
compares -- `is_ascii` on the group, `is_ascii` on the candidate, then
`eq_ignore_ascii_case` on both -- so it scanned both spans to completion before
it could discover it was not allowed to use the fast path at all. It now makes
one, testing the high bit and the folded equality of each byte pair together.

The pass may stop early on either answer, and both early stops are sound.
Reaching index `i` means every byte before it was ASCII on both sides, so `i` is
a character boundary in both spans and the characters there are ASCII. A
non-ASCII byte there means the fast path cannot decide and must decline; a fold
mismatch between two ASCII characters is final, because no fold orbit relates
two distinct ASCII characters -- the invariant `no_fold_orbit_relates_two_ascii_
characters` asserts exhaustively over all 16,384 pairs.

`backtrack/backref-casei` falls 15.6% and `backtrack/backref-casei-long` 9.8%.
`backtrack/backref`, the case-sensitive form of the same pattern over the same
corpus, does not move, which is the shape the change should have.

The other half of that idea -- letting a `&str` matcher use the byte-wise
`backref_forward_ci_ascii` when the compiler can prove the referenced group
captures only ASCII -- **is unsound and was not done.** Proving the *group* is
ASCII says nothing about the *candidate*, which is arbitrary haystack text: `k`
folds to U+212A KELVIN SIGN, three bytes to one, so an all-ASCII group must
still match text the byte comparator would reject on length alone. `(?i)(k)\1`
matching `k\u{212a}` is required behaviour, pinned by
`ascii_group_folds_against_non_ascii_text`. Only `regex::bytes` matchers, where
there are no characters to fold, can take the ASCII comparator -- which is
exactly the `self.bytes` condition already in `conditionals.rs`.

## A mixed ASCII / non-ASCII class does not want the bitmap

The proposal was that one non-ASCII member -- an `é` in `[a-zA-Z0-9_é]` --
disqualifies a whole class from the branchless 128-bit ASCII bitmap and drops
it, ASCII majority and all, to a comparison chain. Splitting at U+0080 and
giving the ASCII half the bitmap looks obviously right. **It is 10-14% slower,
in both encodings, on both ends of the range-count scale.**

The suite had no mixed class at all, so two were added first, both over
`Corpus::Prose`, where the non-ASCII member never matches and therefore costs
whatever it costs on every character:

| case | ranges | chain | hybrid |
| --- | --- | --- | --- |
| `class/mixed-ascii-nonascii` | 5 | 1,823,298 | 2,073,042 (+13.7%) |
| `class/mixed-scattered-33` | 33 | 254,230 | 280,213 (+10.2%) |

Re-encoding the split branchlessly as `(c < 128 && bitmap) \|\| matches!(high)`
rather than `if c < 128 { bitmap } else { matches!(high) }` recovered
0.8 points and no more: 2,057,626 on the narrow case.

The premise is what is wrong. A mixed class does **not** fall to a comparison
chain: `items_test` routes any class of four or more ranges into a single
`matches!`, and the compiler lowers that to a decision tree over the whole
class, non-ASCII members included. Against that, the split adds a boundary test
and a 128-bit shift -- two machine words on x86-64 -- to buy a branch the
decision tree was already making for free. The 33-range case rules out the
obvious escape, a range-count threshold: the wide class is the shape where a
bitmap should shine most and it loses by the same margin.

Both benchmark cases stay. The measurement gap the proposal identified was
real, and these are the two cases that close it.

## A push window is sized from the pattern's own character widths

`push_bounds` converts a match width in characters to a window in bytes. It used
to do so with a flat `if bytes { 1 } else { 4 }`: every `&str` push matcher
assumed every character it could match might be four bytes. It now asks the
reduced tree what the widest character it can actually match is,
`Node::max_char_bytes`, which is the maximum of `len_utf8` over the tops of the
ranges of every class the pattern contains.

The multiplier is load-bearing three times over, because `WINDOW` is the
matcher's entire memory footprint, `Window::new` zeroes it, and `Partial::decided`
holds a match back until `start + MAX_MATCH_LEN <= len`:

| pattern | `MAX_MATCH_LEN` | `WINDOW` |
| --- | --- | --- |
| `[a-z]{4,8}` | 32 → 8 | 1,067 → 1,037 |
| `[A-Za-z ]{20,60}` | 240 → 60 | 4,219 → 1,089 |

The direction it must never err in is down: over-retaining costs memory, and
under-retaining is a silently missed match at a block boundary. So the width is
taken from the *reduced* tree -- case folding and `\p{...}` resolution both widen
a class, and a width computed before either and used after would under-estimate
-- and anything not enumerable there, a negated class, a Unicode property name,
a backreference, answers 4.

**This exposed a latent bug, which is the more valuable half of the change.**
`MAX_MATCH_LEN` was computed from `width()`, which counts what a match
*consumes*. A lookahead reads past the end of the match without consuming, so
`a(?=bc)` claimed a one-character match window and the window discarded the `a`
before the `c` arrived. The flat 4x had been hiding it: four bytes of slack
happened to cover two characters of lookahead. `Node::max_lookahead`, the mirror
of the existing `max_lookbehind`, now feeds the bound, and an unbounded
lookahead under `push` is rejected with an error rather than silently
under-retained -- as an unbounded lookbehind already was.
`tests/push_metamorphic.rs`, which enumerates every way of cutting every
haystack into blocks, is what caught it and what gates it.

The cost is real and small: `push/wide-window` +1.18%, `push/narrow-window`
+0.27%, and the four `io/*` streaming cases unmoved. A smaller buffer fills more
often. Four times less memory and a match settled four times sooner is worth
1.2% of the instructions on the widest push pattern in the suite.

## Shift-And runs four interleaved chains, not one

`d = ((d << 1) | init) & b[c as usize]` is three operations with each iteration's
input being the previous iteration's output. One haystack unit per iteration, and
the loop is latency-bound: the machine's other ports sit idle waiting on `d`.
Hoisting the match test out of the loop was worth about 4% precisely because the
test was never the constraint.

The fix is to give the machine four chains it can retire in parallel. The haystack
splits into `LANES = 4` segments of `seg` units each, and one interleaved loop
advances four independent `d[l]` registers. Nothing about the recurrence changes;
there are simply four of them in flight, and the dependency stalls of one fill with
the work of the other three.

**Why the union of the lanes is exactly one serial pass.** Lane `l` starts with
`d = 0` at `l * seg` and owns match *starts* in `[l * seg, (l + 1) * seg)`. Starting
from zero is the same fresh state a serial scan has at position 0, so a lane can
never report a match that began before its segment. It then runs `OVERLAP = 63`
units *past* its segment end, which covers every match that starts on its last unit:
the packing bounds a pattern at 64 positions by construction, so a match starting at
unit `p` ends by `p + 63`. Every start position belongs to exactly one lane and is
scanned to its full possible extent, so no match is lost and none is double-counted.
Spurious hits are impossible in the other direction too — a set bit in `d`
corresponds to a match lying entirely within the units that lane has consumed.

`PARALLEL_MIN = 4096` keeps short haystacks on the serial loop, where four lane
setups and four tail loops would cost more than the stalls they remove. The UTF-8
variants build their four `Chars` iterators with segment starts rounded down to a
character boundary, so a lane never begins mid-sequence.

**The trade, stated plainly.** Early exit gets weaker. `shift_and_any` promised that
a matching haystack costs only as much as its prefix; it now costs as much as the
prefix of the *lane* that matched, and the early-exit test only runs every `CHUNK`
iterations. That is a real cost, and it falls entirely on *hit* cases. The case this
is for — a set used as a router or a filter, where `set/literal-poor-miss` is the
largest of the six `set/` cases by an order of magnitude — is the miss.

**The measurement, and why the two metrics disagree.** Wall clock, back to back on
one binary:

| case | before | after | |
|---|---|---|---|
| `set/literal-poor-miss` (UTF-8 path) | 170,597 ns | 135,958 ns | **−20.3%** |
| `set/literal-poor-hit` (UTF-8 path) | 219,399 ns | 178,681 ns | **−18.6%** |
| byte path, miss | 149,576 ns | 126,446 ns | **−15.5%** |
| byte path, hit | 193,275 ns | 179,155 ns | **−7.3%** |

Instruction counts tell a different story on the hit case: `set/literal-poor-miss`
falls 6.9% but `set/literal-poor-hit` *rises* 17.8%. Both numbers are right. The hit
case genuinely retires more instructions — the weakened early exit means three lanes
keep scanning after the fourth has found something, and the chunked test overshoots.
It is nonetheless 18.6% faster, because instruction count models neither the
dependency stalls that were removed nor the instruction-level parallelism that
replaced them. This is the one change in the performance backlog where the instruction-count
gate is the wrong instrument, and it is recorded here rather than silently
re-baselined.

## The SIMD arm a benchmark measures is a build flag, not a fact about the host

Every published instruction count in this repository comes from one backend:
whichever one the measuring machine detects, which on every machine this project
has run on is AVX2. The other arms are executed only by
`every_backend_agrees_with_the_scalar_oracle`, which asserts that they agree with
a scalar reference and measures nothing at all.

That is a gap with teeth, because two tuning constants are shared by all of them.
`RangeScanner`'s nibble-table threshold and its SSE2 fall-back-to-scalar cutoff
were both fitted against the AVX2 arm — one from a single case, the other not
measured at all — and both turned out to be wrong for the arms nobody could run.

So `select_backend` reads a `cfg`:

    --cfg regexity_backend --cfg regexity_backend="scalar"

and a Gungraun run can rebuild the feature suite with it:

```
CARGO_TARGET_DIR=target/gungraun-scalar \
RUSTFLAGS='--cfg regexity_backend --cfg regexity_backend="scalar"' \
cargo bench --bench features -- --gungraun
```

Three choices in that mechanism are load-bearing:

- **A `cfg`, not a Cargo feature.** The flag must be absent from an ordinary
  dependency build without anyone remembering to keep it absent, and it must not
  grow the public API. Naming an arm the target has no backend for leaves the
  `FORCED` constant undefined and fails the build, which is what should happen:
  an arm that silently fell back to the detected one would produce a plausible
  number for the wrong backend.
- **The selected arm remains observable.** `selected_backend_name` reports what
  `select_backend` returns, so a calibration harness can reject a `--cfg` that
  stopped reaching the library instead of recording the detected backend under
  the requested name.
- **There is no `"avx2"`.** Calling a `#[target_feature(enable = "avx2")]`
  function on a CPU without AVX2 is undefined behaviour and a build flag cannot
  know what it will run on. A host that has AVX2 already reaches that arm as
  `native`; one that does not cannot measure it at all. Every forceable arm is
  one that every CPU of the target can execute.

The per-arm numbers are report-only. They are absolute counts from one machine,
so they cannot gate; what gates is the merge-base comparison in `release.yml`,
which measures whichever arm its runner selects.

## A filtered Gungraun run does not isolate compiler layout

Every Gungraun case compiles into one binary, so LLVM's inlining and layout decisions
are shared across all of them and changing the code emitted for a single pattern
moves cases that pattern has nothing to do with. That is not a hypothesis:
`class/range-high` (+4.3%), `backtrack/lookbehind` (+16%) and `anchor/in-alternation`
(+5.7%) were each isolated after being reported as regressions and each turned out to
be instruction-identical, one of them from byte-identical generated source. Ten cases
in that one change moved by more than the gate's 1% tolerance for reasons no per-case
work explained, and a gate that cries wolf at that rate is one reviewers learn to
wave through. Gungraun's filter limits which benchmark executes, but does not
change what was linked. A suspicious movement therefore needs a deliberately
single-case build before it is attributed to the matcher itself. The shared
binary remains the gate because it is what a program linking the crate receives.

## ci-Teddy verifies the bucket the vector already computed

The AVX2 loop computes `tied`, a per-lane byte whose set bits name exactly the
literals whose 3-byte fingerprint matched at that lane. It used to throw that byte
away, keeping only "was it nonzero", and then per candidate re-ran the *scalar*
`fingerprint` — three table loads and three ANDs to recompute a value still sitting
in a register — before calling a `verify` that walked **every** literal.

Now one store per candidate-bearing chunk keeps the 32 lane bytes, and `verify`
takes the bucket and walks only its set bits, lowest first. The literals are held in
priority order, so lowest-bit-first *is* leftmost-first; no ordering logic is needed.

**Why skipping the other literals is sound.** If literal `i` matches at `s`
case-insensitively then `hay[s + k]` and `lit[k]` are `eq_ignore_ascii_case` for
every `k`, which forces `hay[s + k] | 0x20 == lit[k] | 0x20`: an ASCII letter pair
folds to the same byte, and any other `eq_ignore_ascii_case` pair is already equal.
Both nibbles therefore agree at all three fingerprint positions, so all three tables
carry bit `i` and their AND keeps it. A literal outside the bucket cannot match, and
`restricting_the_verify_to_the_bucket_never_loses_a_match` pins this by sweeping
every byte at every fingerprint position against a verify that ignores the bucket.

This depended on the vector fold and the scalar fold agreeing. They did not until
the `| 0x20` fix, which is why the idea was blocked before.

### The benchmarks this item named did not run this code

`prefilter/teddy-hit` and `prefilter/teddy-miss` are `Sherlock|Watson|Baker`, which
is *case-sensitive* and therefore aho-corasick's Teddy — a different searcher.
`CiTeddy` is only selected for a pure case-insensitive alternation of 5..=8 literals
of at least `FP` = 3 bytes. Nothing in the suite had that shape, so `CiTeddy` had **no
benchmark at all** and changes to it moved no number. Confirmed by expanding the
generated source: `(?i)abc|def|ghi|jkl|mno` does not select it (all-letter literals
fold to character classes and take the CPS path), while five three-byte words with
the case-insensitive flag do.

`prefilter/ci-teddy-{hit,miss}` (`the|and|for|but|not`, the ci counterpart of
`literal-set-*`) now cover it, validated against the regex crate at 1589 matches.

### The numbers, and one that is not what it looks like

Held like for like — same binary layout, same plumbing, only the candidate handling
differing — the optimisation is worth **−11.2%** on the candidate-heavy case:
455,510 → 404,652 instructions. Against `HEAD`, `prefilter/ci-teddy-hit` goes
478,189 → 404,652, **−15.4%**.

`prefilter/ci-teddy-miss` rises 119,000 → 139,412, **+17.2%**, and that number is
**not** caused by this change. The Barren corpus is `"qq wz vk xj "` repeated and
produces no candidates at all, so the candidate path never executes. Two controlled
probes confirm it: a build that keeps all of this change's plumbing but restores
`HEAD`'s exact per-candidate work measures 139,422, and a build with the `verify`
signature changed and **no SIMD change whatsoever** measures 143,523 — worse than
the real change. The scan loop does identical work in every one of these builds; the
number moves because the code around it moved. This is [B1](TODO.md) in the flesh, and
the reason the movement is recorded here instead of being read as a regression.

Moving the candidate handling behind `#[inline(never)]` to protect the scan loop was
tried and rejected: it left the miss case unchanged (139,414) and cost 1.2% on the
hit case (409,421).

## The two ci-substring probes must not be the same byte

`CiSubstring` picks two needle positions and scans for both, treating a position as
a candidate only when both probe bytes match. It chose them as the two positions
with the lowest `ci_freq`, an English-prose frequency table.

That table buckets every non-alphanumeric byte at 20 — rarer than `k` (77), `v` (98)
or `b` (150) — so on structured text it prefers punctuation for both probes. And
because it is a table over *byte values*, a repeated byte scores exactly as rare the
second time, so the two "rarest" positions are routinely the **same character**.

That is the real defect, and it is worse than a mis-scored table. Two probes of the
same byte are not independent; on structured text they are strongly correlated,
because structured text is exactly where a delimiter repeats at a fixed spacing. In
a UUID the four `-` sit at 8, 13, 18 and 23, so the needle `-e29b-41d4-` probed `-`
at 0 and `-` at 5 and fired at three of the four dashes, where at most one can ever
be a match. Two probes were bought and barely one probe's filtering was delivered.

Requiring the second probe to be a different byte value (case-folded, since the two
cases are one probe) costs one predicate and fixes it: **564,322 → 394,359
instructions on `prefilter/ci-substring-uuid`, −30.1%**. The rule is a property of
the needle rather than of any corpus, so it needs no frequency data and cannot be
wrong about the traffic. A needle of one repeated byte has no second value and falls
back to the old choice.

### Widening the frequency tables was measured, and does nothing

The obvious reading of this defect is that the tables are prose-fitted and should be
widened to score punctuation and digits honestly. That was tried — digits 100 → 700,
`/` 120, `-` 110, `"` 100, `.`/`,` 80, `:` 50, `_` 45, `=`/newline 30 — and measured:
`prefilter/ci-substring-uuid` 394,347 against 394,359 for the probe rule alone, with
`ci-substring-hit` and `ci-substring-logs` byte-for-byte identical. It buys nothing,
and the tables are therefore left alone.

It could not have worked. A single table can only hold one number per byte, and the
honest number is the frequency in the corpus where the byte is *most* common. For
`-` that is about 108 per thousand in UUID traffic, which is genuinely rarer than `b`
at 150 per thousand in prose. Any honest table still ranks `-` first, and still
picks it twice. Correlation between the probes is invisible to a per-byte table at
any bucket resolution.

`prefilter/ci-substring-logs` (`status=201` over log lines, no match) is the control
and did not move under either change: its needle has no byte that discriminates —
`status=2` is a true prefix of every request line — so the candidate rate is a
property of the needle, not of the probe choice. No static table and no probe rule
can help it. That is the honest limit of this class of fix.

The `ci-substring-uuid` case was first written as a *hit* and moved by 0.008%, because
1771 matches at roughly 389 instructions each swamped the prefilter entirely. Only the
miss variant measures what the prefilter actually costs.

## `#[inline]` on the runtime entry points: measured per site, not applied as a policy

Generated code lives in the user's crate and calls into `regexity` across a crate
boundary. A non-generic `pub fn` without `#[inline]` cannot be inlined there absent
LTO, so its compile-time-constant arguments cannot be constant-propagated into its
body. Every number this repository publishes is taken under `lto = "fat",
codegen-units = 1`, where that cost does not exist; a downstream default release
build is `lto = false, codegen-units = 16`, where it does.

The sweep found 26 non-generic `pub fn`s in `helpers/` without `#[inline]`. Ten are
`new`-style constructors invoked once per pattern behind a `OnceLock` and are out of
scope: inlining a call that happens once buys nothing. The rest were measured in
groups, under **both** profiles, with a scratch crate carrying the downstream profile
verbatim.

### The six `backref_*` helpers: landed

| | before | after | |
|---|---|---|---|
| `lto = false, codegen-units = 16` (wall) | 1,247,309 ns | 981,315 ns | **−21.3%** |
| `lto = "fat"` (`backtrack/backref`) | 3,571,216 | 3,106,542 | **−13.0%** |

The downstream figure is the minimum of five alternating runs of two prebuilt
binaries; the two distributions do not overlap. `backref-casei` and
`backref-casei-long` did not move — they are dominated by the folding comparator, not
by the call.

### The four `shift_and_*` entry points: rejected

These are the sites the item actually named, and they are the ones that do not pay.

| | before | after | |
|---|---|---|---|
| `lto = "fat"` (`set/literal-poor-miss`) | 1,945,052 | 2,223,364 | **+14.3%** |
| `lto = "fat"` (`set/literal-poor-hit`) | 73,921 | 78,252 | **+5.9%** |
| `lto = false` (wall, hit) | 611,582 ns | 630,776 ns | +3.1% |
| `lto = false` (wall, miss) | 626,490 ns | 626,462 ns | 0.0% |

It is not that the attribute fails to take effect: with it, `objdump` finds **zero**
`call` sites for `shift_and` downstream against one without, and the binary is
slightly *smaller*. It inlines, and inlining does not help. These are four-lane
interleaved loops whose cost is the loop, and duplicating them into each caller
perturbs layout and register allocation in the case they were tuned for. This is the
receipt in `backend.rs` repeating: forcing `load128` inline once cost ~20% on an
unrelated scan through layout pressure alone.

### `pattern_bits` and `set_prefilter::presence*`: rejected as inert

`set`, `word`, `words`, `presence` and `presence_word` moved
`set/literal-poor-miss` (1,945,052 → 1,945,038), `set/is-match` (256,911 →
256,883) and `set/literal-dense` (191,132 → 191,326) by nothing at all. An
attribute that buys nothing still carries layout risk, so it is not added.

### The finding worth keeping

The two profiles **disagreed in sign** on the `shift_and` group: neutral-to-slightly-
negative downstream, sharply negative under fat LTO. A blanket "add `#[inline]` to the
non-generic public surface" policy would have shipped a 14.3% regression on the
`RegexSet` fallback. `#[inline]` here is a per-site measured decision, and
`#[inline(always)]` is not used at all.

## The emitter's inlining policy

`push_fn` attaches `#[inline]` to every continuation it emits — a two-instruction
leaf class test, a twelve-copy unrolled repeat chain, a memo point, all alike.
That looked like an unexamined default worth replacing with a policy that
classified functions and attributed them accordingly, because generated-code
*layout* is a first-order cost in this repository, not a second-order one.

Four policies were run against the whole 104-case instruction-count suite. A
policy change is the one kind of change the suite attributes cleanly, because it
touches every case at once, so the suite-wide diff is itself the signal rather
than something layout noise can drown.

Dropping the attribute entirely regressed six cases — `backtrack/backref` +16.5%,
`loop/general` +11.9%, `backtrack/backref-casei-long` +7.9%,
`surface/captures-read` +6.3%, `surface/captures` +2.8%, `length/uuid-accept`
+1.4% — against a single 1.8% gain on `anchor/multiline`. So the attribute earns
its place.

The question then is which functions earn it. The suite emits 8199 continuations,
whose bodies run from 49 to 15,033 characters with a median of 221. Attributing
only bodies at or under 200 characters reproduced the no-attribute deltas
*exactly*, to the instruction: the entire benefit lives in the 200–400 band.
Attributing only bodies at or under 400 characters, which drops the attribute
from 966 functions, moved no case by more than 1%. Those 966 large bodies gain
nothing from being marked inlinable — but they cost nothing either. A clean build
of the bench binary took 43.7s under the size gate against 42.0s without it, and
the binary grew from 2,159,200 to 2,160,320 bytes. The gate buys no instructions,
no build time and no code size, while adding a token-stringification per emitted
function.

Pushing the other way is equally inert: `#[inline(always)]` on the 3600 bodies at
or under 200 characters moved no case either, so LLVM was already taking the small
leaves under the ordinary hint.

`#[cold]` was named as the third leg of a classification and has no site here. It
wants an arm reachable only after a failure, and the emitter has none — every one
of the ten `push_fn` call sites (`vloop`, `sloop`, `sloop_run`, `set`, `opt`,
`one`, `notone`, `multi`, `look`, `backref`) builds a success-path continuation.
Backtracking in this design is the `None` return of the CPS chain, not a separate
function that could be marked.

The unconditional `#[inline]` is kept, and the numbers above now sit on `push_fn`
so the default is a justified one rather than an unexamined one.

## What the auto-atomicity pass actually costs

The pass was suspected of being quadratic in the shape of the tree, recomputing
suffix first-sets per child, and the proposed fix was a memo keyed by
`(node, direction)`.

Reading it, the recomputation is not where the money is. `adjacent_required_set`
descends only the *edge* element of a subtree, not the subtree, so it is O(depth)
per call rather than O(size); and `content_disjoint_from_following` stops at the
first neighbour that must consume a character, which for a normal concatenation is
the very first one. There is little repeated work for a memo to catch.

What the arm did do per child was allocate. It built a fresh `Vec<&Node>` of every
following sibling — reversed, when the matcher runs backwards — and then handed it
to a consumer that usually read element zero and returned. It also deep-cloned each
child into the output vector even when the child was unchanged, which is most of
them.

Both are gone. `content_disjoint_from_following` and `try_make_atomic` now take the
caller's `&[Node]` as it stands and index it in execution order, so the forward case
is a subslice and the backward case is the same subslice read back to front, neither
allocating. `mla` decides first and rewrites second: it collects the atomicity
verdicts while holding `reduced` by reference, then consumes `reduced` by value and
moves every child the pass did not change. `av` lost the same per-child `Vec`.

Measured on the compile-time suite, every concatenation-heavy pattern improved and
nothing regressed: `ipv4` −0.32%, `nested-groups` −0.24% (4,008,519 → 3,998,859),
`rfc3339` −0.14% (9,804,814 → 9,791,469), `apache-log` −0.13%, `email` and `url`
−0.10% each. The runtime suite did not move at all, which is the expected result:
the emitted code is identical, only the work to reach it changed.

The memo is closed, with the ceiling that closes it. Running `make_loops_atomic`
ten times per invocation and dividing the difference by nine prices the *entire*
pass — every first-set computation, every tree clone, all of it — at 0.35% of
compile time on `email`, 0.29% on `nested-groups` and 0.13% on `rfc3339`. A cache
over one part of that cannot repay a `(node, direction)` key, the hashing, and the
standing risk that the direction-sensitivity this file has produced defects over
before gets one entry wrong. The allocation and clone removal already took roughly
two thirds of it.

Removing the neighbour list's pre-reversal moved the direction handling into
`content_disjoint_from_following`, so it is now pinned by a test: reading a
two-element neighbour list front-to-back in both directions passes every other test
in the workspace and fails
`the_neighbour_list_is_walked_in_execution_order`. Nothing covered that before —
the existing direction tests all pass a single-element list, for which reversal is
the identity.

## What the CI gate's two builds actually cost

The gate was thought to compile the workspace twice under two feature resolutions,
so that aligning the feature sets or reordering the steps would halve its compile
work. Measured cold on a developer machine, with a fresh target directory per
variant, that is not what is happening.

The Clippy step and the test step were the suspected pair. Aligning them is worth
almost nothing: Clippy at `--all-features` followed by tests at default features is
294s, and the same pair with both at `--all-features` is 289s. Clippy is a
check-only build, so the test step has to generate code for every workspace crate
regardless; only the dependency rlibs can be shared, and those are a small part of
the total.

The real second build is the fuzz step, and it is not avoidable. `cargo test
--workspace --exclude regexity_fuzz_tests` followed by `cargo test -p regexity_fuzz_tests`
costs 139s + 151s, and the second step recompiles 63 crates including `syn`,
`serde`, `regex`, `regex-syntax` and `proc-macro2` that the first had already
built. `regexity_fuzz_tests` pulls in `bolero`, `fancy-regex`, `prettyplease`, `syn` with
`full`, and a *build*-dependency on `regexity` with `codegen`, so removing it from
the package selection changes the feature union for the shared crates and their
units cannot be reused. Giving both steps `--all-features` does not fix it — the
pair becomes 149s + 141s, the same total — because the divergence is the *selection*,
not the feature flags.

Cargo offers no way out. It cannot narrow what runs without also narrowing what is
resolved: `cargo test --workspace --all-features -p regexity_fuzz_tests` ignores the `-p`
and runs the whole workspace, and `--exclude` is only meaningful as part of the
selection. Building everything once with `cargo test --workspace --all-features`
costs 173s against the split's 290s, and it is a genuine 40% saving, but the two
narrowed invocations that would follow it rebuild anyway — 103s and 163s — so the
saving only exists if the fuzz suite runs inside the unified invocation, contending
for CPU with the rest of the workspace. Its watchdog is a wall-clock backstop, and
avoiding exactly that contention is why the step was split off. The trade is not
worth taking.

What did change is the resolution the tests run under. The test step now passes
`--all-features`, matching Clippy. The build cost is the same to within noise, and
it closes a real hole: `--all-features` is the only resolution that compiles
`tests/codegen_size.rs`, which is a gate pinning the emitted source bytes, so the
step went from 45 test binaries to 46. The gate had been silently not running.

## Keeping the benchmark profile off the generated pool crates

`[profile.release]` is a benchmarking profile — `lto = "fat"`, `codegen-units = 1`
— chosen so the optimizer can specialize across the whole dependency graph
including the `regex` crate being compared against. `regexity_tests` and
`regexity_fuzz_tests` inherited it, and each of them compiles a machine-generated pool of
matchers, one per tested pattern, whose runtime nobody measures.

Cold, with a fresh target directory per variant and `--all-features`, a released
build of `regexity_tests` took 447s and of `regexity_fuzz_tests` 613s. With the override
they take 191s and 260s, both about 57% less.

`lto` is not available here: cargo rejects it in a package profile outright
("`lto` may not be specified in a `package` profile"), so `codegen-units` and
`opt-level` are the only levers. Attributing between them, `codegen-units = 256`
alone takes `regexity_tests` from 447s to 193s, and `opt-level` accounts for the
rest.

`opt-level` stops at 1. Dropping to 0 is worth a great deal more — 191s to 85s —
but it is the wrong trade. The only reason to build these crates released at all is
to run their suites faster than the dev profile manages, and `opt-level = 0` is
precisely the dev profile's code quality, so the released build would have no
remaining purpose.

One caveat is worth recording, because it bounds how much this is worth: the
release-profile invocations build bench targets in `crates/regexity`, not either
generated test-pool crate. This override is therefore
insurance for a developer running `cargo build --release --workspace` or `cargo test
--release`, not a saving the automated gates were paying. The instruction-count
baselines confirm it: neither the runtime nor the compile-time suite moved by a
single instruction, since both are built from `crates/regexity` and are untouched by
a package override on the two test crates.

## Memoization on the prefilter-candidate path

Matcher chains reached from a prefilter get `Memo::disabled()`, rebuilt per
candidate position inside the candidate loop. The concern was that a pattern whose
worst case needs the memo table does not get it exactly where candidates are
retried, and that the fix — one table shared across candidates — would restore the
guarantee without paying an allocation per candidate.

Two things came out of measuring it, and both say no.

There is no per-candidate allocation to remove. `Memo::disabled()` builds a
five-field struct with an empty `Vec`; it never touches the allocator. Even
`Memo::new` does not, since the bitmap is allocated lazily behind a fuse. The cost
the item wanted to avoid is not being paid.

And the guarantee is worth nothing measurable. Replacing `Memo::disabled()` with a
real per-candidate `Memo::new` — the *upper bound* on what sharing could achieve,
since a shared table can only ever memoize more than a per-candidate one — moved
zero of the 104 runtime cases by more than 1%. One of the 107 bench patterns
compiles a matcher that is both memoized and prefiltered (89 of roughly 950 in the
test pool do), so the combination is exercised; it simply does not redo enough work
across candidates for a table to repay reading it.

Three attempts to construct a pathological case failed, and the reason is
structural rather than accidental. `z(?:a|ab)+X`, `z(?:ab|a)+X` and `z(?:a|aa)+X`
over ambiguous haystacks all run in flat time as the haystack grows, because the
backward prefix walk's loop is made atomic by the auto-atomicity pass: the
character before the loop is disjoint from the loop's own edge class, which is the
common shape here. The ambiguity memoization exists to survive is largely removed
before the prefilter path ever sees it.

Landing it would not have been free either. `next_start` is a free function that
takes only `(bytes, start)`, so a shared table means threading `&mut Memo` through
it — and the caller already hands `&mut memo` to the entry closure it passes to
`run_forward`, so the two borrows alias and the entry point would have to be
restructured. That is a real change to the generated matcher's shape in exchange
for an effect the suite cannot detect.

Worth recording for anyone who revisits this: the memo *point* numbering is already
shared. The prefix matcher is emitted from the same `Emitter` with `em.memo` set,
so its continuations are already wrapped in memo points drawn from the same
`memo_points` counter as the forward entry's. A single table would not collide.
The plumbing is the obstacle, and the payoff is what is missing.

## Case-insensitive substring search folds one side instead of comparing two

`CiSubstring` picks two probe positions in the needle and, for each haystack lane,
asks whether that lane could be either case of the probe. The original formulation
stored both cases (`p1_lo`/`p1_hi`) and issued two `cmpeq` plus an `or` per probe per
vector -- six SIMD ops for the pair.

It now stores a single folded probe (`byte | 0x20`) and folds the *lane* instead:
`cmpeq(or(lane, 0x20), probe)`. That is one `or` plus one `cmpeq`, and the `0x20`
broadcast is loop-invariant. Four ops become two, in all three arms (SSE2, AVX2, NEON).

Measured on the Gungraun feature suite, no other case moved by more than 1%:

| case                        | before  | after   | delta   |
| --------------------------- | ------- | ------- | ------- |
| `prefilter/ci-substring-miss`  |  68,283 |  60,059 | -12.0%  |
| `prefilter/ci-substring-hit`   |  87,980 |  79,471 |  -9.7%  |
| `prefilter/ci-substring-uuid`  | 394,365 | 386,141 |  -2.1%  |
| `prefilter/ci-substring-logs`  |  38,855 |  38,855 |   0.0%  |

The `miss` case was the one at risk and it gained the most. Folding is not
case-folding: it maps some non-letters onto each other (`@` and `` ` `` both reach
0x60), so it can propose candidates that two-case comparison would have rejected.
Since `ci_freq` scores every non-alphanumeric at 20, punctuation is *preferentially*
chosen as a probe, making this the common case rather than an exotic one. The
measurement says the extra candidates cost less than the two ops saved: the pure-miss
scan, where every false candidate is paid for in full and no true match amortises it,
is the biggest winner. `ci_freq` is therefore left unchanged.

The soundness rule is that **both sides must fold with `| 0x20` and nothing else**.
Folding the stored probe with `to_ascii_lowercase` while folding the lane with `| 0x20`
is the CiTeddy fold defect: `@` (0x40) becomes 0x60 in the lane but stays 0x40 as a
probe, so a needle containing `@` never matches. Over-folding in the safe direction
only proposes candidates, which `matches_at` rejects with a real
`eq_ignore_ascii_case` comparison. Two tests pin both halves of this --
`a_punctuation_probe_still_matches_its_folded_lane` fails if the probe is folded with
`to_ascii_lowercase`, and `a_folded_collision_is_a_candidate_and_not_a_match` fails if
the candidate is ever returned without confirmation.

## A capture name resolves through generated dispatch, and `Captures` got smaller doing it

`Captures::name` used to walk a `&'static [(&'static str, usize)]` table comparing
strings until one matched, and `Index<&str>` routed through it. Being a compile-time
engine, the matcher can instead generate

```rust
pub fn name_index(name: &str) -> Option<usize> {
    match name { "id" => Some(1), /* ... */ _ => None }
}
```

which rustc lowers to a switch on length plus a `memcmp` per surviving candidate.

There was no case measuring named access at all -- `surface/captures` uses `iter()` --
so `surface/captures-by-name` was added first: four named groups over the log corpus,
reading the first and the last name per match.

**The first attempt made things worse.** Adding a `lookup: fn(&str) -> Option<usize>`
field *beside* the name table bought 0.3% on the new case (noise) and regressed six
others: `io/push-replace-*` +2.1%, `surface/replace-all` +1.8%, `io/replace-all` +1.4%.
Attribution, by keeping the field but restoring the linear scan: the field alone
accounted for +1.6%, the indirect call for the remaining ~0.5%. Every match builds a
`Captures`, so eight bytes of struct is worth more than the lookup is.

**The fix was to remove the table rather than add to it.** With `name` no longer
reading it, the slice was live only for `Debug`, so the 16-byte slice was replaced by
the 8-byte function pointer and `Captures` came out *smaller* than it started. The
generated `NAMES` static then had no consumer at all and is no longer emitted; the
names still reach the surface through `CAPTURE_NAMES` and `Regex::capture_names`.

Result, with nothing regressed anywhere in the 105-case runtime suite:

| measurement                    | before  | after   | delta  |
| ------------------------------ | ------- | ------- | ------ |
| `surface/captures-by-name`     | 2,614,166 | 2,594,646 | -0.7% |
| generated source, `alt-16`     | 1,402 B | 1,354 B | -3.4%  |
| generated source, `literal`    | 1,964 B | 1,908 B | -2.9%  |
| compile instructions, `alt-16` | 706,525 | 691,171 | -2.2%  |
| compile instructions, `unroll-64` | 976,483 | 960,883 | -1.6%  |

A matcher with no named groups emits no resolver: it omits the trailing argument to
`impl_regex!` and inherits `no_named_groups`. That is not tidiness -- most patterns
have no names, and an earlier revision that gave each one an always-missing stub added
180 bytes of generated source apiece and tripped the size gate on ten patterns.

`Captures`'s `Debug` no longer lists the name table, which it can no longer see.

## The set-valued line-terminator anchors answer ASCII without decoding

JavaScript and Java end a line at `\u{2028}` and `\u{2029}` as well as at `\n` and
`\r`, so `^` and `$` in those dialects route through `is_bol_any`/`is_eol_any`, which
decoded a whole character per candidate position and then scanned the terminator set.
For an unanchored multiline scan that is once per byte.

The `*_any` helpers had no instruction-count case, so `anchor/multiline-js` was added
first -- the same `^[A-Z]` over the same prose as `anchor/multiline`, differing only in
dialect. It cost **327,239** against the single-byte form's **209,564**: 56% more for
the same anchor.

Every terminator in every dialect is either ASCII or one of two characters that encode
as `E2 80 A8`/`E2 80 A9`. So an ASCII byte *is* the whole character and needs no
decoding, which is the case at essentially every position in a text scan. `prev_char`
and `next_char` now return immediately on a byte below `0x80`.

| case                  | before  | after   | delta   |
| --------------------- | ------- | ------- | ------- |
| `anchor/multiline-js` | 327,239 | 217,868 | -33.4%  |

Nothing else in the 106-case suite moved. That is within 4% of the single-byte
`is_bol`, so the remaining gap is the terminator scan itself -- at most four compares,
unrolled at the call site because the set is a `&'static` slice literal and the helpers
are `#[inline]`.

The non-ASCII tail was **not** consolidated onto the crate's shared `decode_char`, as
was originally proposed. That decoder is total: it never fails, so it decodes the
overlong `F0 82 80 A8` to U+2028 and would report a line terminator inside invalid
input, which a byte-mode haystack can contain. `from_utf8` stays on a path the ASCII
check means is now rarely taken.

## `Node` carries its class payload unboxed, and that was measured to be free

`Node` is an enum, so every element of every `Vec<Node>` is sized to its largest
variant. `-Zprint-type-sizes` puts that at **72 bytes**, set by `SingleLoop` (65) and
`Set` (64), both of which embed a `CharClass` of 56 bytes -- two `Vec` headers and a
`bool`. The runner-up is `Capture` at 44, so boxing the class payload would take `Node`
to roughly **48 bytes**, a 33% shrink.

It was not done, because the size does not cost anything worth recovering.

The experiment was to move in the opposite, cheaper direction: a 32-byte padding field
was added to `CharClass`, taking `Node` from 72 to **104 bytes**. That is a 44% growth
against the 33% shrink on offer, and it makes every clone and every `PartialEq` on the
type more expensive too -- so it over-states the effect by a comfortable margin. Across
all seventeen `codegen` Gungraun cases the largest move was `alt-16` at **+0.6%**;
`rfc3339`, `apache-log`, `email`, `url` and `unicode-class` all moved by 0.0%.

If making `Node` 44% bigger is free, making it 33% smaller cannot pay, and the boxing
would have added an indirection to the hottest read in `reduce` and `emit`.

This is a deliberate, measured deviation from **M-BOX-DST** and a deliberate application
of **M-AVOID-INDIRECTION**: the immutable owned sequence stays inline because the
indirection has a cost and the size does not.

The same measurement says something useful about the other direction: adding a field to
`Node` -- a cached width, say -- is free on the size axis.

## `Node::width` is recomputed per loop node, and that is priced at 0.29%

`Node::width()` recurses a whole subtree and caches nothing, and it is called from
inside two full-tree recursions -- `has_ambiguous_general_loop` and
`collect_memo_points`. Each is therefore O(nodes x depth), degenerating toward O(n²)
on a deeply nested pattern.

The quadratic is real. Nothing in the codegen suite nested more than three deep, so
`deep-nest` was added first: twelve levels of nested general loops, at 4,650,975
instructions. Without it the superlinear term is unmeasurable rather than absent, and
it stays in the suite as the case that would expose any future regression of the same
shape.

Then the pass was priced the usual way -- run the call ten extra times behind
`black_box` and divide the delta by ten:

| case            | cost of one full `width()` walk |
| --------------- | ------------------------------- |
| `deep-nest`     | 0.29%                           |
| `nested-groups` | 0.02%                           |
| `rfc3339`       | ~0.00%                          |
| `url`           | 0.01%                           |

So a perfect cache -- one that eliminated every walk but the first -- would save at
most 0.29% on a pattern written to be pathological, and 0.02% on the most nested
realistic one. Against that, a cached width has to be invalidated by every pass that
rewrites the tree, and `reduce` rewrites extensively: a width cached before reduction
and read after it is precisely the stale-fact defect this codebase keeps having to fix.

Recomputing is kept.

## `\p{…}` boolean properties lower to a direct `char` predicate, which bought nothing

`in_category_mask` exists to stop a general category's name reaching the runtime as a
`&str` and being re-matched against a table per character. The boolean properties --
`Alphabetic`, `White_Space`, `Uppercase`, `Lowercase`, `ASCII_Hex_Digit`,
`Alphanumeric` -- kept the string form, because they are only reached when the
`unicode-bool` feature is off and nothing measured that configuration. It is the
*default* configuration.

There was no case for it either: every `unicode/*` case used a general category, a
script or a block. `unicode/bool-property` (`\p{Alphabetic}+` over the Unicode corpus)
was added first, and at **27,212,547** instructions it is by a wide margin the most
expensive case in the family -- eleven times `\p{Lu}+`.

The emitter now resolves the name at build time and emits `(c).is_alphabetic()`
directly, so no `\p{…}` lowering passes a property name to the runtime in any feature
configuration.

**It made no difference whatsoever: 27,212,547 before and after, identical to the
instruction.** `in_unicode_category` is `#[inline]` and the name is a literal, so LLVM
was already constant-folding the entire string match down to the same predicate call.
The premise -- "re-parsing it per character" -- was false.

The change is kept regardless, for a reason the inlining work in this same backlog
established: LLVM's decision to inline a small leaf is *not stable*, and a
two-instruction change elsewhere in a generated matcher has been observed to flip it,
costing 66% on `prefilter/none-hit`. Depending on constant folding for correctness of
cost is exactly that cliff. Resolving at build time is free, and it removes the cliff.

The two `boolean_property` tables on the compile-time side were also collapsed into
one: `boolean_property` now evaluates whatever method `boolean_property_method` names,
so the compile-time answer and the emitted answer cannot drift.

Naming the wrong `char` method fails two tests under default features -- but zero under
`--features codegen` without `macros`, which is worth knowing about that configuration.

## The `no_std` `OnceLock` boxes its value, and the price of that is 15.9%

Under `no_std` the cell backing every generated prefilter, literal set and range
scanner is `once_cell::race::OnceBox`, which holds a pointer to `T` where
`std::sync::OnceLock` holds `T` inline. Every access therefore pays a second
dereference on the `no_std` path only.

That configuration is not in the icount matrix, so the cost was unknown. It can be
measured without one: select the shim under `std`, so the *only* difference between
the two runs is the indirection. **34 of 106 cases regress by more than 1%.**

| case                          | delta  |
| ----------------------------- | ------ |
| `run/min-4`                   | +15.9% |
| `prefilter/none-hit`          | +14.2% |
| `loop/bounded-small`          | +14.2% |
| `bytes/non-ascii-literal-hit` | +7.9%  |
| `loop/bounded-large`          | +7.3%  |
| `class/scattered-32`          | +5.5%  |
| `io/*`                        | ~+1.8% |

Adding `#[inline]` to `get_or_init` moved none of them, so this is the pointer chase
and not a missed inlining decision.

The indirection is accepted. Inline storage for a lock-free cell requires an
`UnsafeCell<MaybeUninit<T>>` behind an atomic state word, and the crate is
`#![deny(unsafe_code)]` everywhere outside one isolated SIMD module -- a property it
advertises in its own documentation. `once_cell`'s inline `sync::OnceCell` avoids
writing the unsafe here but requires the downstream binary to supply a
`critical-section` implementation, which can deadlock in an interrupt handler.

The route to recovering it, if a `no_std` user ever asks, is hoisting rather than
unsafe: `next_start` already lifts its `OnceLock` probe out of the candidate loop into
a once-per-search `prep` block, and the worst-regressing cases above are precisely the
ones whose scanner accessor is still called per iteration.

## The fuzz pattern pools are compiled in parallel

`crates/regexity_fuzz_tests/build.rs` compiles seven pools of generated patterns — five
dialect pools plus a byte-mode and a right-to-left pool — and each pattern is compiled
twice, reduced and unreduced. That is the whole of the build script's work, and on a
cold `cargo build -p regexity_fuzz_tests --tests` it was measured at **15.04 s** out of a
125.1 s build.

The pools share nothing that matters. Each draws from its own RNG stream, keeps its own
de-duplication set, and produces its own `..._CASES` table. The single thing that forced
them to run in sequence was a running `emitted` counter used to name the generated types
and evaluators. Giving each pool its own identifier tag removed that, and the pools now
run under `std::thread::scope`.

`proc_macro2::TokenStream` is not `Send`, so a pool cannot hand tokens back to the
driver. Each pool instead formats its own contribution — `syn::parse2` plus
`prettyplease::unparse` — and returns a `String`, which also moves the formatting off
the critical path and into the workers. The driver concatenates the seven strings and
appends the two constants (`POOL_SEED`, `POOL_PATTERNS`) that describe the run as a
whole, which no single pool knows.

Measured, on the same machine:

| | before | after |
| --- | --- | --- |
| build script, cold build | 15.04 s | 4.80 s |
| build script, incremental rebuild | 15.23 s / 23.19 s | 4.84 s / 5.03 s |
| crate rebuild after touching `regexity/src` | 73.5 s | 57.4 s |

The build script is **3.1× faster** (−68%). The *cold* wall clock is unchanged at
~125 s, because on a cold build the script overlaps with dependency compilation and is
not on the critical path; the win is the developer loop, where touching `regexity/src`
reruns the script with nothing else to overlap it, and the crate's rebuild drops by 22%.

The pools are pattern-identical to what they generated before: all 439 `pattern:`
literals in the generated file are unchanged, which is the invariant a seeded pool
exists to keep. Only the generated identifiers moved (`R0`/`U0` became `R0`/`UR0`,
`eval_0` became `eval_r0`, and so on).

A pool that fails its own acceptance assert must still fail the build, so the driver
re-raises a worker panic with `panic::resume_unwind` rather than swallowing the join
error — otherwise a drifted generator would produce a *successful* build that had
quietly dropped a pool.

`crates/regexity_tests/build.rs` was measured and deliberately left serial. Its build
script is **5.92 s of a 107 s** build, and unlike the fuzz pools its pools do share
state: one `Emit` de-duplicates `(pattern, opts)` pairs across the parity corpus, its
byte twin, the AT&T cases, the specs and the mutation core, and the AT&T and spec pools
reuse parity matchers heavily. Splitting them across threads would duplicate matchers
into the 85.5 s rustc compile of the generated crate, which is 14× the cost of the
script being parallelised. The trade is the wrong way round.

## The .NET oracle is built once, not on every invocation

Node and Python take their oracle driver as a string of source on the command line, so
running them costs process startup and nothing else. .NET cannot: `dotnet` has no `-e`
or `-c`, so the driver is a checked-in project under `crates/regexity_fuzz_tests/dotnet_oracle`,
and it used to be run with `dotnet run --project`.

`dotnet run` builds before it runs. On a tree where nothing had changed, that cost was
measured at **1.95 s** per invocation against **0.38 s** for `dotnet <assembly>`: five
sixths of the oracle's cost was `MSBuild` re-deciding, inside the timed and gated test
run, that there was nothing to do.

`external::dotnet_assembly` now resolves the oracle to a built assembly once per process,
in three steps, cheapest first:

1. `REGEXITY_DOTNET_ORACLE`, if set. CI builds the project in its own step and points
   this at the result, so the test run consumes an artefact and is charged nothing.
2. A cached path in `dotnet_oracle/bin/.oracle-target-path`, used only when the assembly
   it names is newer than both `Program.cs` and `Oracle.csproj`. A stale artefact is
   worse than a slow build — it would oracle the suite against a driver nobody has any
   more — so the modification times are checked rather than assumed.
3. Otherwise `dotnet build --getProperty:TargetPath`, which builds and then prints where
   the build put the assembly. Reading the answer off `MSBuild` keeps the target
   framework and the assembly name in the project file, where they belong, instead of
   duplicating them in Rust.

Measured on `cargo test -p regexity_fuzz_tests --test fuzz corpus_sweep_dotnet`, warm:

| | before | after |
| --- | --- | --- |
| test wall clock | 2.25 / 2.38 / 2.55 s | 0.45 / 0.50 / 0.65 s |

**4.5× faster, −79%.** The sweep compares exactly what it did before — 2025 case/haystack
combinations, 81 declined — so the time came out of `MSBuild` and not out of coverage.

Removing `dotnet run` also removed the reason the response parser takes the *last*
non-empty line of stdout: `MSBuild` diagnostics used to land there ahead of the program's
own output, so one new compiler warning in the driver turned a passing sweep into an
unparseable one. The rule is kept anyway — it costs nothing and it is now the same rule
for all three engines.

The override is load-bearing rather than decorative: pointing `REGEXITY_DOTNET_ORACLE`
at a path with no assembly fails the sweep loudly instead of skipping it, which is the
same contract the rest of this bridge keeps.

## The oracle request is materialised before it is written, on purpose

`external::evaluate` builds the whole JSON request as a `String` and hands it to a single
`write_all` on the child's stdin. Serializing straight into the pipe instead — one fewer
buffer, one fewer copy — looks like the obvious improvement. It is 62× worse.

`ChildStdin` is unbuffered, so `serde_json::to_writer` turns every brace, key and comma
into its own `write` syscall. Measured over 20,000 iterations on a request the shape of
the .NET pool's (81 cases × 26 haystacks, 7,496 bytes):

| write strategy | per request |
| --- | --- |
| `to_string` then one `write_all` (current) | 42 µs |
| `to_writer` straight into the child's stdin | 2,500 µs |
| `to_writer` through a `BufWriter` | 19 µs |

Only the buffered form is faster, and it is faster by 23 µs on a test whose subprocess
costs 380 ms — **0.005%**. The allocation is not worth removing, and removing it the way
the idea was originally phrased would have been a 62× regression on the write path.

This also dissolves an ordering constraint: the change was sequenced behind bounding and
de-deadlocking the subprocess bridge, on the grounds that altering the write path under a
bridge that can still deadlock makes the deadlock harder to reason about. Since the write
path is not changing, there is nothing left to sequence.

## Generated matcher types derive `Debug`, and only `Debug`

Every public type should implement `Debug` (C-DEBUG), and the generated matcher
is public whenever the caller says so — `regex!(pub Email, …)`, and
`RegexBuilder::new` defaults to `pub`. The emitted unit struct was preceded only
by the caller's forwarded attributes, so it derived nothing.

That is not merely a guideline violation. The `#[allow(warnings, clippy::all,
…)]` the emitter attaches goes on the sibling `__regexity_*` module, not on the
type, so a downstream crate that denies `missing_debug_implementations` sees a
`pub struct` it did not write trip the lint. `Window` also hand-wrote a `Debug`
impl partly because the matcher it holds had none.

So the three emission sites — the two matcher shapes in `emit/regex.rs` and the
set in `emit/set.rs` — now emit `#[derive(Debug)]`.

**Only `Debug`.** `Clone` and `Copy` on a zero-sized type are free to derive and
were considered as part of C-COMMON-TRAITS, but nothing in the crate needs them,
and the documented forwarding example is *literally* `regex!(#[derive(Clone,
Copy)] pub(crate) Digits, r"\d+")` — the mechanism for getting them is already
demonstrated in the macro's own doctest. Adding derives nobody asked for costs
emitted bytes once per matcher in pools that hold thousands.

**Suppressed when the caller already derives it.** Attribute forwarding is the
crate's documented way to put derives on the generated type, so unconditionally
emitting `Debug` would be `E0119` for anyone writing `#[derive(Debug)]` today.
`default_derives` scans the forwarded token stream for `# [ derive ( … Debug …
) ]` and emits nothing when it finds one. The scan is deliberately literal: a
`derive` reached through an alias is not recognised, which fails towards a
duplicate derive and a compile error rather than towards silently dropping the
`Debug` the guideline is about. Both directions are load-bearing and were proved
so — removing the derive fails `tests/generated_derives.rs` with three `E0277`s,
and removing the detection fails it with two `E0119`s.

**Cost:** 19 bytes of emitted source per matcher (`\d+` grew 2445 → 2464, 0.78%),
against a 2% size gate that still passes on all 106 codegen cases. Nothing calls
the generated `fmt`, so runtime is untouched.

## The sibling `__regexity_<name>` module stays a module

M-PROC-IMPLIED-ITEMS says a proc macro should not introduce items the user did
not ask for, and blesses one exception: an item sharing the requested name in a
different namespace. `regex!(Email, …)` introduces two items beyond the
requested struct — a private `mod __regexity_email` holding the per-pattern data
and generated state machine, and, on the `push` path, a `#[doc(hidden)]`
`__RegexityPusherEmail` struct.

The accepted alternative is to move the module's contents onto the struct as
associated items, which is exactly the namespace exception the guideline
blesses. **That does not compile on any Rust, stable or nightly.** Three of the
four item kinds the module holds cannot be associated items:

```
error: associated `static` items are not allowed
error: struct is not supported in `trait`s or `impl`s
error[E0658]: inherent associated types are unstable
```

Every matcher hits at least two of the three, and the first two are not merely
unstable — there is no feature gate that turns them on:

- `pub type Caps = [Option<(usize, usize)>; NCAPS]` — in *every* matcher, both
  emission shapes. Inherent associated types are `#![feature(…)]`-only.
- `pub static CAPTURE_NAMES` — in every matcher, and read from outside the
  module by `impl_regex!`. Module-level `static SET` / `static PREFILTER` /
  `static SUBSTR` join it in most: a census of six representative patterns found
  1 to 8 module-level statics each.
- `pub struct Ctx<'a>`, emitted whenever a pattern needs memoization.

The pusher is the same story: `Regex::push` returns it, so it has to be a
nameable type, and a struct cannot live in an `impl`.

So the sibling module is recorded here as a deliberate, accepted departure. The
blast radius is the small one the guideline is guarding against: both items are
prefix-namespaced, the module is private, the pusher is `#[doc(hidden)]`, and a
genuine collision fails on the user's own struct name first. Nothing is
outstanding — this is not a defect awaiting a fix, and revisiting it means
waiting on `inherent_associated_types`, associated statics, and types-in-impls
all three.

## `\Q…\E` literal quoting

`\Q…\E` makes every character in a span literal. PCRE and Java have it; .NET,
Python, JavaScript and the `regex` crate do not, so it sits behind
`DialectProfile::literal_quoting` and the other five keep rejecting it by name.

**It is spliced into the concatenation, not parsed as an atom.** A span yields a
*run* of literals, and that is also what makes a following quantifier bind to
the last character alone: `\Qab\E+` is `a` then `b+`, not `(?:ab)+`. So
`parse_concatenation` scans for `\Q` before dispatching to `parse_atom`, pushes
one literal node per quoted character, and hands only the last one to
`apply_quantifier` — which is `parse_quantified`'s suffix half, factored out for
exactly this.

**Nothing inside the span consults anything.** `take_quoted_span` reads raw
characters: it never calls `skip_ws`, so `x`-mode whitespace and `#` stay
literal, and it never calls the escape table, so `\Qa\.b\E` is the five
characters `a`, `\`, `.`, `b` rather than an escaped dot.

**The pre-scan had to learn the same skip.** `prescan.rs` counts capturing
groups and `parse_with` asserts its count against the parser's on every parse. A
`(` inside a span is a literal, and without `skip_quoted_span` the two disagree:
`\Q(x)\E` aborts macro expansion with "the capture pre-scan and the parser
disagree on how many capturing groups … has".

**PCRE2 is the reference, not Perl.** Perl's `\Q` is `quotemeta` applied while
the pattern *string* is interpolated, not a regex construct, and it gets this
wrong: `qr/\Qa b # c\E/x` compiles to `a\ b\ \#\ c\\E`, quoting its own
terminator away. Every case in `tests/feature_literal_quoting.rs` was checked
against real PCRE2 through `grep -P` instead. That is where the three edge
decisions come from: a quantifier after `\E` binds to the last quoted character,
an unterminated `\Q` runs to the end of the pattern, and a stray `\E` is
ignored. The last one is a deliberate loosening of what was there before — a
pattern ported from PCRE or Java should not fail to build over a construct that
means nothing in either.

**Not inside a character class.** PCRE and Java allow `[\Qa.b\E]`; `regexity`
rejects it with a message that says so rather than blaming the dialect.
`parse_class_atom` returns exactly one `ClassAtom`, so a run would mean
reshaping the class member loop, and the interaction with ranges
(`[\Qa\E-\Qz\E]`) is a second design question. The construct is fully available
one bracket away, and the refusal is a build error rather than a silent
misreading.

## .NET's shared numbering for duplicate capture names

`(?<a>x)(?<a>y)` is one capturing group in .NET, not two: both declarations take
the same number, and the group reports whichever participated *last*. Six of the
seven dialects reject the pattern instead — PCRE without `(?J)`, Python and
JavaScript all do, and the linear-time dialects follow the majority rather than
invent a fourth behaviour — so this sits behind
`DialectProfile::shared_duplicate_names`, which only `DotNet` sets.

The ground truth was read off `System.Text.RegularExpressions` on .NET 8, not
from documentation, `Regex.GetGroupNumbers()` included:

| pattern | .NET group numbers | `Groups["a"]` |
|---|---|---|
| `(?<a>x)(?<a>y)` on `xy` | `{0, 1}` | `y` |
| `(?<a>x)\|(?<a>y)` on `x` | `{0, 1}` | `x` |
| `(?<a>x)(?<b>y)(?<a>z)` on `xyz` | `{0, 1, 2}` | `z` |
| `(w)(?<a>x)(?<a>y)` on `wxy` | `{0, 1, 2}` | `y` |
| `(?<a>ab)?(?<a>c)` on `c` | `{0, 1}` | `c` |
| `(?<a>x)(?<a>y)\k<a>` | — | matches `xyy`, **not** `xyx` |

That last row is the one worth stating: a backreference to a shared group reads
its latest value, not the first declaration's.

**This is the one place capture numbering stops being one-per-opening-paren**,
and both walkers had to learn it independently. `prescan.rs` reuses the recorded
number and consumes none; `groups.rs` does the same against `declared_names`, a
parser-local map of what has been declared *so far* — `capture_names` is filled
by the pre-scan before parsing starts, so consulting it would make a *first*
declaration reuse a number it has not taken yet.

The reconciliation in `parse_with` is what makes that safe rather than merely
careful, and both directions were proved: teaching only the parser fails every
pattern with "the capture pre-scan and the parser disagree on how many capturing
groups … has", and teaching only the pre-scan resurrects the duplicate-name
rejection. Nothing downstream needed changing — two `Node::Capture` nodes with
the same number write the same slot, so "last writer wins" falls out of the
engine rather than being implemented.

**Not implemented: PCRE's `(?J)`.** It is the same semantics behind a flag, and
it stays rejected; the item that raised this expected the two to land together,
but `(?J)` is a flag-parsing question with its own scoping rules, and nothing
about it is needed to make the `DotNet` dialect faithful.

**Also not implemented: .NET's named-group renumbering.** Real .NET numbers
unnamed groups first and named groups afterwards, so `(?<a>x)(z)` is `z = 1, a =
2` there and `a = 1, z = 2` here. That is a separate, pre-existing divergence —
every case in the table above is one where the two orders coincide — and it is
not what shared numbering is about.

## Timing assertions are ratios, never durations

Two places in the test suite ask a timing question: `regexity_fuzz_tests::growth`, which fits an
exponent to a doubling schedule and reports super-polynomial cases, and
`regress_exponential_backtracking.rs`, which pins the memoization fix for the polynomial
chain from COR1. Both originally backed their result with an absolute wall-clock ceiling —
250 ms and 750 ms in the first, 200 ms in the second — and both ceilings had been sized
against a *release* build while `cargo test` builds in debug.

The consequences were the two the growth module's own doc predicts. `cargo test -p
regexity_fuzz_tests --test growth` passed in release and failed two of its three tests in debug, on
a clean checkout, with `ci.yml` running it in debug on the merge gate; and the 200 ms pin
failed six of eleven debug runs at 180–260 ms — a coin toss guarding a real regression.

The rule adopted is that **a timing assertion compares two measurements of the same work at
different sizes, never a measurement against a constant**, because the constant factor —
build profile, machine, contention — cancels out of a ratio exactly as it cancels out of the
slope the instrument already fits.

### Why not calibrate against a reference matcher

Tried first and rejected with numbers: the debug penalty is not one number. A class loop
(`[abc]+x[abc]+`) is 8× slower in debug here, while the backtracker the growth sweep exists
for is 16–20× slower, so a unit taken from the first misjudges the second by a factor of two.
The case's own base measurement has no such problem. On `([ab]+)([ab]+)([ab]+)\1\2\3c`,
sample over base(32 bytes):

| length | release | debug |
| ------ | ------- | ----- |
| 64     | 16.4×   | 12.9× |
| 128    | 184×    | 171×  |

The absolute times differ by 16×; the ratios agree to within a quarter.

### Why the allowance grows with the haystack

A flat ratio cannot work. It would have to sit above the *total* growth an acceptable case
shows across the whole schedule (a linear matcher spends 16× more at the top than at the
bottom) and below the growth a bad one shows across a *single* doubling (8× for a cubic
against 16× for a quartic). Those two do not leave room, and the flat version that was tried
first duly reported healthy cases and missed the quartic about one run in twelve. Scaling the
allowance by `(len / BASE_LEN)^EXPONENT_LIMIT` asks the same question at every length — has
this case already outgrown the exponent it would be reported for? — so a linear matcher at the
top of the schedule sits 64× under the line instead of just over it.

### Why the schedule starts at 16 bytes

Resolution here is bought with *points*, and a slow build cannot afford many. Separating
`n^3` from `n^4` over one doubling means telling 8× from 16×, a factor of two that contention
on a shared runner eats; over two doublings it is 64× against 256×, which nothing eats.
Halving the base length buys that second interval for a quarter of what adding a point at the
top would cost — and in a debug build a quartic cannot pay for the top at all.

### Why the schedule looks one sample ahead

A ceiling on the sample just taken is applied one sample too late: on a quartic the next
measurement costs sixteen times the one that tripped it. Left to that, the anchor case reached
128 bytes in a debug build, took 12 s, and tripped the watchdog — which aborts the process and
reports nothing. Extrapolating the observed ratio forward puts the decision in front of the
cost. The extrapolation is deliberately naive (one ratio, no fit) because it guards a cost
rather than a verdict.

### The two surviving absolutes

- The **noise floor** (20 µs) is a property of the clock, not of the matcher; an optimised
  build does not make `Instant::now` more precise. It also floors the unit a ratio is taken
  against, so a base measurement that is itself noise cannot yield a ceiling made of noise.
- The **hang guard**, half the watchdog's budget and expressed in terms of it. It is never a
  verdict — `probe` reports on growth alone — and with the projection in front of it, it only
  has to absorb the error in an estimate.

A consequence worth stating: a build slow enough to stop the schedule early can yield a
finding with **no fitted exponent**, and that is not a weaker result. It means the growth
outran the instrument, which is worse than any number the fit could have printed. The anchor
test accepts either verdict rather than pinning the one release happens to produce, which is
what made it fail under `cargo test` in the first place.

## A contract that only one build enforces has to be enforced at the call site

`OnceLock` resolves to `std::sync::OnceLock` under `std` and to a lock-free `OnceBox`
shim otherwise, and the two make different promises. `std` runs the initializer exactly
once and blocks every other caller. The shim lets racing threads each run it, installs the
first result and drops the rest. Under the rule that every initializer is pure, the two are
indistinguishable; break that rule and the code is correct under `std` and wrong under
`no_std`.

Nothing in the estate would notice. The `no_std` build is compile-only -- it has no test
suite that could run an initializer twice and observe the difference -- so the wrong version
would ship green. This is the general shape of the problem: **a contract that only the
untested configuration enforces is not enforced at all.**

Two things follow, and both are done rather than written down as a caution.

The shim is now compiled under `cfg(test)` even when `std` is selected, so its own weaker
guarantee can be exercised with real threads: eight of them released from a barrier onto a
cold cell, sixty-four times, asserting that every caller ends up at one address holding a
value the initializer actually produced. That is the strongest statement available -- `f`
running exactly once cannot be asserted, because it is precisely what the shim does not
promise. A companion test pins the property that the cell *caches*, which correctness never
depends on and performance entirely does; it is what a mutant replacing `get_or_init` with a
fresh `Box::leak` per call now dies to. `.cargo/mutants.toml` excluded exactly that mutant
on the ground that no `std`-build test could reach it. That exclusion is now deleted.

The purity requirement itself is checked where initializers are *written*, in
`regexity_macros_impl/tests/once_purity.rs`, because that is the only place all of them are
visible at once: inspecting generated code only sees the call sites some pattern happens to
reach. Every initializer the emitter produces is a single constructor call over literal
arguments, and the test holds it to that -- a `;`, an assignment or a `let` in one fails in
the crate that introduced it. The two call sites that interpolate a constructor built
elsewhere are named in an allowlist and covered from the other end, by scanning the code the
emitter actually emits.

## The generated code has a consumer, and it is a committed crate

Two front-ends compile a pattern: the `regex!` macro and the `codegen` builder a build
script calls. Only the first had anything that compiled its output. `RegexBuilder::build`
returning a `TokenStream` was checked by stringifying it and grepping; the size gate pinned
its byte count without ever `include!`ing it. Nothing wrote the tokens to a file and built
them, which is the entire documented workflow, and the snippet describing it was marked
`ignore`.

`crates/regexity_codegen_tests` is that build script, committed as a workspace member so
`cargo test` builds it: five matchers spanning a class scan, a case-folded literal, a
capture group, a non-default dialect and a set, formatted with `prettyplease`, written to
`$OUT_DIR`, `include!`d and exercised. It deliberately does **not** enable the `macros`
feature -- a stray `regex!` would let the codegen path lean on the macro path's coverage.

What this buys is the *seam*. Tokens that parse are not the same claim as tokens that
compile in a foreign crate: a `::regexity::` path that does not resolve, a helper that is
`#[doc(hidden)]` but not re-exported, or output that is not a valid `syn::File` would all
pass every other test and fail here, at `cargo build`. Injecting a reference to a private
`helpers::search` item into the emitter produces exactly that, and nothing else in the
estate notices.

It found something on its first run. The generated matcher type carried no doc comment, so
any consumer denying `missing_docs` -- as this workspace does -- got five warnings from code
it did not write. This is the same class of defect as the missing `Debug`: the
`#[allow(warnings, …)]` sits on the sibling module, not on the type, so *anything* on the
type has to be lint-clean on its own. It was fixed the same way, by emitting the thing
rather than suppressing the lint, since the type is public API on the consumer's docs.rs
page.

That is not free, and the numbers set the shape. Quoting the pattern in full cost `alt-16`
169 bytes (+12.5%) against about +70 elsewhere, because a doc that embeds unbounded user
input scales with the input rather than the matcher. Truncating at 48 characters and cutting
the prose to one word brings it to +94 (+6.9%), with only two of the twelve size-gate cases
moving more than 2% at all. `Regex::as_str` still returns the pattern in full. The empty
pattern gets prose instead of an empty code span, which `clippy::doc_markdown` reads as an
unbalanced backtick -- found by the two empty patterns in the fuzz corpus, and a reminder
that generated documentation is generated *code* and is linted like it.

## A crate must not dev-depend on itself, because features are unioned

`regexity_macros_impl` used to carry `regexity_macros_impl = { path = ".", features =
["unicode-properties"] }` in its own `[dev-dependencies]`, so that a bare `cargo test`
had the Unicode property tables. Cargo unions the features of every activation of a
package in one build, and a dev-dependency is an activation, so this turned all three
`unicode-*` features on for **every** test build of the crate -- `--no-default-features`
included. There was no invocation, in CI or on a developer's machine, that compiled the
crate with them off.

That is more than an unused configuration. The three `#[cfg(not(feature = "unicode-..."))]`
stubs in `unicode_props.rs` are where the crate's promise that a disabled category is a
*compile error* rather than a silently empty character class is actually kept, and they
were unreachable code in every build that existed. Setting `required_feature`'s `age` arm
to `None` -- which makes `\p{age=3.0}` compile to a class matching nothing -- was invisible
to the entire suite; it now fails `disabled_property_feature_errors` by name.

The dev-dependency is gone, the features are passed on the command line, and a five-entry
`features` matrix in `ci.yml` builds `--no-default-features` plus each feature alone. Two
tests whose diagnostics legitimately change with the tables (`unknown_property_name_errors`,
`unknown_property_value_errors`) are `#[cfg]`-gated on the features they need, rather than
being written to accept either message: a test that passes under both configurations of the
thing it is testing is the failure mode this whole exercise was about.

Rejected: keeping the self-dependency and adding a matrix anyway (the matrix would have been
theatre -- all five cells build the same code); and making `disabled_property_feature_errors`
assert only that *something* happens (it would then pass with the stubs deleted).

## A macro's error belongs on the source that caused it, and only a UI test can say so

Every diagnostic a user of `regex!` sees is a `compile_error!` token stream. The tests for
it asserted `to_string().contains("compile_error")` plus a needle, which is all a token
stream can show: spans are carried but never printed. Replacing every span in this crate
with `Span::call_site()` -- turning "error at your pattern" into "error somewhere in this
macro" -- passed the entire workspace.

Two things followed. The first is that the build errors did not have a useful span to
lose: `quote!` stamps `Span::call_site()` on everything, so a rejected pattern underlined
the whole invocation. `regex!` now emits its `compile_error!` with the pattern literal's
span for a `CompileErrorKind::Parse` error, and at the call site otherwise -- an options
error is a complaint about the invocation, not about the text, and pointing it at the
pattern would be a lie with a caret under it.

`regex_set!` is harder, because `RegexSetBuilder::build` reports *that* a pattern was
rejected and not which one. Rather than change that signature, the macro finds the culprit
on the error path by re-running the build over each pattern alone and blaming the first
that fails. This costs an extra compile per pattern only on the way to failing the build,
which is a compile that is not going to finish anyway. Rejected: adding a pattern index to
`CompileError` (it is published API, and the index would be meaningless for the single-
pattern builder that shares the type); and blaming the first literal unconditionally, which
names an innocent one whenever the second pattern is the broken one.

The second is `trybuild`. `crates/regexity_macros/tests/ui/` compiles five bad invocations
and diffs `rustc`'s rendering against a committed `.stderr`, so the underline is part of the
assertion rather than a property no test can observe. The files agree byte for byte between
the pinned nightly and stable. Regenerate with `TRYBUILD=overwrite`.

## An oracle that declines a divergence is hiding a bug

The Java differential oracle (`crates/regexity_fuzz_tests/java_oracle/Oracle.java`)
found five disagreements between `Dialect::Java` and `java.util.regex` within
minutes of first running. Four of them were `regexity`'s, and every one of the
four had been sitting in a profile that was assembled from documentation:

1. A multiline `^` matched at the end of the input. The `Pattern` javadoc says
   it does not — "after any line terminator except at the end of input" — and
   JDK 21 agrees. Modelled as `DialectProfile::caret_at_end_of_input`.
2. An empty haystack under multiline reported a `^` at offset 0. This looked
   like a JDK bug and was briefly *declined* in the driver, with a comment
   explaining that agreeing with it would mean shipping the bug. It is in fact
   rule 1 again: offset 0 of an empty input is the end of input. Fixing the
   profile deleted the decline.
3. `"a\r\nb"` reported a line boundary between the two bytes. Java reads `\r\n`
   as one terminator; JavaScript does not. Modelled as
   `LineTerminators::pairs_crlf`.
4. `\b` disagreed around combining marks. Java's `\b` is *not* derived from
   Java's `\w`: it starts from the same ASCII set, then counts a non-spacing
   mark as a word character when the character it sits on is a Unicode letter or
   digit. `"e\u{301}"` has `\b` at 0 and 2 but `\w` only at 0, and
   `"\u{e9}\u{301}"` shows the base test is Unicode while the direct test is
   ASCII. Modelled as `DialectProfile::combining_marks_extend_words` and
   `helpers::is_boundary_java`.

The fifth is Java's, and is the only one still declined: `java.util.regex` does
not unwind capture groups when it backtracks out of an atomic group, so
`"(?>(a))x|ab"` over `"ab"` captures group 1 while `"(?:(a))x|ab"` does not.
Two patterns that differ only in atomicity report different captures for the
same successful match. That is a wart, not a semantic, and copying it would make
`regexity` disagree with PCRE and .NET to agree with one implementation detail.

The rule the episode leaves behind is the one item 2 breaks: **a decline is a
claim, and it has to be argued.** Declining is the honest answer when the two
engines are being asked different questions — UTF-16 code units against scalar
values, say — or when the other engine is provably self-inconsistent, as in the
fifth case, which is why `java_leaks_captures` carries the four-line
reproducer table that proves it. It is the *dishonest* answer when it is
standing in for "we do not model this yet", because then the sweep is green and
the defect is still shipped. The tell is that the decline was written as a
workaround for someone else's bug and turned out to be documented behaviour: if
a decline cannot cite a measurement showing the other engine contradicts itself,
it is a `TODO` wearing a comment.

The scope-shaped consequence is that these four were all found by *one* new
oracle over a corpus that already existed. The generated corpus is worth more
than any of the individual pools in it, because each new engine bolted onto it
re-audits every rule the profile already claimed.

---

## A wide alternation dispatches on its first byte

Alternation is ordered, so the straightforward emission is a chain: try branch
one, and on failure try branch two, at every start position. That is linear in
the number of branches, and there are patterns where the number of branches is
the entire cost of the search. The date regex in rebar's `03-date` is 6,348
bytes and **990 branches**, run case-insensitively over a haystack that matches
about every five bytes, so almost every position pays for almost every branch.

`try_emit_switch` exists to collapse that chain into a jump table: bucket the
branches by the byte they can begin with, and let a `match` on `bytes[pos]`
select the handful that could possibly match here.

The bucketing was previously driven by `leading_char`, which recognised only a
literal lead — `One`, `Multi`, and a `Concatenate` beginning with one. Two
things followed, and the second is the expensive one:

- a branch opening with a character class was unclassifiable, and
- *one* unclassifiable branch made the emitter abandon the switch **for the
  whole alternation**.

The date pattern has branches opening `[0-3]`, and under `(?i)` branches
opening `[Jj]`. So the switch never fired at all, and all 990 branches were
tried at every position. It emitted 4,250 functions to do it.

### Not knowing is a valid answer

The fix is not to classify more shapes — though it does that too. It is to stop
treating an unclassified branch as fatal.

The asymmetry that makes this work: a branch whose first byte is known to lie
in some set `S` **cannot** match at a position whose byte is outside `S`, so
leaving it out of those buckets removes only attempts that were going to fail.
A branch whose first byte is *not* known might match anywhere, so it is left in
everywhere — every bucket, plus the default arm. Unknown branches cost code
size, not correctness.

That inverts the failure mode. `branch_first_bytes` returning `None` is always
safe and merely slow; returning a wrong `Some` silently drops a branch from
arms it belonged in, and a dropped branch is a match that is never reported.
Every rule in it is therefore written to over-approximate rather than guess:

- a class taking non-ASCII characters records its exact ASCII members and also
  joins a separate `0x80..=0xFF` fallback arm; this keeps Unicode case-fold
  classes out of unrelated ASCII buckets without losing high-byte starts;
- a class with more than `MAX_BRANCH_FIRST_BYTES` ASCII members is refused.
  The limit is 64, enough for token classes such as `[A-Za-z0-9_-]` but still
  below near-universal classes such as `.`;
- a `Concatenate` accumulates the possible starts of nullable leading elements
  and continues to the first required element, so `a*b` is classified as
  starting with either `a` or `b`.

### The two traps

Generalizing this introduced two ways to be wrong that the old restriction had
ruled out by construction.

**Nullable branches.** The old switch could answer `None` outright at
`pos == bytes.len()`, because every branch was known to consume a byte and so
every branch necessarily failed there. Admitting branches that can match the
empty string makes that answer wrong: `abc|x*|def` must match at the end of the
haystack, where there is no byte to switch on at all. Nullable branches are
therefore never bucketed — they are unclassifiable by definition — and the
end-of-haystack arm still runs them.

**Sharing.** A branch can land in twenty buckets, and emitting it twenty times
would trade the chain for a code-size explosion. Each branch is emitted once and
the arms share the `Ident`.

Order is preserved within every bucket, so leftmost-first is unchanged: the
switch changes which branches are *attempted*, never which one wins.

### What it cost and bought

Nothing in a match result reveals any of this, which is why `CodegenFacts`
gained an `alternation_switches` count — the tests pin the decision rather than
guessing a pattern shape and asserting an answer the chain would produce too.

`rebar/alt-casei-en` initially fell **18.0%** in instruction count. Splitting
ASCII buckets from the high-byte fallback and admitting wider token classes
then reduced the exact 96-pattern Nosey Parker scan from **30.82 billion to
18.59 billion instructions** (39.7%). The isolated
`alt/unicode-wide-switch` mirror costs 1.92 million instructions versus 3.95
million with the old all-or-nothing Unicode classification (51.4% less).

It does not close the gap on `03-date`, and it cannot. Bucketing makes each
position cheaper by a constant factor; `rust/regex` answers that benchmark with
a lazy DFA whose cost does not depend on the branch count at all. Closing that
requires a different engine, not a better chain.

## A DFA tier, determinized at build time

We are a backtracker: every node becomes a function that calls its
continuation, and the call stack is the backtracking stack. That is what buys
backreferences, lookaround and leftmost-first semantics, and it is also why a
pattern with 990 alternation branches pays for 990 of them at every position it
tries. Against `rust/regex` on such patterns we lose by 22x to 31x, and no
constant factor reaches that, because the problem is the *shape* of the cost.

A DFA does not have that shape. It merges the alternatives into states and
advances one state per byte, so the branch count stops appearing in the cost.

### Why determinizing at build time is an advantage rather than a hazard

Determinization is worst-case exponential, which is why an engine that builds
its automaton while the program runs must build it lazily — and then pay a
state-cache lookup per byte, and cope with the cache being cleared mid-search.
We build ours during compilation, where a blow-up costs nothing but a fallback
to the matcher we were going to emit anyway. That is what lets the table be
*complete* and static: no warmup, no cache, no eviction, no miss path. It is the
one place our build-time position is asymptotic rather than constant.

### Two passes, because a DFA forgets its path

A forward pass can say where the leftmost match *ends*; it cannot say where it
began. The start is recovered by running the **mirrored** pattern backwards
from that end. `reduce::mirror::mirror` already swaps `Bol`/`Eol` and
`Beginning`/`End`, so the mirrored pattern's anchors mean the right thing
already and the search loop swaps nothing.

The two passes are not looking for the same thing, and this is the easiest place
to be quietly wrong. Forward is **leftmost-first**: on reaching a match during
the epsilon closure the walk clears its stack, because everything still on it is
strictly lower priority — exactly the alternatives a backtracker would never
have reached. Reverse is **longest**: the *earliest* start is the *longest*
reverse match, so it must not truncate. Building the reverse pass with the
forward pass's semantics answers 1 instead of 0 for `ab|b` on `"ab"`, and every
span comes out short.

### Mirroring reverses nodes; it cannot reverse bytes

The tree has no bytes in it — the UTF-8 encoding happens in the NFA builder. So
a mirrored tree still asks for `α` as `CE B1`, while a stream read right to left
hands over `B1` first. The reversed automaton therefore encodes each character
back to front. Without that, no non-ASCII character matches at all, and the
symptom is a forward match whose start cannot be recovered.

### A state carries what came before it

`^`, `\b` and friends are conditions on a *position*, and half of what they need
is the byte on the left. The DFA state identity therefore carries a four-valued
summary of the previous byte — start of input, word, line terminator, or other.
The byte on the *right* is known only when the transition is taken, so "does a
match end here" is a property of a state **and** the byte that follows it, and
it rides as a flag in the top bit of the transition entry rather than in a
column of its own.

That has a consequence for the reverse pass that is easy to miss. The reverse
search stops at a floor — the position the forward pass started from — to keep
`find_iter` from rescanning the prefix each time. Reaching the floor is the last
position a match may *begin at*, not one past it, so the match flag has to be
read at the floor before the loop gives up. Reading it after is a one-line
defect that loses every match not reaching offset zero.

### The alphabet is compressed, and the conditions are part of it

Bytes no transition can tell apart share a column, computed by iterative
refinement over every byte range in the NFA. The refinement also has to include
`is_word_byte` and "is the line terminator", because a look condition is
evaluated on one representative byte per class; a class straddling the word
boundary would make that representative speak for bytes that disagree with it.

Note that the *forward* table's alphabet describes the search rather than the
pattern: the unanchored prefix loop steps whole characters, so it mentions every
UTF-8 lead and continuation range whatever the pattern says. The anchored
reverse table is the one that shows what compression achieved.

### What it refuses

Backreferences, lookaround, atomic and possessive loops, conditionals and `\G`
are refused: their meaning depends on *how* the match was found, which is
precisely what a finite automaton over the input has forgotten. `\Z` is refused
for a narrower reason — it asks whether the byte after the next one ends the
input, and the transition table has one byte of lookahead.

Refusal has to happen on the tree **as parsed**. The atomicity pass rewrites
greedy loops into atomic ones wherever it can prove backtracking into them
cannot change the answer, and afterwards those are indistinguishable from the
atomic loops the user wrote. Only the latter change the language, so only the
latter must be refused.

A Unicode `\b` is not refused but deferred: it sets `quit_non_ascii`, and the
search returns `Quit` on non-ASCII input so the caller falls back. This is what
`rust/regex` does, and for the same reason — a byte does not determine the
word-ness of the character it belongs to.

### How the construction is checked

The claim is that a priority-ordered powerset construction reports the same span
a leftmost-first backtracker would, which is a statement about every pattern and
every haystack and so cannot be checked by reading it. It is checked against the
`regex` crate, which is leftmost-first as we are, so a disagreement is a defect
here rather than a difference of opinion.

Five sabotages establish that those tests are not vacuous, each caught by the
test that names its mechanism: removing the priority truncation, giving the
reverse pass the forward pass's semantics, leaving a character's bytes unreversed
in the reverse automaton, dropping the word-byte refinement from the alphabet,
and reading the reverse match flag one position too late.

### Choosing the tier: what the table has to beat

The table is not free, and the thing it replaces is usually not slow. Selecting
it on "this pattern has no literal to search for" regressed 36 cases of the
instruction-count suite, `class/dense` by 39x. The mistake was reading
`StartOpt::FirstSet` as *the absence of a prefilter*. It is not: it is a
vectorized byte-set scan that clears sixteen bytes with one comparison. A DFA
that reads every byte and does a table lookup per byte cannot win against that,
and no amount of build-time preparation changes the arithmetic.

What the table beats is *unbounded per-position work*. A backtracker's cost at
each position grows with the number of alternatives it must try there; a DFA's
does not. So the gate is the number of alternation branches, summed across
nesting — `alternation_width` — and `MIN_ALTERNATION_FOR_DFA` is 16. That figure
is calibrated as an upper bound rather than an optimum: it is the point at which
the whole instruction-count suite is unmoved, which says the tier takes nothing
it would lose with. Where it starts actually *winning* is below it somewhere and
is not yet known, because the corpus that would answer that question is the one
we cannot compile — see below.

The threshold also has to ask its questions in the order `emit_next_start` asks
them. That function consults `detect_reverse_inner` and `detect_trailing_classpair`
*before* `compute_start_opt`, so a threshold that consulted only the latter would
happily take a pattern whose real strategy was a `memmem` scan for an inner
literal. Both detectors are therefore re-run as guards.

### Emitting the table

Two transition tables plus their per-state metadata and byte-class maps.
They are emitted as byte-string literals and decoded by `const fn` rather than
written as array literals, because a few hundred thousand comma-separated
integer tokens is a parser's worst case and the literal is one token. The
encoding is explicitly little-endian on both sides; the decoder does not consult
the host's byte order, so a cross-compile cannot silently produce a table the
target reads backwards.

Transitions are uniformly packed as `u16`: state zero is dead and bit 15 is the
match flag, leaving 32,767 representable live states. The determinization cap is
16,384, so overflow is impossible by construction. This halves the original
`u32` representation and makes the table budget a byte budget rather than an
entry budget. With the benchmark's actual case-insensitive flag, the rebar date
pattern occupies 8.28 MB (4,140,864 entries) instead of 16.6 MB.

### What may be baked, and why that was the hard part

Baking a transition table means enumerating each character class over all 1.1M
scalar values. That is a demand no other part of the compiler makes: everything
else asks "is this character in this class" only about characters its own gate
admits, and every gate admitted ASCII only. The reason was that the compiler's
answer above ASCII was a *different* answer from the runtime's — assembled from
`std`'s `char` predicates, and wrong in both directions. `char::is_uppercase` is
true for `Ⅴ` U+2164, whose category is `Nl`, so a baked `\p{Lu}` matched a Roman
numeral; and no `std` predicate covers Unicode punctuation, so `\p{P}` was false
for every non-ASCII character.

The fix was not to teach the compiler a better approximation but to stop having
two answers. The general-category table, the category bit assignment, the
`\d`/`\w`/`\s` predicates and their Python and .NET variants now live in one
module that the runtime compiles and the code generator includes by `#[path]` —
the same arrangement `case_fold` has always had, for the same reason. Agreement
is then not a property to maintain but a consequence, and what remains to check
is the mapping each side puts in front of it: a name resolved to the wrong mask,
or a bit index that means one category here and another there. Those are checked
exhaustively, over every scalar value rather than a sample, because a
disagreement is a disagreement about a particular character.

Case-folded classes use the same exceptional-orbit table on both sides but
assemble their ordinary upper/lower variants independently. A separate
exhaustive test compares compiler membership with the runtime fold predicate for
every scalar value, positive and negated categories, and wide ranges. That proof
admits folding to the DFA tier. The disjointness, class-run and prefilter gates
remain separately conservative; widening one consumer does not silently widen
the others.

Making membership exact was worth more than the tier. It let three gates widen
that had been closed only because of the approximation — the disjointness test
that decides whether a loop may be made atomic, the class-run scanner, and the
first-set prefilter — so a pattern with a `\p{...}` in it now gets optimisations
that were previously refused on principle.

Enumeration is now a fallback only for genuine set-operation expressions and
properties without a structural range representation. A class made of explicit
ranges is sorted and merged directly, complemented when negated, and split
around the UTF-16 surrogate hole before UTF-8 lowering. General categories and
the `\d`/`\w`/`\s` families consume a checked-in category-run table; each NFA
construction filters that table instead of walking all 1.1 million scalar
values. An exhaustive test compares the table with the current
`unicode-general-category` dependency, so upgrading Unicode fails until the
table is regenerated. Generating the table during every clean build retired
56,396,176,674 instructions under Callgrind, which is why it is source data
rather than a build-script output. Tests also compare every direct built-in
range set with the membership sweep while asserting that the direct path never
invokes it.

Memoizing those direct expansions globally was measured and rejected. On a DFA
with `\p{L}` repeated across sixteen alternation branches, compiler cost moved
from 10,089,416,907 to 10,085,736,076 retired instructions, a 0.036% reduction.
That does not justify retaining shared `Rc` range storage in the compiler.

### What still keeps the corpus out

Correctness is no longer the constraint; whether full determinization terminates
at a useful size is. `ucd-parse`, `unstructured-to-json`, `bibleref`, `date` and
`parol-veryl` compile. Veryl's Unicode `\b` uses the byte DFA on ASCII haystacks
and falls back to the ordinary matcher on non-ASCII input. `url` did not finish
under a 200,000-state experimental cap in fourteen minutes, and `noseyparker`
exceeded that cap after 625 seconds. Those two need lazy determinization rather
than a larger static table.

Captures do not disqualify a pattern. The forward and reverse tables recover the
whole-match span. `find`, `find_iter`, `is_match` and `count` return that result
without running the capture resolver; only capture APIs run the ordinary emitted
matcher once at the exact start to populate slots. Its end must equal the DFA's;
a disagreement falls back to the ordinary search, preserving semantics while
the differential tests make that branch a defect detector rather than a normal
path. This distinction is load-bearing on rebar's captured `03-date` pattern:
the span-only path reduced the Unicode case from 79.1M to 18.6M instructions.
An exact 500-iteration reproduction of rebar's trimmed file regex now puts
Regexity at 2.49--2.66 ms versus `rust/regex` at 3.39--3.84 ms: about 1.3x
faster in ASCII mode and 1.4x faster in Unicode mode. The same reproduction of
the per-line `UnicodeData.txt` capture workload produces the expected 558,784
captured bytes and runs in 7.13 ms versus 11.24 ms, about 1.58x faster.

Byte-mode patterns use the same determinizer over a different lowering. A class
range becomes one `State::Byte` range directly, clamped to the byte alphabet;
text mode instead expands each scalar range into UTF-8 byte sequences. Thus
arbitrary non-UTF-8 haystacks are handled as bytes, not accidentally interpreted
as malformed text.
