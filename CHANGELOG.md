# Changelog

All notable changes to the `regexity`, `regexity_macros` and
`regexity_macros_impl` crates are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Dialect-accurate syntax for a large set of constructs real-world patterns
  use.** Each is gated on the dialect that actually has it, so a pattern copied
  from one engine cannot silently acquire another's reading:

  - **Nested quantifiers under `Rust`.** The `regex` crate applies a second
    quantifier to the loop the first produced, so `a++` is `(?:a+)+` there and
    `^a{2}+$` matches `"aaaa"`. `Pcre`, `Java` and `Python` keep the possessive
    reading of the same spelling, and `Go`, `DotNet` and `JavaScript` reject it,
    as RE2, .NET and V8 do.
  - **Brace-delimited numeric escapes.** `\x{1F600}` under `Rust`, `Go`, `Pcre`
    and `Java`; `\u{1F600}` under `Rust` and `JavaScript`. .NET and Python read
    `\x` as exactly two hex digits and neither PCRE2 nor Perl has `\u`, so both
    stay errors there.
  - **Lone surrogates in the UTF-16 dialects.** Under `DotNet`, `Java` and
    `JavaScript`, an escape such as `\uD800` is accepted and denotes the empty
    set, because a Rust `str` cannot hold one — so `[\uD800-\uDBFF]` compiles
    and matches nothing rather than failing to build. The code-point dialects
    still reject a surrogate, as `regex`, RE2 and PCRE2 do.
  - **`\p{...}` name spaces.** The UCD long value aliases (`\p{Uppercase_Letter}`,
    `\p{Space_Separator}`, `\p{Punct}`, `\p{Cntrl}`, `\p{LC}`, …), `\p{ASCII}`
    and `\p{Any}` everywhere; an `Is` prefix on a script or boolean property
    (`\p{IsLatin}`, `\p{IsWhite_Space}`) everywhere but `DotNet`, which spends
    that prefix on blocks. `Java` gains its own name space — the thirteen
    US-ASCII POSIX classes, `\p{L1}`, `\p{all}`, `\p{In<Block>}` and the
    `\p{java<Predicate>}` `Character` methods — and it *shadows* the UCD
    aliases, because `\p{Punct}` and `\p{Cntrl}` name different sets there.
    `Pcre` gains Perl's Unicode-flavoured `\p{XDigit}`, `\p{Blank}` and
    `\p{Word}`.
  - **`[]` and `[^]` under `JavaScript`**, the empty class and its complement.
  - **Atomic groups and possessive quantifiers under `Python`**, both of which
    `re` grew in 3.11.
  - **The `a` (ASCII) inline flag** under `Pcre` and `Python`, scoped
    (`(?a:...)`) or not, narrowing `\w`, `\d`, `\s` and `\b` without disturbing
    `\p{...}`.
  - **`\Q...\E` under `Go`**, which RE2 kept from Perl.
  - **`\<` and `\>` under `Rust`**, the `regex` crate's directed word
    boundaries. They were previously read as a literal `<` and `>`, which is
    correct for every *other* dialect and a wrong answer for this one.
  - **`\h` and `\H` under `Pcre` and `Java`**, horizontal whitespace and its
    negation, over the set PCRE2 and the `java.util.regex` javadoc agree on.
  - **`\R` under `Pcre` and `Java`**, any Unicode newline sequence, with
    `\r\n` consumed as one atomic item that never gives the `\n` back — so
    `\R\R` does not match `"\r\n"` and neither does `\R\n`.
  - **`[\b]` as the backspace U+0008** under `Pcre`, `DotNet`, `Python` and
    `JavaScript`, all four of which document that reading. It stays an error
    under `Rust`, `Go` and `Java`, which have none.
  - **The `\g` reference family under `Pcre`.** `\g1` and `\g{1}` are numbered
    backreferences, `\g-1` and `\g{-1}` count back from the most recently
    opened group, and `\g{name}` is a named one. `\g<N>` and `\g'N'` are
    PCRE2's Oniguruma-compatible *subroutine calls*, which is what they are read
    as rather than being folded in with the backreferences.
  - **Branch reset groups `(?|...)` under `Pcre`.** Every alternative numbers
    its capturing groups from the same base, so `(?|(a)|(b))` has one group and
    `(?|(a)|(b)(c))(d)` has three. The capture pre-scan makes the same choice, so
    a divergence would be a build failure rather than a renumbered pattern.
  - **Subroutine calls `(?N)` under `Pcre`**, recursive ones included, which is
    what a balanced-bracket pattern such as `^(\((?:[^()]++|(?1))*+\))$` needs.
    Following PCRE2 a call is atomic and restores every capture slot it wrote,
    so `grep -P '(a(.)c)(?1)'` and this agree that group 2 of `abcaXc` is `b`. A
    call that re-enters at a position it has already reached fails instead of
    recursing for ever, and a chain deeper than 128 fails instead of exhausting
    the native stack — both a reported non-match rather than a crash. A call is
    refused inside a lookbehind, whose body runs right to left.
  - **`\K` under `Pcre`**, which resets the *reported* start of the match
    without giving back the text before it. Capture groups keep their real
    spans, the match end and the resume point are unchanged, and the position is
    rolled back if the branch that recorded it is abandoned — including out of
    an atomic group, where PCRE2 and Perl disagree and this follows PCRE2. It is
    refused inside a lookaround or a conditional's condition, as PCRE2 has done
    since 10.38.

### Fixed

- **Unanchored searches no longer retry every interior position of a failed
  leading run.** `FirstSet` matchers with a substantial continuation now skip
  the remainder of an unbounded single-unit run after a complete failure,
  including runs inside a mandatory repeated group and dialects that reduce
  `X+` to `X X*`. Captured backreference-dependent patterns remain excluded.
  Captured searches also reject once per search when an unconditional literal
  byte or character class is absent. These changes remove the dominant
  repeated-work families from the `expressions.json` runtime sweep.

- **Multiline `^\s*literal` searches scan for the literal before testing line
  starts.** The scanner supports capture wrappers and ASCII case-insensitive
  literals, walks backward over the leading run to preserve the earliest
  leftmost start, and leaves the ordinary matcher to verify the complete match
  and recover captures.

- **Long required leading class runs with a mandatory suffix can use the DFA
  tier.** Standalone class runs retain their cheaper specialized scanner, while
  suffix-bearing runs with a minimum of at least eight avoid verifying every
  interior position of a dense run.

- **General loops with captured or internally unbounded bodies no longer exhaust
  the native stack on long matches.** The remaining recursive loop forms used
  one Rust call frame per repetition and all 12 process failures found by the
  `expressions.json` sweep aborted on a 65,536-byte input. They now use an
  explicit frame stack and restore capture slots from a matching rollback stack
  while backtracking. Exhaustive small-alphabet comparisons preserve match and
  capture order, and the 12 real-world patterns complete on the original long
  input. The stack-safe machinery increases generated source for the two
  affected code-size fixtures by 8.8% and 29.1%; the deterministic baseline
  records that deliberate size-for-safety trade.

- **The DFA tier no longer spends unbounded build time on a table it then
  throws away.** Determinization was capped at 16,384 states and 8.5 MB of
  table, and neither cap bounds the *work* of reaching them: a DFA state is an
  ordered set of NFA states, and every row costs one epsilon closure per byte
  class, each proportional to the set's size. A bounded repeat such as
  `.{0,200}` expands to two hundred copies of a wildcard, an unanchored search
  keeps a live position in every copy at once, and the sets grow with the repeat
  while the state count grows as the powerset. The sweep over
  `expressions.json` timed out at 180 seconds on 65 such patterns — 54
  `ua-parser` rules and 11 YARA rules — every one of which was going to be
  declined anyway.

  Determinization now carries a deterministic work ceiling, shared between the
  forward and reverse passes of one compilation, and exceeding it is a decline
  like any other: the pattern gets the backtracking matcher it was always going
  to get. The ceiling counts work units rather than seconds, so which matcher a
  pattern compiles to stays a property of the pattern and not of the machine
  that built it. All 65 now compile, and the worst of them went from more than
  ten billion work units to a bounded 400 million.

- `.NET` character-class subtraction no longer mistakes the `-[` of
  `[\W_-[·]]` for a range ending at `[`; it now reports .NET's own
  "a subtraction must be the last element" where the subtraction is misplaced.
- The capture pre-scan now stops at the `]` of a JavaScript `[^]`, instead of
  reading it as a class member and swallowing the parentheses that follow.

### Changed

- **A regular pattern can no longer be compiled into an unbounded backtracking
  search.** When the selection chain reaches the continuation-passing matcher
  for a pattern whose ambiguity shape has no provable polynomial ceiling — a
  general loop whose body can re-enter itself at one position, such as
  `\A(?:(a.)|(.a))+b\z`, where each iteration doubles the paths a backtracker
  must try — the matcher is lowered through the generated Pike-VM program
  instead, which is `O(haystack bytes × program states)` with memory bounded by
  the program. `CodegenFacts::backends` reports the continuation-passing
  backend declined with `UnboundedWorstCase`. Answers are unchanged; only the
  engine that produces them is. A pattern that is not regular — a
  backreference, a lookaround — compiles no such program and keeps the matcher
  it had.

  The Pike-VM program now has a *tagged* form, which publishes capture groups
  directly rather than only whole-match spans, so `captures`, `replace` and
  `split` are covered too. That form is what the one-pass machine cannot
  supply: one-pass eligibility is exactly unambiguity, so an ambiguous pattern
  such as `(a|ab)(c|bc)` had no bounded capture-publishing engine before. The
  walk keeps one capture history per program state per position rather than one
  per live path, which is what keeps its memory `O(states × slots)`.

- **End-anchored patterns keep their backward search when eager
  determinization declines.** A pattern whose every accepting path passes
  through `\z` has a match end the haystack alone fixes, and searching backward
  from it reads only as far as the pattern requires instead of rescanning a
  long miss from byte zero. That candidate previously existed only where the
  mirrored transition table could be built; it is now also generated from the
  undeterminized mirrored program, walked either behind a bounded per-search
  transition cache or directly, so every end-constrained regular pattern has
  one. A pattern with capture groups is no longer refused: a forward ordered
  confirmation — a one-pass machine, or the tagged Pike walk when the pattern
  is ambiguous — runs inside the span the backward walk found, since a mirrored
  walk establishes the span but not which capture history produced it.

- **Matchers lowered through an automaton tier resolve capture-group names.**
  `Captures::name` on a matcher generated by the Pike-VM, one-pass or reverse
  backend previously reported every name as missing, because those tiers did
  not emit the compile-time name resolver the continuation-passing lowering
  does. Positional access was unaffected.

- **Determinization is materially faster**, which shortens every build that
  selects the DFA tier as well as every build that declines it. Byte-class
  refinement now runs once per distinct byte range instead of once per NFA
  state; the closure walk reuses its buffers instead of allocating three vectors
  per transition; and the transition-set dedup is an epoch stamp rather than a
  linear scan, removing a term quadratic in the state-set size. The tables
  produced are identical. rebar's `03-date/unicode`, the largest table the tier
  emits, went from 10.2 s to 1.7 s.

- **Breaking (default features): `unicode-properties` is no longer a default
  feature** of `regexity`, `regexity_macros` or `regexity_macros_impl`. Neither
  are the three categories it covers — `unicode-bool`, `unicode-script` and
  `unicode-age`.

  The property backends are the largest thing a downstream build pays for.
  Measured on a crate with a single `regex!` of `[a-z]+`, cold builds, best of
  two runs:

  | default feature set | cold build | crates in the tree |
  |---|---:|---:|
  | before (`std`, `macros`, `unicode-properties`) | 11.52 s | 43 |
  | after (`std`, `macros`) | 5.33 s | 12 |

  Thirty-one of those forty-three crates existed only to answer `\p{…}`. The
  match-time cost is unchanged either way: properties are resolved during code
  generation and baked into code-point range checks, so no Unicode data crate is
  ever linked into a binary.

  **What still works with no features added.** General categories (`\p{L}`,
  `\p{Lu}`, `\p{Nd}`, …), `Is<Block>` blocks, and the `std`-backed boolean
  properties are resolved by the runtime and never needed these features.

  **What to do if you use `\p{Emoji}`, `\p{Greek}` or `\p{age=…}`.** Name the
  category you use:

  ```toml
  regexity = { version = "0.1", features = ["unicode-script"] }
  ```

  or `features = ["unicode-properties"]` for all three. Nothing narrows
  silently: a `\p{…}` whose category is switched off is a compile error naming
  the feature to add.
