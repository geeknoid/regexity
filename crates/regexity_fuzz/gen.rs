// Bounded random regex generator, shared by `build.rs` (which compiles the
// patterns) and the test harness (which re-derives them for reporting).
//
// # Why this is bounded so aggressively
//
// `regexity` compiles to a backtracking matcher with **no linear-time
// guarantee** (see `docs/DESIGN.md`, "Consequences of the design"), and the
// `fancy-regex` oracle
// backtracks too. An unconstrained generator will eventually emit a pattern
// like `(a*)*b`, whose cost is exponential in the haystack length — that is how
// an earlier ad-hoc version of this harness reached 36 GB RSS and had to be
// killed.
//
// Rather than rely solely on a watchdog to clean up afterwards, the generator
// keeps the *search space itself* small enough that pathological blowup stays
// survivable:
//
// * [`Budget::depth`] caps nesting, so recursion terminates structurally.
// * [`Budget::nodes`] caps total emitted atoms, so a pattern cannot explode in
//   size even at shallow depth.
// * Repetition bounds are capped at [`MAX_REPEAT`], so `{0,3}` is possible but
//   `{0,1000}` is not.
//
// These bounds are belt-and-braces with the runtime watchdog in `src/lib.rs`;
// neither alone is sufficient.

/// Hard ceiling on nested quantifiers / groups.
pub const MAX_DEPTH: usize = 3;

/// Hard ceiling on generated atoms per pattern.
pub const MAX_NODES: usize = 24;

/// Largest counted-repetition bound the generator will emit.
pub const MAX_REPEAT: usize = 3;

/// Unbounded quantifiers (`*`, `+`) allowed per generated pattern.
///
/// Two still permits the interesting shapes -- a starred group followed by a
/// starred atom, greedy/lazy interaction, backtracking into a previous factor --
/// while keeping the number of ways to split a haystack quadratic rather than
/// arbitrary-degree polynomial. See `Budget::unbounded`.
pub const MAX_UNBOUNDED: usize = 2;

/// Longest pattern string accepted; anything longer is discarded by `build.rs`.
pub const MAX_PATTERN_LEN: usize = 160;

/// A tiny xorshift PRNG. Deterministic and dependency-free so `build.rs` and the
/// test harness can reproduce an identical stream from the same seed.
pub struct Rng(u64);

impl Rng {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        // `| 1` keeps the state non-zero, which xorshift requires.
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() % (n as u64)) as usize }
    }

    pub fn chance(&mut self, pct: usize) -> bool {
        self.below(100) < pct
    }

    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        let i = self.below(xs.len());
        &xs[i]
    }
}

/// Remaining generation allowance. Both fields only ever decrease, which is what
/// guarantees termination.
pub struct Budget {
    pub depth: usize,
    pub nodes: usize,
    /// Number assigned to the most recently *opened* capture group.
    ///
    /// Regex numbers groups by open-parenthesis order, so this must be bumped on
    /// open, not on close, or emitted backreferences will name the wrong group.
    pub opened: usize,
    /// Numbers of capture groups that have been fully *closed*.
    ///
    /// Backreferences are drawn only from here. A reference to a still-open
    /// group (`(\1a)`) is a three-way dialect split — JavaScript matches empty,
    /// .NET/PCRE fail, Python rejects the pattern — so it says nothing about
    /// regexity's correctness and would mask real findings. Listed with the other
    /// exclusions in `README.md`, "What is deliberately not generated".
    pub closed: Vec<usize>,
    /// How many more unbounded quantifiers (`*`, `+`) this pattern may use.
    ///
    /// Unbounded quantifiers over overlapping alphabets are what make matching
    /// superlinear: `k` of them concatenated give O(n^(k-1)) ways to split a run
    /// the tail then rejects. Three was enough to run one 200-byte haystack for
    /// 30 s — `[[:alpha:]]+(?:(?:0|a+)a*)` — which aborts the whole suite via the
    /// watchdog. Since the pool is re-drawn whenever the seed changes, and the
    /// nightly sweep varies the seed daily, an unbounded count is a standing
    /// source of random aborts rather than a rare one.
    ///
    /// Capping the count bounds the exponent without banning the constructs.
    pub unbounded: usize,
}

impl Budget {
    #[must_use]
    pub fn new() -> Self {
        Self {
            depth: MAX_DEPTH,
            nodes: MAX_NODES,
            opened: 0,
            closed: Vec::new(),
            unbounded: MAX_UNBOUNDED,
        }
    }

    /// Claim one unbounded quantifier, or report that the pattern has used its
    /// allowance and must take a bounded one instead.
    fn spend_unbounded(&mut self) -> bool {
        if self.unbounded == 0 {
            return false;
        }
        self.unbounded -= 1;
        true
    }

    /// Consume one node. Returns `false` once the budget is exhausted, at which
    /// point callers must emit a leaf rather than recursing.
    fn spend(&mut self) -> bool {
        if self.nodes == 0 {
            return false;
        }
        self.nodes -= 1;
        true
    }
}

impl Default for Budget {
    fn default() -> Self {
        Self::new()
    }
}

/// Which constructs a generated pattern may use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flavor {
    /// Only constructs the `regex` crate can also parse, so it can act as oracle.
    RegexCompatible,
    /// Backtracking-only constructs (lookaround, backreferences, atomic groups,
    /// possessive quantifiers). Oracled by `fancy-regex` instead.
    Backtracking,
    /// Backtracking minus the constructs a JavaScript `RegExp` lacks: no atomic
    /// groups, no possessive quantifiers, no `\A`/`\z`. Oracled by Node.
    JavaScript,
    /// Backtracking minus the constructs Python `re` lacks, plus its
    /// fixed-width lookbehind restriction. Oracled by `CPython`.
    Python,
    /// Backtracking minus the constructs .NET lacks: no possessive quantifiers
    /// and no POSIX bracket classes, but atomic groups and variable-width
    /// lookbehind are both present.
    ///
    /// Oracled by the .NET driver under `dotnet_oracle/`. This flavor feeds two
    /// pools: the forward one the oracle checks, and the right-to-left one,
    /// which has no oracle because `right_to_left` is a .NET-only flag whose
    /// check is reduce-parity instead. They draw from separate streams — see
    /// [`pool_stream_nth`].
    DotNet,
    /// Backtracking restricted to what `java.util.regex` shares with the `Java`
    /// dialect: atomic groups and possessive quantifiers are both present, POSIX
    /// bracket classes are not, and a lookbehind body is kept fixed-width.
    ///
    /// Oracled by the `java_oracle/Oracle.java` driver.
    Java,
}

impl Flavor {
    /// Whether the pool's oracle understands `[[:alpha:]]` as a POSIX class.
    ///
    /// JavaScript, Python, .NET and Java read it as an ordinary set of
    /// characters, and the `DotNet` profile refuses it outright rather than
    /// silently matching something else.
    fn has_posix_classes(self) -> bool {
        matches!(self, Self::RegexCompatible | Self::Backtracking)
    }

    /// Whether the flavor may emit atomic groups, `(?>...)`.
    fn has_atomic(self) -> bool {
        matches!(self, Self::Backtracking | Self::DotNet | Self::Java)
    }

    /// Whether the flavor may emit possessive quantifiers, `a*+`.
    ///
    /// Separate from [`has_atomic`](Self::has_atomic) because .NET has atomic
    /// groups but no possessive syntax -- writing `a*+` there is a parse error,
    /// not a slower spelling of `(?>a*)`.
    fn has_possessive(self) -> bool {
        matches!(self, Self::Backtracking | Self::Java)
    }

    /// Whether the flavor may emit lookaround and backreferences at all.
    fn has_backtracking(self) -> bool {
        self != Self::RegexCompatible
    }

    /// Whether a lookbehind body must be a single fixed-width atom.
    ///
    /// Python `re` rejects any variable-width lookbehind, including an
    /// alternation of differing widths, so an unrestricted body would make
    /// almost every generated pattern fail to compile.
    /// Java accepts a bounded-width body, so this is stricter than it needs to
    /// be there -- but a bounded body would make the generator responsible for
    /// keeping its bounds in step with the dialect's cap, and the fixed-width
    /// subset already exercises the lookbehind emitters.
    fn fixed_width_lookbehind(self) -> bool {
        matches!(self, Self::Python | Self::Java)
    }

    /// Whether a generated literal may be non-ASCII.
    ///
    /// The `expand_case_variants` defect -- a Critical silent wrong answer --
    /// needed `(?i)` together with a non-ASCII literal *in the pattern*. Every
    /// pool sets `case_insensitive` 35% of the time, but [`LITERALS`] was pure
    /// ASCII, so the combination was unreachable and the defect survived every
    /// sweep until an audit read the code.
    ///
    /// Off for `JavaScript` and `Java`, and not because those engines cannot
    /// fold non-ASCII -- because they do it when their pool says they must not.
    /// `build.rs` forces `unicode = false` on both (a non-`u` `RegExp` and a
    /// `Pattern` without `UNICODE_CHARACTER_CLASS` are ASCII for `\w` and `\b`,
    /// which is the answer their oracle can express), while a non-`u` `RegExp`
    /// and a `UNICODE_CASE` `Pattern` both still fold `é` to `É`. A generated
    /// `(?i)é` there would hold a Unicode-folding oracle against an
    /// ASCII-folding matcher and report a difference in the pool's own option
    /// mapping rather than in regexity.
    fn has_non_ascii_literals(self) -> bool {
        !matches!(self, Self::JavaScript | Self::Java)
    }

    /// Whether the flavor may emit a flag-scoped group, `(?i:...)`/`(?-i:...)`.
    ///
    /// Only JavaScript lacks them: inline modifiers are an ES2025 addition and
    /// Node 22, the version CI installs, rejects `(?i:a)` as an invalid group.
    fn has_inline_flag_groups(self) -> bool {
        self != Self::JavaScript
    }

    /// Whether the flavor may write `(?i)` *inside* a group, so the flag scopes
    /// to the end of that group and not to the pattern.
    ///
    /// This is the shape the closed inline-flag-leak defect needed -- it took a
    /// hand-written `((?i)a)b`, because the generator set flags on the builder
    /// and never wrote them into pattern text.
    ///
    /// Narrower than [`has_inline_flag_groups`](Self::has_inline_flag_groups)
    /// because a mid-pattern `(?i)` is not portable: CPython has rejected it
    /// outside the first position since 3.11, JavaScript has no such syntax, and
    /// `java.util.regex` does not document the scope the other engines give it.
    /// The `regex` crate and .NET both scope it to the enclosing group, which is
    /// the semantics regexity implements.
    fn has_scoped_flag_spans(self) -> bool {
        matches!(self, Self::RegexCompatible | Self::Backtracking | Self::DotNet)
    }

    /// A per-flavor constant mixed into the pool seed, so the pools are
    /// independent streams rather than several views of one.
    fn salt(self) -> u64 {
        match self {
            Self::RegexCompatible => 0,
            Self::Backtracking => 0x5EED,
            Self::JavaScript => 0x1_5EED,
            Self::Python => 0x2_5EED,
            Self::DotNet => 0x3_5EED,
            Self::Java => 0x4_5EED,
        }
    }

    /// The anchors the flavor's oracle agrees with regexity about.
    fn anchors(self) -> &'static [&'static str] {
        match self {
            Self::RegexCompatible => ANCHORS_WITH_DOLLAR,
            Self::Backtracking => ANCHORS,
            // A JavaScript `RegExp` has no `\A`/`\z`, and its `$` is a true
            // end-of-text anchor, which is what the `JavaScript` dialect models.
            Self::JavaScript => &["^", r"\b", r"\B", "$"],
            // Python spells absolute-end `\Z`, not `\z`, and its `$` matches
            // before a trailing newline — both modelled by the `Python` dialect.
            Self::Python => &["^", r"\b", r"\B", r"\A", r"\Z", "$"],
            // .NET spells absolute-end `\z` and has `\Z` as well, but its `$`
            // matches before a trailing newline the way Python's does, so it is
            // left out for the same reason `Backtracking` leaves it out.
            Self::DotNet => ANCHORS,
            // Java spells absolute-end `\z`, has `\Z`, and its `$` matches
            // before a final line terminator -- the same three facts that keep
            // `$` out of the .NET set.
            Self::Java => ANCHORS,
        }
    }
}

/// A deliberately small alphabet: short haystacks over few distinct characters
/// maximise the chance that backreferences and lookaround actually fire.
const LITERALS: &[&str] = &["a", "b", "c", "0", "1", "_"];

/// Non-ASCII literals, drawn occasionally by
/// [`pick_literal`] for the flavors that can compare them.
///
/// Two clean case pairs from two scripts, and clean is the whole selection
/// criterion: `é`/`É` and `Δ`/`δ` map one code point to one code point in every
/// engine here. `ß`, `ẞ`, `ı` and the Kelvin sign do not -- their mappings
/// differ between simple folding, full folding and JavaScript's
/// `Canonicalize` -- so they stay where they already are, in the haystack
/// corpus, where they exercise the matcher without also asserting that six
/// engines agree about them.
const LITERALS_NON_ASCII: &[&str] = &["\u{e9}", "\u{394}"];

/// The share of non-capturing groups written as a flag-scoped group instead.
const FLAG_GROUP_PCT: usize = 25;

/// The share of capturing groups that open with an inline `(?i)`/`(?-i)`.
const FLAG_SPAN_PCT: usize = 20;

/// The share of literals drawn from [`LITERALS_NON_ASCII`], for a flavor that
/// allows them.
///
/// Low on purpose. The ASCII alphabet is small so that backreferences and
/// lookaround actually fire on short haystacks, and drawing a rare character
/// often would undo that.
const NON_ASCII_LITERAL_PCT: usize = 15;

/// One literal, non-ASCII a [`NON_ASCII_LITERAL_PCT`] share of the time.
///
/// Every site that used to write `rng.pick(LITERALS)` goes through here, so the
/// non-ASCII alphabet reaches loop bodies, lookbehind bodies and the
/// out-of-budget leaf as well as a bare atom.
fn pick_literal(rng: &mut Rng, flavor: Flavor) -> String {
    if flavor.has_non_ascii_literals() && rng.chance(NON_ASCII_LITERAL_PCT) {
        (*rng.pick(LITERALS_NON_ASCII)).to_string()
    } else {
        (*rng.pick(LITERALS)).to_string()
    }
}

const CLASSES: &[&str] = &[
    "[abc]", "[^abc]", "[a-c]", "[ab0]", "[^a]", r"\d", r"\w", r"\s", r"\W", r"\D", ".",
    // Case-folded built-ins: the surface that carried a real bug (see the
    // `(?i)\p{Lu}` fix), so it is worth continued fuzzing.
    r"\p{Lu}", r"\p{Ll}", r"\P{Lu}",
];

/// POSIX bracket classes, which only Rust, RE2 and PCRE have. JavaScript,
/// Python, .NET and Java read `[[:alpha:]]` as an ordinary set of characters,
/// so emitting these into those pools would compare two different patterns.
const POSIX_CLASSES: &[&str] = &["[[:alpha:]]", "[[:^upper:]]", "[[:digit:]]"];

/// Character-class set operations, which only the `regex`-compatible pool may
/// use: in PCRE (the backtracking pool's oracle) `&`, `-`, `~` and `[` are
/// ordinary class members, so these strings mean something different there.
const REGEX_ONLY_CLASSES: &[&str] = &[
    "[a-c&&b-d]",
    "[a-c--b]",
    "[a-c~~b-d]",
    "[[:alpha:]--[a-b]]",
    "[a[^b-z]]",
    "[abc&&[^b]]",
    "[^a-c&&b-d]",
];

const ANCHORS: &[&str] = &["^", r"\b", r"\B", r"\A", r"\z"];

/// [`ANCHORS`] plus `$`, for the pool whose oracle agrees with regexity about
/// what `$` means.
///
/// Under [`Dialect::Rust`] a non-multiline `$` lowers to a true end-of-text
/// anchor, exactly as the `regex` crate treats it, so `$` is safe to generate
/// for this flavor. The backtracking pool excludes it: its `Pcre` dialect gives
/// `$` the before-final-terminator meaning, which the oracle does not share.
const ANCHORS_WITH_DOLLAR: &[&str] = &["^", r"\b", r"\B", r"\A", r"\z", "$"];

/// Constructs deliberately excluded from generation because they hit
/// *documented, intentional* divergences from the `regex` crate. Emitting them
/// would drown real findings in known noise:
///
/// * `$` — only for the backtracking pool, whose `Pcre` dialect matches before a
///   trailing line terminator. The `regex`-compatible pool now generates `$`,
///   because under `Dialect::Rust` it means end-of-text just as it does in
///   `regex`.
/// * `{0}` / `{0,0}` — `regex` drops a trailing group quantified to zero, so its
///   capture arity differs. This is a `regex` artifact; regexity agrees with
///   .NET and PCRE.
/// * quantified *capture* groups — the capture span reported for the final
///   iteration of an empty-capable group differs by design
///   (`(a?)+` on `"a"` → regexity `(1,1)`, `regex` `(0,1)`; see
///   `docs/DESIGN.md`, "Differential parity testing").
///
/// Each is already pinned by the parity corpus, so nothing is left untested.
fn is_capture_group(atom: &str) -> bool {
    atom.starts_with('(') && !atom.starts_with("(?")
}

/// The quantifiers a pattern fragment uses, counted structurally.
///
/// Two callers need this and they must agree: `gen_quantified` uses it to decide
/// whether wrapping an atom in another quantifier is safe, and the pool tests use
/// it to assert no generated pattern exceeds [`MAX_UNBOUNDED`]. A second,
/// slightly different scanner in the tests would assert the generator obeys a
/// rule it was never asked to follow.
///
/// Scanning is structural rather than a `contains` test, because the same byte
/// means different things in different places:
///
/// * `*`, `+` and `|` are ordinary literals inside a character class.
/// * A `+` directly after another quantifier is a *possessive marker*, not a
///   quantifier of its own: `a++`, `a?+`, `a{2,3}+`.
/// * A `}` does not imply a preceding repeat. `\p{Ll}+` ends in `}` followed by
///   `+`, but that `+` is an unbounded quantifier over a Unicode class -- and
///   reading it as possessive is exactly how `(?:\p{Ll}+){1,3}`, a textbook
///   catastrophic-backtracking shape, escaped an earlier version of this scan and
///   ran a 200-byte haystack for 30 s.
///
/// So "may a possessive marker attach here" is tracked as an explicit flag set by
/// the quantifiers themselves, never inferred from the previous byte.
struct Quantifiers {
    /// Repeats with a finite upper bound: `{n}`, `{n,m}`, `?`.
    bounded: usize,
    /// Repeats with no finite upper bound: `*`, `+`, `{n,}`.
    unbounded: usize,
    /// Whether an alternation appears outside a character class.
    alternation: bool,
}

fn scan_quantifiers(s: &str) -> Quantifiers {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut in_class = false;
    // Whether the token just scanned was a quantifier, so a following `+` is a
    // possessive marker rather than a quantifier.
    let mut quantifiable = false;
    let mut q = Quantifiers {
        bounded: 0,
        unbounded: 0,
        alternation: false,
    };

    while i < bytes.len() {
        let c = bytes[i];

        // An escaped character is a literal whatever it is, so skip the pair.
        if c == b'\\' {
            i += 2;
            quantifiable = false;
            continue;
        }

        if in_class {
            if c == b']' {
                in_class = false;
            }
            i += 1;
            quantifiable = false;
            continue;
        }

        match c {
            b'[' => {
                in_class = true;
                quantifiable = false;
            }
            b'|' => {
                q.alternation = true;
                quantifiable = false;
            }
            b'*' => {
                q.unbounded += 1;
                quantifiable = true;
            }
            b'+' => {
                if !quantifiable {
                    q.unbounded += 1;
                }
                quantifiable = true;
            }
            b'?' => quantifiable = true,
            b'{' => {
                let numeric = s[i..].find('}').map(|off| i + off).and_then(|close| {
                    let body = &s[i + 1..close];
                    let ok = !body.is_empty()
                        && body.bytes().all(|b| b.is_ascii_digit() || b == b',')
                        && body.bytes().next().is_some_and(|b| b.is_ascii_digit());
                    ok.then_some((close, body))
                });
                match numeric {
                    Some((close, body)) => {
                        // `{n,}` is open-ended.
                        if body.ends_with(',') {
                            q.unbounded += 1;
                        } else {
                            q.bounded += 1;
                        }
                        i = close + 1;
                        quantifiable = true;
                        continue;
                    }
                    // A literal brace run, not a repeat.
                    None => quantifiable = false,
                }
            }
            _ => quantifiable = false,
        }

        i += 1;
    }

    q
}

/// How many bounded repeats `atom` already contains, or `None` if wrapping it in
/// another quantifier would be unsafe -- that is, if it alternates or already
/// repeats without a finite bound.
///
/// This is the gate that decides whether `gen_quantified` may build a nested
/// repeat. It must reject exactly the shapes whose nesting is exponential
/// (`(x+)+`, `(x*)*`, `(x{2,})+`, `(a|a)+`, `(?:\p{Ll}+){1,3}`) while admitting
/// the bounded ones (`(?:x{2,3}){1,2}`), because the bounded shape is the only
/// route to the loop-over-loop interval merge in `reduce.rs`.
///
/// The count is returned rather than a yes/no because bounded nesting is cheap
/// only in small doses. Counts multiply, so stacking three levels at
/// [`MAX_REPEAT`] means tens of copies of the innermost atom; the caller uses the
/// count to stop at a two-level stack, which is all the merge rule needs.
fn bounded_repeats(atom: &str) -> Option<usize> {
    let q = scan_quantifiers(atom);
    (!q.alternation && q.unbounded == 0).then_some(q.bounded)
}

fn gen_atom(rng: &mut Rng, b: &mut Budget, flavor: Flavor) -> String {
    // Out of budget or depth: emit a leaf. This is the base case that makes the
    // recursion total.
    if b.depth == 0 || !b.spend() {
        return pick_literal(rng, flavor);
    }

    let choices = if flavor.has_backtracking() { 8 } else { 4 };

    match rng.below(choices) {
        0 => pick_literal(rng, flavor),
        1 if flavor == Flavor::RegexCompatible && rng.chance(20) => {
            (*rng.pick(REGEX_ONLY_CLASSES)).to_string()
        }
        1 if flavor.has_posix_classes() && rng.chance(25) => {
            (*rng.pick(POSIX_CLASSES)).to_string()
        }
        1 => (*rng.pick(CLASSES)).to_string(),
        2 => {
            // Reserve this group's number now, so nested groups get the higher
            // numbers that a real engine would assign...
            b.opened += 1;
            let me = b.opened;
            let inner = gen_alt_inner(rng, b, flavor);
            // ...but only publish it as referenceable once the body is complete.
            b.closed.push(me);
            // `((?i)a)b` -- the flag scopes to this group and must not leak into
            // whatever follows it. Written here rather than as its own arm so
            // the group it scopes always has a body and a sibling to leak into.
            if flavor.has_scoped_flag_spans() && rng.chance(FLAG_SPAN_PCT) {
                let off = if rng.chance(50) { "-" } else { "" };
                format!("((?{off}i){inner})")
            } else {
                format!("({inner})")
            }
        }
        3 => {
            let inner = gen_alt_inner(rng, b, flavor);
            if flavor.has_inline_flag_groups() && rng.chance(FLAG_GROUP_PCT) {
                if rng.chance(50) {
                    format!("(?i:{inner})")
                } else {
                    format!("(?-i:{inner})")
                }
            } else {
                format!("(?:{inner})")
            }
        }
        4 => {
            let inner = gen_alt_inner(rng, b, flavor);
            if flavor.has_atomic() {
                // Atomic group: no backtracking back into it.
                format!("(?>{inner})")
            } else {
                format!("(?:{inner})")
            }
        }
        5 => {
            let inner = gen_alt_inner(rng, b, flavor);
            if rng.chance(50) {
                format!("(?={inner})")
            } else {
                format!("(?!{inner})")
            }
        }
        6 => {
            // A fixed-width body is a single literal: enough to exercise the
            // lookbehind machinery without tripping Python's width rule.
            let inner = if flavor.fixed_width_lookbehind() {
                pick_literal(rng, flavor)
            } else {
                gen_alt_inner(rng, b, flavor)
            };
            if rng.chance(50) {
                format!("(?<={inner})")
            } else {
                format!("(?<!{inner})")
            }
        }
        _ => {
            // Backreference to an already-*closed* group, when one exists.
            if b.closed.is_empty() {
                pick_literal(rng, flavor)
            } else {
                let n = *rng.pick(&b.closed);
                format!("\\{n}")
            }
        }
    }
}

/// Recurse one level down, restoring the depth afterwards so siblings each get
/// the full remaining allowance (the shared `nodes` budget still bounds total
/// size).
fn gen_alt_inner(rng: &mut Rng, b: &mut Budget, flavor: Flavor) -> String {
    b.depth -= 1;
    let s = gen_alt(rng, b, flavor);
    b.depth += 1;
    s
}

fn gen_quantified(rng: &mut Rng, b: &mut Budget, flavor: Flavor) -> String {
    let atom = gen_atom(rng, b, flavor);
    if atom.is_empty() || !rng.chance(45) {
        return atom;
    }
    // Quantifying a zero-width assertion is legal but uninteresting, and the
    // validity rules differ between engines, so leave lookaround bare.
    if atom.starts_with("(?=") || atom.starts_with("(?!") || atom.starts_with("(?<") {
        return atom;
    }
    // See `is_capture_group`: quantified captures diverge by design.
    if is_capture_group(&atom) {
        return atom;
    }
    // Never quantify a group that already contains an *unbounded* quantifier or
    // an alternation. `(x+)+` and `(a|a)+` are the two canonical recipes for
    // catastrophic backtracking: both make the number of ways to split the input
    // exponential in its length.
    //
    // `regexity` offers no linear-time guarantee *by design* (`docs/DESIGN.md`,
    // "Consequences of the design"), so generating these would only rediscover a documented
    // non-guarantee, while starving the run of useful correctness signal — one
    // such pattern tripped the watchdog after 5 s on a 48-byte haystack.
    //
    // Bounded nesting is the deliberate exception. `(?:X{c,d}){a,b}` cannot blow
    // up — the repetition count is a compile-time constant — and it is the *only*
    // way to build the `Node::Loop`-over-`Node::Loop` shape that the interval
    // merge in `reduce.rs` operates on. An earlier version of this guard also
    // matched `{`, which left that shape unreachable and let a real merge defect
    // (`(?:X{c,d}){a,b}` collapsing to `X{ac,bd}` without checking the resulting
    // intervals were contiguous) survive every run of the best oracle in the
    // crate. Suppressing it cost the fuzzer the one pattern family it most
    // needed.
    //
    // The nesting is capped at one level deep, and its wrapper at small counts,
    // because bounded does not mean cheap: counts *multiply*, and admitting
    // unrestricted stacking at `MAX_REPEAT` took the fuzz suite from 40 s to
    // 178 s for no extra shape coverage. One level is all the merge rule needs.
    let nested = match bounded_repeats(&atom) {
        // Unbounded or alternating: the documented backtracking recipes.
        None => return atom,
        Some(0) => false,
        Some(_) if atom.starts_with('(') => true,
        // Already a stack; wrapping again only multiplies cost.
        Some(_) => return atom,
    };

    let q = if nested {
        // Small and always bounded, so the outer/inner product stays tiny while
        // still producing both the contiguous and the non-contiguous case the
        // merge rule has to tell apart.
        match rng.below(3) {
            0 => "{2}".to_string(),
            1 => "{1,2}".to_string(),
            _ => "{2,3}".to_string(),
        }
    } else {
        match rng.below(5) {
            // Falls through to the bounded arm once the allowance is gone.
            0 if b.spend_unbounded() => "*".to_string(),
            1 if b.spend_unbounded() => "+".to_string(),
            2 => "?".to_string(),
            3 => format!("{{{}}}", 1 + rng.below(MAX_REPEAT)),
            _ => {
                // `lo` starts at 1 so `{0}`/`{0,0}` can never be emitted.
                let lo = rng.below(MAX_REPEAT);
                let hi = 1 + lo + rng.below(MAX_REPEAT);
                format!("{{{lo},{hi}}}")
            }
        }
    };

    // Greedy / lazy / possessive. Possessive is backtracking-only.
    let mode = match rng.below(10) {
        0..=1 => "?",
        2..=3 if flavor.has_possessive() => "+",
        _ => "",
    };
    format!("{atom}{q}{mode}")
}

fn gen_concat(rng: &mut Rng, b: &mut Budget, flavor: Flavor) -> String {
    let n = 1 + rng.below(3);
    let mut s = String::new();
    for _ in 0..n {
        if rng.chance(8) {
            s.push_str(rng.pick(flavor.anchors()));
        }
        s.push_str(&gen_quantified(rng, b, flavor));
    }
    s
}

fn gen_alt(rng: &mut Rng, b: &mut Budget, flavor: Flavor) -> String {
    let n = 1 + rng.below(2);
    let mut parts = Vec::new();
    for _ in 0..n {
        parts.push(gen_concat(rng, b, flavor));
    }
    parts.join("|")
}

/// Generate one pattern within the fixed [`Budget`].
pub fn gen_pattern(rng: &mut Rng, flavor: Flavor) -> String {
    let mut b = Budget::new();
    gen_alt(rng, &mut b, flavor)
}

/// Patterns every pool carries regardless of seed, prepended to the generated
/// ones.
///
/// The generator is a sampler, so it gives a *probability* of reaching a shape,
/// not a guarantee — and a shape that costs a real defect its detection deserves
/// better than a probability. `(?:(?:ab){2}){1,2}` is the minimal loop-over-loop
/// case for the interval merge in `reduce.rs`: the reduction rewrites
/// `(?:X{c,d}){a,b}` to `X{ac,bd}`, which is only sound when the resulting
/// intervals are contiguous. Here they are not — two iterations of `(?:ab){2}`
/// give 2 or 4 repetitions of `ab`, never 3 — so an unguarded merge produces a
/// matcher that accepts `ababab`, which the original rejects.
///
/// `(?:z|cc)c+_` is the second, and it earned its place the hard way: it
/// returned *no match* on `"ccc_"`, where every other engine matches, and no run
/// of this fuzzer ever found it. The reverse inner-literal prefilter walks the
/// prefix backward while the tree it walks was reduced forward, so `c+` was
/// atomic against the wrong neighbour and would not hand a `c` back to `z|cc`.
/// Reaching it by sampling needs an alternation, an unbounded loop over a
/// character the alternation itself can end with, and a literal tail, all in one
/// pattern — and then a haystack that ends in that literal. The corpus supplies
/// `"ccc_"` for the second half; this supplies the first.
///
/// Drawing no numbers from the RNG keeps this mechanism orthogonal to the
/// generated pool: adding or removing a fixed pattern leaves every generated
/// pattern for a given seed exactly as it was. (The pool did move when the
/// quantifier guard changed, since that alters what the generator draws — but it
/// is not this list that moved it.)
pub fn fixed_patterns(flavor: Flavor) -> &'static [&'static str] {
    // Both shapes are legal in every flavor, and the reduce oracle applies to
    // every pool, so there is no reason to restrict them to one of them.
    const COMMON: &[&str] = &["(?:(?:ab){2}){1,2}", "(?:z|cc)c+_"];

    // The reverse inner-literal prefilter's forward pre-check runs against a
    // freshly declared, all-unset capture array, so a suffix that reads capture
    // state is answered from state that does not exist yet: the backreference
    // fails outright, the candidate is pruned, and a position a real match
    // begins at is skipped. `detect_reverse_inner` therefore withholds the
    // pre-check when the suffix contains a backreference.
    //
    // Nothing generated reaches that side condition. The shape needs three
    // things at once -- a capturing prefix that is backward-safe and consumes at
    // least one character, an inner literal selective enough to be chosen as the
    // needle, and a backreference after it -- and `heuristic_parity` could not
    // fail in either direction until a pattern supplied all three. This is that
    // pattern; `ab_ca` in the sweep's haystack corpus is the input that
    // separates the two compilations.
    const BACKREF: &[&str] = &["(?:(?:ab){2}){1,2}", "(?:z|cc)c+_", r"(a)b+_c\1"];

    if flavor.has_backtracking() {
        BACKREF
    } else {
        COMMON
    }
}

/// The pattern stream for one flavor's pool.
///
/// Seed and index must not be interchangeable. Keying each pattern on
/// `seed + index` made two nearby seeds share nearly their whole pool — with a
/// pool of 120, `SEED=7` differed from `SEED=1` in six patterns — so bumping the
/// seed a little and finding nothing proved nothing. Each flavor instead gets
/// one stream, seeded by mixing the seed with the flavor's salt, and its pool is
/// the first `n` patterns drawn from it in sequence.
///
/// Drawing in sequence also makes `REGEXITY_FUZZ_PATTERNS` a superset by
/// construction: raising it extends the pool rather than shifting it, so a
/// failure found in a deep sweep is still at the same index in a shallow one.
#[must_use]
pub fn pool_stream(seed: u64, flavor: Flavor) -> Rng {
    pool_stream_nth(seed, flavor, 0)
}

/// The `index`-th independent stream for a flavor.
///
/// A flavor needs more than one stream when two pools are built to the same
/// construct set for different reasons: `DotNet` feeds both the right-to-left
/// pool and the forward pool the .NET oracle checks, and calling
/// [`pool_stream`] twice would hand them the same patterns.
///
/// Index `0` is [`pool_stream`] exactly, so every pool that already exists stays
/// byte-identical for a given seed.
#[must_use]
pub fn pool_stream_nth(seed: u64, flavor: Flavor, index: u64) -> Rng {
    // SplitMix64's finalizer: avalanches the low bits, so seeds one apart are
    // uncorrelated. Plain addition is what this replaces.
    let mut z = seed
        .wrapping_add(flavor.salt().wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(index.wrapping_mul(0xD1B5_4A32_D192_ED03))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    Rng::new(z ^ (z >> 31))
}

/// Build-time-selectable matcher options. Kept in sync between `build.rs` and the
/// harness by re-deriving from the same seed.
#[derive(Clone, Copy, Debug)]
pub struct FOpts {
    /// Match over `&[u8]` rather than `&str`.
    ///
    /// Byte mode is not an independent axis: it is incompatible with Unicode
    /// mode, so `sample` never sets it and the byte pool turns it on explicitly
    /// (clearing `unicode` as it does). It lives here so a `Case` records the
    /// mode it was compiled in.
    pub bytes: bool,
    pub unicode: bool,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub swap_greed: bool,
}

impl FOpts {
    pub fn sample(rng: &mut Rng) -> Self {
        Self {
            bytes: false,
            // Non-Unicode mode rejects `\p{..}`, so keep it rare rather than
            // discarding a large share of generated patterns.
            unicode: !rng.chance(15),
            case_insensitive: rng.chance(35),
            multi_line: rng.chance(25),
            dot_matches_new_line: rng.chance(25),
            swap_greed: rng.chance(15),
        }
    }

    /// Options for a [`fixed_patterns`] entry: every axis off, so the pattern is
    /// compiled in the plainest configuration and its behaviour is pinned by the
    /// pattern alone rather than by an option interaction.
    pub fn fixed() -> Self {
        Self {
            bytes: false,
            unicode: true,
            case_insensitive: false,
            multi_line: false,
            dot_matches_new_line: false,
            swap_greed: false,
        }
    }
}
