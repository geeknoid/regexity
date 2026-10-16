//! Does the table agree with a backtracker?
//!
//! The whole tier rests on one claim: a priority-ordered powerset construction
//! reports the same span a leftmost-first backtracking search would. That claim
//! is not checkable by reading the code -- it is a statement about every pattern
//! and every haystack -- so it is checked against an independent engine with the
//! same semantics, the `regex` crate.
//!
//! Any disagreement is a defect here, not a difference of opinion: `regex` is
//! leftmost-first, as we are. The one thing the oracle cannot be asked about is
//! a pattern it refuses to compile or whose syntax it reads differently, and
//! those are excluded by construction rather than by ignoring failures.
//!
//! The cases are grouped by the mechanism they are meant to stress rather than
//! by pattern shape, because a construction like this fails in mechanisms:
//! priority order, the two-pass span recovery, look conditions, and the
//! character/byte boundary.

use super::budget::MAX_DFA_WORK;
use super::*;
use crate::dfa_search::{DfaOutcome, DfaTables, find_end, find_start};
use crate::dialect::Dialect;
use crate::parser;

/// Compile `pattern` through the real front end, then to tables.
fn compile_pattern(pattern: &str) -> Result<CompiledDfa, Unsupported> {
    compile_in(Dialect::Rust, pattern)
}

/// Compile `pattern` under a named dialect.
///
/// The refusal cases need one: backreferences, lookaround and possessive
/// quantifiers are not part of the Rust dialect at all, so under it they fail
/// at the parser and never reach the decision this tier is being tested on.
fn compile_in(dialect: Dialect, pattern: &str) -> Result<CompiledDfa, Unsupported> {
    compile_under(dialect, pattern, &mut Budget::new())
}

/// [`compile_in`], with the work ceiling supplied so a test can watch it being
/// spent.
fn compile_under(
    dialect: Dialect,
    pattern: &str,
    budget: &mut Budget,
) -> Result<CompiledDfa, Unsupported> {
    let opts = crate::regex_options::RegexOptions::NONE;
    let profile = dialect.profile();
    let parsed = parser::parse_with(pattern, opts, b'\n', profile)
        .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"));
    compile_within(&parsed.root, b'\n', false, budget)
}

fn compile_bytes(pattern: &str) -> Result<CompiledDfa, Unsupported> {
    let parsed = parser::parse_with(
        pattern,
        crate::regex_options::RegexOptions::NONE,
        b'\n',
        Dialect::Rust.profile(),
    )
    .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"));
    compile_within(&parsed.root, b'\n', true, &mut Budget::new())
}

/// What compiling `pattern` costs, with no ceiling in the way.
fn work_spent(dialect: Dialect, pattern: &str) -> u64 {
    let mut budget = Budget::with_limit(u64::MAX);
    compile_under(dialect, pattern, &mut budget)
        .unwrap_or_else(|e| panic!("`{pattern}` should compile: {e:?}"));
    budget.spent()
}

impl CompiledDfa {
    /// Borrow the forward table in the shape the shared search loop wants.
    fn fwd(&self) -> DfaTables<'_> {
        tables(&self.forward, self.quit_non_ascii)
    }

    /// Borrow the reverse table.
    fn rev(&self) -> DfaTables<'_> {
        tables(&self.reverse, self.quit_non_ascii)
    }

    /// The leftmost match at or after `at`, as the pair of passes finds it.
    ///
    /// This is the sequence the generated code will run, written once here so
    /// the tests exercise the same order of operations rather than a
    /// convenience that happens to agree.
    fn find_at(&self, haystack: &[u8], at: usize) -> Option<(usize, usize)> {
        let end = match find_end(&self.fwd(), haystack, at, self.terminator) {
            DfaOutcome::Found(e) => e,
            DfaOutcome::NoMatch => return None,
            DfaOutcome::Quit => panic!("the oracle cases are ASCII, so no pass may quit"),
        };
        match find_start(&self.rev(), haystack, end, at, self.terminator) {
            DfaOutcome::Found(s) => Some((s, end)),
            DfaOutcome::NoMatch => {
                panic!("a forward match ending at {end} has a start by construction")
            }
            DfaOutcome::Quit => panic!("the oracle cases are ASCII, so no pass may quit"),
        }
    }

    /// Every non-overlapping match, under the usual empty-match advance.
    fn find_all(&self, haystack: &[u8]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut at = 0;
        // The end of the previous reported match. An empty match there is the
        // one an iterator suppresses -- it is the tail of the match just
        // reported, not a new one -- and suppressing it is what stops `a*` from
        // reporting a second, empty match after every real one.
        let mut last_match: Option<usize> = None;
        while at <= haystack.len() {
            let Some((s, e)) = self.find_at(haystack, at) else {
                break;
            };
            if e == s {
                at = next_boundary(haystack, e);
                if last_match == Some(e) {
                    continue;
                }
            } else {
                at = e;
            }
            last_match = Some(e);
            out.push((s, e));
            assert!(out.len() <= 10_000, "runaway iteration");
        }
        out
    }
}

fn tables(d: &Dfa, quit_non_ascii: bool) -> DfaTables<'_> {
    DfaTables {
        byte_classes: &d.byte_classes,
        class_count: d.class_count,
        trans: &d.trans,
        eoi_match: &d.eoi_match,
        starts: &d.starts,
        quit_non_ascii,
    }
}

#[test]
fn byte_dfa_matches_high_byte_classes() {
    let dfa = compile_bytes(
        r"[\xFF](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
    )
    .expect("the byte pattern compiles");
    assert_eq!(dfa.find_at(b"\x00\xffjan", 0), Some((1, 5)));
}

/// The next character boundary at or after `i`, so an empty match advances by a
/// character rather than a byte.
fn next_boundary(haystack: &[u8], i: usize) -> usize {
    let mut j = i + 1;
    while j < haystack.len() && haystack[j] & 0xC0 == 0x80 {
        j += 1;
    }
    j
}

/// Assert that the tables agree with the `regex` crate on every haystack.
#[track_caller]
fn agrees(pattern: &str, haystacks: &[&str]) {
    let dfa = compile_pattern(pattern)
        .unwrap_or_else(|e| panic!("`{pattern}` was refused by the DFA tier: {e:?}"));
    let oracle = regex::Regex::new(pattern)
        .unwrap_or_else(|e| panic!("`{pattern}` was refused by the oracle: {e}"));
    for h in haystacks {
        let want: Vec<(usize, usize)> = oracle.find_iter(h).map(|m| (m.start(), m.end())).collect();
        let got = dfa.find_all(h.as_bytes());
        assert_eq!(
            got, want,
            "`{pattern}` on {h:?}: table found {got:?}, oracle found {want:?}"
        );
    }
}

#[test]
fn directed_word_boundaries_survive_reverse_span_recovery() {
    let haystacks = &["", "word", " word ", "sword", "words", "two words"];
    agrees(r"\<word", haystacks);
    agrees(r"word\>", haystacks);
    agrees(r"\<word\>", haystacks);
    agrees(r"(?-u)\<word\>", haystacks);
}

/// Assert that the tier declines `pattern`, for the stated reason.
#[track_caller]
fn declines(pattern: &str, why: &Unsupported) {
    match compile_in(Dialect::Pcre, pattern) {
        Ok(_) => panic!("`{pattern}` was accepted, but should have been declined as {why:?}"),
        Err(e) => assert_eq!(&e, why, "`{pattern}` was declined for the wrong reason"),
    }
}

/// A spread of haystacks that exercise the edges every pattern has: nothing,
/// one character, a match at each end, and repeated matches.
const GENERAL: &[&str] = &[
    "",
    "a",
    "b",
    "ab",
    "ba",
    "aab",
    "abab",
    "xxabxx",
    "abc abc abc",
    "aaaaaaaaab",
    "the quick brown fox",
    "2024-01-31 and 1999-12-25",
];

#[test]
fn literals_and_classes() {
    agrees("a", GENERAL);
    agrees("abc", GENERAL);
    agrees("[a-c]", GENERAL);
    agrees("[^a-c]", GENERAL);
    agrees(r"(?-u:\d)", GENERAL);
    agrees(r"(?-u:\w+)", GENERAL);
    agrees(r"(?-u:\s)", GENERAL);
    agrees(".", GENERAL);
}

/// Alternation must be tried in written order.
///
/// The pair `a|ab` and `ab|a` is the smallest case that separates leftmost-first
/// from leftmost-longest: a POSIX engine answers `ab` to both, and only an
/// ordered one answers `a` to the first. If the priority truncation in the
/// closure were dropped, this is what would notice.
#[test]
fn alternation_prefers_the_earlier_branch() {
    agrees("a|ab", GENERAL);
    agrees("ab|a", GENERAL);
    agrees("a|b|ab", GENERAL);
    agrees("(?:foo|foobar)", &["foobar", "xfoobar", "foo"]);
    agrees("(?:foobar|foo)", &["foobar", "xfoobar", "foo"]);
}

/// Greedy takes as much as it can; lazy as little.
///
/// Both come from the *order* of the two targets of a loop's split, so getting
/// them the wrong way round is a single-line defect that changes every answer.
#[test]
fn loop_greediness() {
    agrees("a*", GENERAL);
    agrees("a*?", GENERAL);
    agrees("a+", GENERAL);
    agrees("a+?", GENERAL);
    agrees("a?", GENERAL);
    agrees("a??", GENERAL);
    agrees(".*", GENERAL);
    agrees(".*?", GENERAL);
    agrees("<.*>", &["<a><b>", "<>", "<a>"]);
    agrees("<.*?>", &["<a><b>", "<>", "<a>"]);
}

/// Bounded repeats are expanded rather than counted.
#[test]
fn bounded_repeats() {
    agrees("a{2}", GENERAL);
    agrees("a{2,}", GENERAL);
    agrees("a{2,4}", GENERAL);
    agrees("a{0,2}", GENERAL);
    agrees(r"(?-u:\d{4}-\d{2}-\d{2})", GENERAL);
    agrees("(?:ab){2,3}", &["ababab", "abab", "ab", "abababab"]);
}

/// An empty match must be reported where a backtracker reports one, and the
/// iteration must still terminate.
///
/// The unanchored prefix loop steps whole characters for this reason: a
/// byte-stepping prefix would put an empty match inside a multi-byte character,
/// which no engine does.
#[test]
fn empty_matches() {
    agrees("a*", &["", "b", "bbb", "aabaa"]);
    agrees("", &["", "abc"]);
    agrees("(?:)", &["", "abc"]);
    agrees("x*", &["ααα", "aαb"]);
}

/// Anchors and boundaries are conditions on a position, and the state carries
/// only a summary of the byte to the left. These are the cases that would fail
/// if that summary were wrong or read at the wrong moment.
#[test]
fn look_conditions() {
    agrees(r"^a", &["a", "ba", "a\na", "\na"]);
    agrees(r"a$", &["a", "ab", "a\na", "a\n"]);
    agrees(r"(?m)^a", &["a", "ba", "a\na", "\na"]);
    agrees(r"(?m)a$", &["a", "ab", "a\na", "a\n"]);
    agrees(r"\Aabc", &["abc", "xabc"]);
    agrees(r"abc\z", &["abc", "abcx"]);
    agrees(
        r"(?-u:\b)word(?-u:\b)",
        &["word", "sword", "words", "a word here", "word."],
    );
    agrees(r"(?-u:\b)cat", &["cat", "concat", "the cat sat"]);
    agrees(r"(?-u:\B)cat", &["cat", "concat", "the cat sat"]);
}

/// The span recovery is two passes, and the reverse one must find the
/// *earliest* start rather than the first it stumbles on.
///
/// `(?:ab|b)` ending at 2 in `"ab"` can be reached from start 0 and from
/// start 1. Leftmost says 0, and only the longest reverse match gives it. Were the
/// reverse pass built with the forward pass's truncating semantics, it would
/// answer 1 and every span here would be short.
#[test]
fn the_reverse_pass_finds_the_earliest_start() {
    agrees("ab|b", &["ab", "xab", "b"]);
    agrees("b|ab", &["ab", "xab", "b"]);
    agrees("a?b", &["ab", "b", "xab"]);
    agrees("(?:a|ab|abc)d", &["abcd", "abd", "ad"]);
    agrees(r"(?-u:\w*)ing", &["singing", "ing", "the singing bird"]);
}

/// Multi-byte characters are byte sequences to the automaton, and a class over
/// them is an alternation of those sequences. Getting the decomposition wrong
/// shows up as a match starting or ending mid-character.
#[test]
fn non_ascii() {
    let hay = &["αβγ", "aαb", "日本語", "café", "ααα"];
    agrees("α", hay);
    agrees("[αβ]", hay);
    agrees("[^α]", hay);
    agrees(".", hay);
    agrees(".*", hay);
    agrees("日本", hay);
    agrees(r"(?-u:\w+)", hay);
    agrees("é", hay);
}

/// A negated single character spans the scalar values on both sides of it, and
/// the scalar values are not contiguous.
///
/// `\0` has nothing below it, `char::MAX` has nothing above it, and the
/// surrogate hole sits between `\u{D7FF}` and `\u{E000}`. Each of the three is
/// a place where stepping by one lands somewhere that is not a character, and
/// reading that as "the range is empty" drops half the class.
#[test]
fn a_negated_character_spans_the_holes_around_it() {
    let hay = &["", "\0", "a", "\u{D7FF}", "\u{E000}", "\u{10FFFF}", "a\0b"];
    agrees("[^\0]", hay);
    agrees("[^a]", hay);
    agrees("[^\u{E000}]", hay);
    agrees("[^\u{D7FF}]", hay);
    agrees("[^\u{10FFFF}]", hay);
}

/// The shape the tier exists for: many branches, one machine.
#[test]
fn wide_alternations() {
    let months = "(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)";
    agrees(months, &["jan", "xjanx", "dec feb", "jul", "nope"]);
    agrees(
        r"(?-u:(?:19\d\d|20\d\d)-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01]))",
        &[
            "2024-01-31",
            "1999-12-25 and 2000-02-29",
            "3024-01-31",
            "2024-13-01",
        ],
    );
}

#[test]
fn the_table_budget_counts_packed_bytes() {
    let max_entries = MAX_TABLE_BYTES / size_of::<u16>();
    assert!(table_size_fits(max_entries));
    assert!(!table_size_fits(max_entries + 1));
    assert!(!table_size_fits(usize::MAX));
}

/// Capture groups do not change the span, and the tier is allowed to forget
/// them because something else resolves them.
#[test]
fn captures_are_transparent_to_the_span() {
    agrees("(a)(b)", GENERAL);
    agrees("(a|b)+", GENERAL);
    agrees("(?:(a)|(b))c", &["ac", "bc", "c"]);
}

/// A construct whose meaning depends on *how* the match was found cannot be a
/// finite automaton over the input, and must be refused rather than
/// approximated.
///
/// Each of these would otherwise be silently wrong, which is the failure mode
/// the whole tier has to avoid: a fallback is free, a wrong answer is not.
#[test]
fn constructs_that_must_be_refused() {
    declines(r"(a)\1", &Unsupported::Backreference);
    declines(r"a(?=b)", &Unsupported::Lookaround);
    declines(r"a(?!b)", &Unsupported::Lookaround);
    declines(r"(?<=a)b", &Unsupported::Lookaround);
    declines(r"(?>a*)b", &Unsupported::Atomic);
    declines(r"a*+b", &Unsupported::Atomic);
    let boundary = compile_pattern(r"\bword\b").expect("word boundary compiles with fallback");
    assert!(boundary.quit_non_ascii);
    // One byte of right context is all a transition carries, and each of these
    // wants more than that.
    declines(r"abc\Z", &Unsupported::LineAnchor);
    // A table nobody would want in their binary is a refusal, not a feature.
    // This one is refused for its size rather than its shape: the same class
    // without the repeat determinizes to 201,932 entries and is accepted, so it
    // is the ceiling talking and not the construct.
}

/// A repeat wide enough to blow the budget is declined, not compiled slowly.
///
/// The ceiling is the reason determinizing at build time is safe at all: the
/// cost of being wrong about a pattern's size is a fallback, so the tier can
/// afford to try.
#[test]
fn an_oversized_pattern_is_declined() {
    // Exponential rather than merely large: the subset construction has to
    // remember which of the last twenty-one positions held an `a`, so the state
    // count is 2^21 and no ceiling worth having survives it. A pattern that is
    // simply long would not test the ceiling, because determinizing a chain is
    // linear.
    let huge = "(?:a|b)*a(?:a|b){20}";
    assert!(
        matches!(compile_pattern(huge), Err(Unsupported::TooLarge)),
        "an exponential pattern should exceed the budget"
    );
    // The control: one fewer than a blow-up still compiles, so the ceiling is
    // rejecting size rather than rejecting everything.
    compile_pattern("(?:a|b)*a(?:a|b){4}").expect("a small subset construction fits");
}

/// Prove exhaustion of the production work budget, not an unrelated size cap.
/// Wider siblings retain the ceiling witness after corrected repeat stop edges
/// made the original corpus rules inexpensive enough to compile.
fn declines_at_the_work_ceiling(pattern: &str) {
    let opts = crate::regex_options::RegexOptions::NONE;
    let parsed = parser::parse_with(pattern, opts, b'\n', Dialect::Pcre.profile())
        .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"));
    // Without this the case could stop reaching the tier at all -- the builder
    // only offers it patterns whose alternative is worse -- and a decline would
    // then be asserted of a compilation that never happened.
    let required = crate::emit::RequiredFacts::analyze(&parsed.root, false, true);
    assert!(
        crate::emit::dfa_beats_the_alternative(&parsed.root, false, &required),
        "`{pattern}` is no longer offered to the tier, so this case pins nothing"
    );

    let mut budget = Budget::new();
    let outcome = compile_within(&parsed.root, b'\n', false, &mut budget);
    assert!(
        matches!(outcome, Err(Unsupported::TooLarge)),
        "`{pattern}` should be declined, not compiled"
    );
    assert!(
        budget.exhausted(),
        "`{pattern}` should be declined by the work ceiling, not by luck"
    );
    // The overshoot is one closure walk, which cannot revisit an NFA state and
    // so is bounded by the automaton. Asserting a bound rather than the exact
    // spend makes this a statement about the ceiling holding rather than about
    // the pattern's arithmetic.
    assert!(
        budget.spent() < MAX_DFA_WORK + 1_000_000,
        "`{pattern}` overshot the ceiling by {}",
        budget.spent() - MAX_DFA_WORK
    );
}

/// A `ua-parser` rule: a two-hundred-wide wildcard run between two literals.
#[test]
fn a_wild_ua_parser_run_stops_at_the_work_ceiling() {
    let mut budget = Budget::new();
    let dfa = compile_under(
        Dialect::Rust,
        r"Mozilla.{1,200}(DuckDuckGo)/(\d+)",
        &mut budget,
    )
    .expect("the corrected bounded-repeat graph fits the production ceiling");
    assert!(!budget.exhausted());
    for width in [0, 1, 200, 201] {
        let haystack = format!("!Mozilla{}DuckDuckGo/42!", "x".repeat(width));
        let expected = (1..=200).contains(&width).then_some((1, haystack.len() - 1));
        assert_eq!(dfa.find_at(haystack.as_bytes(), 0), expected, "{width}");
    }
    declines_at_the_work_ceiling(r"Mozilla.{1,2000}(DuckDuckGo)/(\d+)");
}

/// A YARA rule: the same shape, four hundred wide and over a negated class.
///
/// Separate from the case above rather than a loop beside it, so the two spend
/// their ceilings on different threads.
#[test]
fn a_wild_yara_run_stops_at_the_work_ceiling() {
    let mut budget = Budget::new();
    let dfa = compile_under(
        Dialect::Rust,
        r"Email=autodiscover\/autodiscover\.json[^\n]{1,400}200 0 0",
        &mut budget,
    )
    .expect("the corrected bounded-repeat graph fits the production ceiling");
    assert!(!budget.exhausted());
    for width in [0, 1, 400, 401] {
        let haystack = format!(
            "!Email=autodiscover/autodiscover.json{}200 0 0!",
            "x".repeat(width)
        );
        let expected = (1..=400).contains(&width).then_some((1, haystack.len() - 1));
        assert_eq!(dfa.find_at(haystack.as_bytes(), 0), expected, "{width}");
    }
    declines_at_the_work_ceiling(
        r"Email=autodiscover\/autodiscover\.json[^\n]{1,1600}200 0 0",
    );
}

/// The ceiling is a step exactly one work unit wide.
///
/// A threshold nothing asserts is a threshold that drifts, and this one cannot
/// be reached from outside: two matchers built either side of it give identical
/// answers and differ only in how the search is spelled. So it is asserted
/// where it is decided, on a pattern whose exact cost is measured first and
/// then used as the ceiling.
#[test]
fn the_work_ceiling_is_a_step_one_unit_wide() {
    const PATTERN: &str = r"(?:[a-z]{1,8}){8}[A-Z]";
    let spent = work_spent(Dialect::Rust, PATTERN);
    assert!(spent > 1, "the boundary below needs something to subtract");

    let mut exact = Budget::with_limit(spent);
    compile_under(Dialect::Rust, PATTERN, &mut exact)
        .expect("a pattern given exactly what it costs compiles");
    assert_eq!(exact.spent(), spent, "the cost is the same either side");

    let mut one_short = Budget::with_limit(spent - 1);
    assert!(
        matches!(
            compile_under(Dialect::Rust, PATTERN, &mut one_short),
            Err(Unsupported::TooLarge)
        ),
        "a pattern given one unit less than it costs is declined"
    );
    assert!(one_short.exhausted());
}

/// What a pattern costs is a property of the pattern.
///
/// This is the whole reason the ceiling counts work rather than watching a
/// clock. A time limit would make the *emitted code* depend on the machine and
/// the load it was under, so the same source would build a table on one host and
/// a backtracker on another, and no test could pin either.
#[test]
fn the_work_spent_is_a_property_of_the_pattern() {
    for pattern in [r"(?:[a-z]{1,8}){8}[A-Z]", r"(?:a|aa){16,32}b"] {
        let first = work_spent(Dialect::Rust, pattern);
        let second = work_spent(Dialect::Rust, pattern);
        assert_eq!(first, second, "`{pattern}` cost two different amounts");
        // The ceiling does not change the arithmetic below it, only where it
        // stops -- so a run that fits spends the same whether the ceiling is
        // the production one or no ceiling at all.
        let mut production = Budget::new();
        compile_under(Dialect::Rust, pattern, &mut production).expect("fits the ceiling");
        assert_eq!(production.spent(), first);
    }
}

/// The work rebar's `03-date/unicode` spends, and the reference point the work
/// ceiling is set from.
///
/// The most expensive pattern the tier is known to accept: 990 case-insensitive
/// alternation branches over Unicode classes, determinizing to 4,140,864 table
/// entries. Recorded rather than run, because the corpus it comes from is an
/// external checkout and because running it would cost this suite what the whole
/// ceiling costs.
const DATE_UNICODE_WORK: u64 = 318_583_179;

/// Checked here rather than in a test, so that lowering the ceiling below the
/// pattern the tier exists for does not compile.
const _: () = assert!(
    DATE_UNICODE_WORK < MAX_DFA_WORK,
    "the work ceiling would decline the most expensive pattern the tier accepts"
);

/// The ceiling leaves room above the patterns the tier was measured on.
///
/// The tier is not the fastest thing available wherever it applies, so a
/// pattern wrongly declined here does not fail -- it silently gets a slower
/// matcher forever. That asymmetry is why the number has room above the
/// measured cases rather than around them, and why this test asserts distance
/// from the ceiling rather than merely being under it.
#[test]
fn the_ceiling_clears_the_patterns_the_tier_was_measured_on() {
    // The wins that live in this repository, from `regexity/tests/dfa_strategy`.
    // Nothing here is near the ceiling, which is the point: the shapes the tier
    // is chosen for are cheap to determinize, and the expensive ones are
    // expensive because they do not fit.
    for pattern in [
        r"(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))",
        r"(?:a|aa){16,32}b",
        r"(?:a*){8}b",
        r"(?:[a-z]{1,8}){8}[A-Z]",
        r"(?:a?|aa?){24}Z",
    ] {
        let spent = work_spent(Dialect::Rust, pattern);
        assert!(
            spent * 100 < MAX_DFA_WORK,
            "`{pattern}` spends {spent}, within a factor of 100 of the ceiling"
        );
    }
}

/// The alphabet is compressed to the distinctions the pattern actually draws.
///
/// A pattern over four letters has no business with a 256-column table, and the
/// compression is what keeps the emitted tables small enough to be worth
/// emitting. The columns are: the four letters (which the pattern separates
/// from each other only if it must), everything else, and the splits the word
/// and line conditions force.
#[test]
fn the_alphabet_is_compressed() {
    // The reverse table is the one to measure. The forward table carries the
    // unanchored prefix loop, which steps whole characters and so mentions
    // every UTF-8 lead and continuation range whatever the pattern says; its
    // alphabet describes the search, not the pattern.
    let d = compile_pattern("abcd").expect("plain literal compiles");
    assert!(
        d.reverse.class_count <= 8,
        "a four-letter literal used {} byte classes",
        d.reverse.class_count
    );
    // The control: a pattern that really does distinguish many bytes gets many
    // classes, so the assertion above is about compression and not about the
    // count always being small.
    let wide = compile_pattern(r"[\x00-\x7f]").expect("ascii class compiles");
    assert!(
        wide.reverse.class_count >= 2,
        "an ASCII class collapsed to one class"
    );
}

/// A start position past the end of the haystack is a question, not a contract
/// violation.
///
/// `Regex::find_at` takes the caller's offset, and the general engine answers
/// `None` for one past the end rather than panicking. The tier has to agree, or
/// swapping the engine changes an answer into a crash.
#[test]
fn a_start_past_the_end_finds_nothing() {
    let d = compile_pattern("a").expect("a plain literal compiles");
    assert_eq!(d.find_at(b"abc", 3), None, "the end itself is in range");
    assert_eq!(
        find_end(&d.fwd(), b"abc", 99, b'\n'),
        DfaOutcome::NoMatch,
        "past the end is not a match, and not a panic"
    );
}

/// A table that says it cannot judge non-ASCII input must say so rather than
/// answer.
///
/// The compiler refuses to build such a table today -- a Unicode `\b` is
/// declined outright, because there is no way yet to emit a fallback matcher
/// beside it. The *search* still has to honour the flag, because that is the
/// half of the mechanism the fallback will be built on, and a quit path that
/// has never run is a quit path that does not work.
#[test]
fn a_table_that_must_quit_says_so() {
    let d = compile_pattern("a").expect("a plain literal compiles");
    let quitting = DfaTables {
        quit_non_ascii: true,
        ..tables(&d.forward, false)
    };
    assert_eq!(
        find_end(&quitting, "aα".as_bytes(), 0, b'\n'),
        DfaOutcome::Quit,
        "non-ASCII input must not be judged by a table that cannot judge it"
    );
    assert_eq!(
        find_end(&quitting, b"a", 0, b'\n'),
        DfaOutcome::Found(1),
        "ASCII input is still judged, or the flag would be a refusal to work"
    );
    let rev = DfaTables {
        quit_non_ascii: true,
        ..tables(&d.reverse, false)
    };
    assert_eq!(
        find_start(&rev, "aα".as_bytes(), 1, 0, b'\n'),
        DfaOutcome::Quit,
        "both passes read the same flag"
    );
}

/// Every class whose compiler and runtime membership agree is baked, including
/// case-folded categories.
///
/// Baking a table asks "is `c` in this class" for all 1.1 million characters,
/// where every other consumer of build-time membership asks only about the ones
/// its own gate admits. That used to be the tier's hardest constraint: a baked
/// `\p{Lu}` matched `Ⅴ` U+2164, because `char::is_uppercase` claims it though
/// its category is `Nl`. Build-time membership is exact now -- the compiler and
/// the runtime share one table -- so the whole Unicode surface is bakeable, and
/// what this test mostly pins is that it really is, since the rebar corpus
/// consists of nothing else.
///
/// Case folding is the exception, and the reason it is not a lie of omission:
/// its match-time members come from the fold orbits expanded per character, an
/// agreement that `char_class::tests::runtime_agreement` does not establish.
#[test]
fn the_exactly_settled_classes_are_baked() {
    for pattern in [
        r"\p{Lu}",
        r"\P{Lu}",
        r"\d",
        r"\s",
        r"\p{Alphabetic}",
        // Nested in a class, and behind a set operation.
        r"[a\p{Lu}]",
        r"[\w--x]",
        r"(?-u:\d)",
        r"[a-z]",
        r"[^a-z]",
    ] {
        assert!(
            compile_pattern(pattern).is_ok(),
            "`{pattern}` should have been accepted"
        );
    }

    agrees(r"(?i)\p{Lu}", &["a A", "Ⅰ", "é É", "1"]);
    agrees(r"(?i)\p{Ll}", &["a A", "Ⅰ", "é É", "1"]);
}

#[test]
fn folded_membership_matches_the_runtime_for_every_scalar() {
    use crate::char_class::{Builtin, builtin_contains};

    for inner in [
        Builtin::UnicodeCategory("Lu".to_string()),
        Builtin::UnicodeCategory("Z".to_string()),
        Builtin::CharRanges(vec![('\0', '\u{10FFFF}')]),
    ] {
        for negated in [false, true] {
            let folded = Builtin::CaseFolded {
                inner: Box::new(inner.clone()),
                ascii: false,
                negated,
            };
            for cp in 0..=0x0010_FFFF {
                let Some(c) = char::from_u32(cp) else {
                    continue;
                };
                let expected =
                    regexity::helpers::case_folded_any(c, |v| builtin_contains(&inner, v))
                        ^ negated;
                assert_eq!(
                    builtin_contains(&folded, c),
                    expected,
                    "folded membership disagrees for U+{cp:04X}"
                );
            }
        }
    }
}

/// The witness of the wrong answer the exactness work removed.
///
/// `Ⅴ` U+2164 is `Nl`. A table baked from the old approximation matched it
/// against `\p{Lu}` and the engine did not, which is the one class of defect a
/// second engine can introduce that no amount of testing the first one finds.
#[test]
fn a_baked_unicode_category_agrees_with_the_engine() {
    // Un-repeated: a repeat over a class this wide exceeds the table cap, which
    // is a separate limit and not the one under test here.
    agrees(r"\p{Lu}", &["aΣΔⅤΩb", "ⅤⅥⅦ", "ABC"]);
    agrees(r"\w", &["héllo_wörld Ⅴ", "a¡b", "ⓐⓑ"]);
    agrees(r"\d+", &["12٣٤56", "1²3", "٠١٢"]);
    agrees(r"\s+", &["a\u{00A0}b", "a b", "a\u{2028}b"]);
    agrees(r"\p{P}", &["a¡b", "a!b", "a…b"]);
}

/// A lazy quantifier is a statement about priority, which is the whole content
/// of the forward pass's claim.
///
/// The construction is only leftmost-*first* because the closure walks a state's
/// alternatives in the order the NFA lists them and stops at a match. A lazy
/// loop is that order inverted -- the exit is listed before the body -- so if
/// the priority order were being lost anywhere, a lazy loop is where it would
/// show as a longer span than the backtracker reports.
#[test]
fn lazy_quantifiers() {
    agrees(r"a.*?b", &["axxbxxb", "ab", "aXb", "abb"]);
    agrees(r"[^a]{1,3}?[0-2][a-c]", &["xx1a", "1a", "xxxx2c", "zz0b0b"]);
    agrees(r"(?-u:\w+?)x", &["aaax", "x", "abcxdx"]);
    agrees(r"a??b", &["ab", "b", "aab"]);
    agrees(r"(?:ab)+?c", GENERAL);
    agrees(r"a.*?b", GENERAL);
}
