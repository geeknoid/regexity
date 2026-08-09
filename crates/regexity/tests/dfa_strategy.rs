#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! When a pattern is compiled to a DFA table instead of to the CPS engine.
//!
//! The tier is not the fastest thing available wherever it applies. It reads
//! every byte; a SIMD literal scan reads a sixteenth of them. So the choice is
//! not "use the DFA when it works" but "use the DFA where the alternative is to
//! attempt a match at every position", and that is a *threshold*, invisible in
//! every match result. Both halves of it are pinned here, because a threshold
//! nothing asserts is a threshold that drifts.
//!
//! What can go wrong divides in two:
//!
//! * the tier is offered a pattern it cannot answer for -- right to left, byte
//!   haystacks, `push` -- and answers anyway;
//! * the tier is chosen where a prefilter was already doing better, which costs
//!   speed silently, or declined where nothing was, which is the loss it exists
//!   to fix.

include!("support/strategy.rs");

use regexity::Regex;

/// The shape the tier exists for: an alternation wide enough that trying its
/// branches in order at every position is the whole cost of the search, with no
/// literal or narrow byte set to scan for first. Twenty branches is just over
/// the threshold; rebar's `03-date` has 990.
const WIDE: &str = r"(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))";

/// [`WIDE`] with a capture group, which makes the tier use its span-and-resolve
/// path.
const CAPTURED: &str = r"(?-u:([0-9])(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))";

regexity::regex!(BoundedAlt, r"(?:a|aa){16,32}b");
regexity::regex!(NullableRepeat, r"(?:a*){8}b");
regexity::regex!(AsciiRepeat, r"(?:[a-z]{1,8}){8}[A-Z]");
regexity::regex!(OptionalChain, r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b");
regexity::regex!(DenseLazySuffix, r"(?s:.*?)[A-Z][0-9]{8}");
regexity::regex!(UnicodePairRun, r"(?:\p{L}\p{N}){8}X");
regexity::regex!(UnicodeWordRuns, r"\b(?:\w{2}\W){2}\w{2}\b");
regexity::regex!(BoundedLazyAlt, r"(?s:.{0,256}?)(?:ERROR|WARNING):[0-9]{8}");
regexity::regex!(ColonHexFast, r"(?:[A-F0-9]{2}:){15}[A-F0-9]{2}");
regexity::regex!(DomainFast, r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z");
regexity::regex!(NullableGuarded, r"(?:a?|aa?){24}Z");
regexity::regex!(EscapedGuarded, r#""(?:[^"\\\r\n]|\\.){32,128}"X"#);
regexity::regex!(MultilineFast, r"(?m)^(?:[A-Z]{3}\d{4},){7}[A-Z]{3}\d{4}$");
regexity::regex!(OptionalSeparatorsGuarded, r"\d{4}(?:[-/]?\d{2}){8}X");
regexity::regex!(SharedRareByte, r"(?-u)[0-9a]+(?:az[0-4]|za[5-9])");
regexity::regex!(
    SharedCaseInsensitiveStart,
    r"(?i)(?:^|[^a-z0-9])(?:a[0]|ab[1])"
);
regexity::regex!(UnicodeBoundaryFloor, r"(?-u)a?(?:a!|b[?])");

#[test]
fn reverse_inner_set_checks_every_literal_at_one_probe() {
    let pattern = r"(?-u)[0-9a]+(?:az[0-4]|za[5-9])";
    let haystack = "1aza5";
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        SharedRareByte.find(haystack).map(|m| (m.start(), m.end())),
        reference.find(haystack).map(|m| (m.start(), m.end()))
    );
}

#[test]
fn reverse_inner_set_fallback_preserves_co_starting_literals() {
    let pattern = r"(?i)(?:^|[^a-z0-9])(?:a[0]|ab[1])";
    let haystack = " ab1";
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        SharedCaseInsensitiveStart
            .find(haystack)
            .map(|m| (m.start(), m.end())),
        reference.find(haystack).map(|m| (m.start(), m.end()))
    );
}

#[test]
fn reverse_inner_set_skip_floor_is_a_character_boundary() {
    let pattern = r"(?-u)a?(?:a!|b[?])";
    let haystack = "€a!";
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        UnicodeBoundaryFloor
            .find(haystack)
            .map(|m| (m.start(), m.end())),
        reference.find(haystack).map(|m| (m.start(), m.end()))
    );
}

#[test]
fn exact_unicode_pair_runs_use_the_specialized_scanner() {
    assert_compiles_to(
        r"(?:\p{L}\p{N}){8}X",
        Dialect::Rust,
        SearchStrategy::UnicodePairRun,
    );

    let hay = "no Ж1Д²Ю3Я4Ф5Ц6Ч7Ш8X Ж1Д2Ю3Я4Ф5Ц6Ч7Ш8Y";
    let reference = regex::Regex::new(r"(?:\p{L}\p{N}){8}X").unwrap();
    let expected: Vec<_> = reference
        .find_iter(hay)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Vec<_> = UnicodePairRun
        .find_iter(hay)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn exact_unicode_word_runs_use_the_specialized_scanner() {
    assert_compiles_to(
        r"\b(?:\w{2}\W){2}\w{2}\b",
        Dialect::Rust,
        SearchStrategy::UnicodeWordRuns,
    );

    let hay = "!аб-вг?де abc-de?fg";
    let reference = regex::Regex::new(r"\b(?:\w{2}\W){2}\w{2}\b").unwrap();
    let expected: Vec<_> = reference
        .find_iter(hay)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Vec<_> = UnicodeWordRuns
        .find_iter(hay)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn second_wave_losses_keep_their_optimized_strategies() {
    assert_compiles_to(
        r"(?:\p{Greek}\p{N}){8}X",
        Dialect::Rust,
        SearchStrategy::ReverseInner { precheck: true },
    );
    assert_compiles_to(
        r"(?:[A-F0-9]{2}:){15}[A-F0-9]{2}",
        Dialect::Rust,
        SearchStrategy::ShiftAnd,
    );
    assert_compiles_to(
        r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z",
        Dialect::Rust,
        SearchStrategy::FirstSet,
    );
    assert_compiles_to(
        r"(?s:.{0,256}?)(?:ERROR|WARNING):[0-9]{8}",
        Dialect::Rust,
        SearchStrategy::LazyAnySuffix,
    );
}

#[test]
fn third_wave_losses_keep_their_optimized_strategies() {
    assert_compiles_to(r"(?:a?|aa?){24}Z", Dialect::Rust, SearchStrategy::Dfa);
    assert_compiles_to(
        r#""(?:[^"\\\r\n]|\\.){32,128}"X"#,
        Dialect::Rust,
        SearchStrategy::Literal,
    );
    assert_compiles_to(
        r"(?m)^(?:[A-Z]{3}\d{4},){7}[A-Z]{3}\d{4}$",
        Dialect::Rust,
        SearchStrategy::ShiftAnd,
    );
    assert_compiles_to(
        r"(?m)^[^\x00]{16}$",
        Dialect::Rust,
        SearchStrategy::LineStart,
    );
    assert_compiles_to(
        r"\d{4}(?:[-/]?\d{2}){8}X",
        Dialect::Rust,
        SearchStrategy::CharClassRun,
    );
}

#[test]
fn third_wave_fast_paths_preserve_spans() {
    fn check<R: Regex<str>>(pattern: &str, generated: &R, haystacks: &[&str]) {
        let reference = regex::Regex::new(pattern).unwrap();
        for &haystack in haystacks {
            let expected: Vec<_> = reference
                .find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect();
            let actual: Vec<_> = generated
                .find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(actual, expected, "{pattern} on {haystack:?}");
        }
    }

    check(
        r"(?:a?|aa?){24}Z",
        &NullableGuarded,
        &["", "aaaaaaaaY", "Z", "aaaaaaaaaaaaaaaaaaaaaaaaZ"],
    );
    check(
        r#""(?:[^"\\\r\n]|\\.){32,128}"X"#,
        &EscapedGuarded,
        &[
            r#""short"X"#,
            r#""abcdefghijklmnopqrstuvwxyz123456"X"#,
            r#"prefix "abcdefghijklmnopqrstuvwxyz\\12345"X suffix"#,
            r#""abcdefghijklmnopqrstuvwxyz123456"Y"#,
        ],
    );
    check(
        r"(?m)^(?:[A-Z]{3}\d{4},){7}[A-Z]{3}\d{4}$",
        &MultilineFast,
        &[
            "",
            "ABC1234,DEF5678,GHI9012,JKL3456,MNO7890,PQR1234,STU5678,VWX9012",
            "bad\nABC1234,DEF5678,GHI9012,JKL3456,MNO7890,PQR1234,STU5678,VWX9012\nbad",
            "ABC1234,DEF5678,GHI9012,JKL3456,MNO7890,PQR1234,STU5678,VWX901Y\n",
        ],
    );
    check(
        r"\d{4}(?:[-/]?\d{2}){8}X",
        &OptionalSeparatorsGuarded,
        &[
            "",
            "2024-08/220102030405060708X",
            "20240822010203040506X",
            "2024-08/220102030405060708Y",
        ],
    );
}

#[test]
fn second_wave_fast_paths_preserve_spans() {
    fn check<R: Regex<str>>(reference: &regex::Regex, generated: &R, haystack: &str) {
        let expected: Vec<_> = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        let actual: Vec<_> = generated
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "{haystack:?}");
    }

    let bounded = regex::Regex::new(r"(?s:.{0,256}?)(?:ERROR|WARNING):[0-9]{8}").unwrap();
    let long_failure = "x".repeat(300);
    for haystack in [
        "prefix ERROR:12345678 suffix",
        long_failure.as_str(),
        "WARNING:00000000 ERROR:12345678",
    ] {
        check(&bounded, &BoundedLazyAlt, haystack);
    }

    let colon = regex::Regex::new(r"(?:[A-F0-9]{2}:){15}[A-F0-9]{2}").unwrap();
    for haystack in [
        "01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF",
        "01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EG",
    ] {
        check(&colon, &ColonHexFast, haystack);
    }

    let domain = regex::Regex::new(r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z").unwrap();
    for haystack in [
        "https://one.two.three.four.example/Z",
        "one.two.three.four.example/Y",
    ] {
        check(&domain, &DomainFast, haystack);
    }
}

/// A pattern with no literal to scan for and many alternatives is what the tier
/// is for.
///
/// The leading `\d` narrows by a byte test, which still leaves most positions
/// to attempt, and on each of those the engine tries every branch. That is the
/// shape the table removes.
#[test]
fn a_class_led_alternation_takes_the_table() {
    assert_compiles_to(WIDE, Dialect::Rust, SearchStrategy::Dfa);
}

#[test]
fn byte_mode_uses_a_byte_oriented_table() {
    let got = RegexBuilder::new("Probe", WIDE.to_string())
        .bytes(true)
        .codegen_facts()
        .unwrap()
        .strategy;
    assert_eq!(got, SearchStrategy::Dfa);

    regexity::regex!(
        ByteDates,
        r"[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
        bytes
    );
    let hay = b"\xff 3jan 9zzz 7sun";
    let spans: Vec<_> = ByteDates
        .find_iter(hay)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, [(2, 6), (12, 16)]);

    regexity::regex!(
        HighByteDates,
        r"[\xFF](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
        bytes
    );
    assert_eq!(
        HighByteDates
            .find(b"\x00\xffjan")
            .map(|m| (m.start(), m.end())),
        Some((1, 5))
    );
}

/// A pattern with a literal prefix keeps its prefilter.
///
/// This is the control that makes the case above mean something. Both patterns
/// are equally *compilable* to a table; only one of them is better off as one.
#[test]
fn a_literal_led_pattern_keeps_its_prefilter() {
    let got = facts(r"foobar(?-u:\d+)", Dialect::Rust).strategy;
    assert_ne!(
        got,
        SearchStrategy::Dfa,
        "a pattern that can be found by scanning for `foobar` should be"
    );
}

/// A run of a single class keeps the scanner written for it.
///
/// This half of the threshold is the one an argument does not settle: a class
/// run narrows no better than a first-byte set, so the reasoning that selects
/// the table above applies here too. It is excluded because the run scanner was
/// measured and the table was not, and the exclusion is asserted so that
/// widening it is a deliberate act with a benchmark behind it.
#[test]
fn a_class_run_keeps_its_scanner() {
    let got = facts(r"[A-Za-z]{8,13}", Dialect::Rust).strategy;
    assert_ne!(got, SearchStrategy::Dfa);
}

/// The same shape, too narrow to pay for the table, keeps the engine.
///
/// This is the control for the width gate specifically. The two above are
/// controls for the prefilter half of the threshold, and a pattern that fails
/// both tells you nothing about which half is doing the work: this one differs
/// from `WIDE` in nothing but the number of branches.
#[test]
fn a_narrow_alternation_of_the_same_shape_does_not() {
    let got = facts(r"(?-u:[0-9](?:jan|feb|mar))", Dialect::Rust).strategy;
    assert_ne!(got, SearchStrategy::Dfa);
}

#[test]
fn bounded_partition_ambiguity_takes_the_table() {
    for pattern in [
        r"(?:a|aa){16,32}b",
        r"(?:a*){8}b",
        r"(?:[a-z]{1,8}){8}[A-Z]",
    ] {
        assert_compiles_to(pattern, Dialect::Rust, SearchStrategy::Dfa);
    }
}

#[test]
fn optional_chain_uses_a_linear_strategy() {
    assert_compiles_to(
        r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b",
        Dialect::Rust,
        SearchStrategy::ReverseInner { precheck: true },
    );
}

#[test]
fn dense_lazy_suffix_uses_one_pass_table_search() {
    assert_compiles_to(
        r"(?s:.*?)[A-Z][0-9]{8}",
        Dialect::Rust,
        SearchStrategy::LazyAnySuffix,
    );
}

#[test]
fn dense_lazy_suffix_matches_the_regex_crate() {
    let reference = regex::Regex::new(r"(?s:.*?)[A-Z][0-9]{8}").unwrap();
    for haystack in [
        "",
        "A12345678",
        "prefix A12345678 suffix",
        "A1234567 B87654321",
        "Жизнь\nB00000000",
        "lowercase-1234567 lowercase-7654321\n",
        "A12345678B87654321",
    ] {
        let ours: Vec<_> = DenseLazySuffix
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        let theirs: Vec<_> = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(ours, theirs, "on {haystack:?}");
        for from in haystack
            .char_indices()
            .map(|(i, _)| i)
            .chain([haystack.len()])
        {
            let ours = DenseLazySuffix
                .find_at(haystack, from)
                .map(|m| (m.start(), m.end()));
            let theirs = reference
                .find_at(haystack, from)
                .map(|m| (m.start(), m.end()));
            assert_eq!(ours, theirs, "from {from} on {haystack:?}");
        }
    }
}

#[test]
fn credential_alternation_uses_inner_literal_set() {
    assert_compiles_to(
        r"(?:^|[^A-Za-z0-9])(?:AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{40,60}|xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24}|AIza[0-9A-Za-z_-]{35}|sk_live_[0-9A-Za-z]{24}|SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43})",
        Dialect::Rust,
        SearchStrategy::ReverseInnerSet,
    );
}

#[test]
fn bounded_partition_tables_match_the_regex_crate() {
    macro_rules! compare {
        ($ours:expr, $pattern:literal, $haystack:expr) => {{
            let haystack = $haystack;
            let ours: Vec<_> = $ours
                .find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect();
            let theirs: Vec<_> = regex::Regex::new($pattern)
                .unwrap()
                .find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(
                ours,
                theirs,
                "{pattern:?} on {haystack:?}",
                pattern = $pattern
            );
        }};
    }

    for n in 0..=70 {
        for suffix in ["", "b", "c", "bb"] {
            let haystack = format!("x{}{}", "a".repeat(n), suffix);
            compare!(BoundedAlt, r"(?:a|aa){16,32}b", &haystack);
            compare!(NullableRepeat, r"(?:a*){8}b", &haystack);
            compare!(
                OptionalChain,
                r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b",
                &haystack
            );
        }
    }
    for haystack in [
        "",
        "A",
        "abcdefghZ",
        "xabcdefghZy",
        "abcdefgZ",
        "abcdefghijklmnopqrstuvwxyzA",
        "01234567abcdefghQ",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaZ",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaZ",
    ] {
        compare!(AsciiRepeat, r"(?:[a-z]{1,8}){8}[A-Z]", haystack);
    }
}

/// A literal buried inside a wide alternation still outranks the table.
///
/// The threshold has to mirror the order `emit_next_start` asks its questions
/// in, not the order they are cheapest to ask. `compute_start_opt` reports
/// `FirstSet` for this pattern -- no leading literal -- but the emitter never
/// gets that far, because `detect_reverse_inner` claims it first and searches
/// for `_zqx_` with `memmem`. A threshold that consulted only `compute_start_opt`
/// would take a pattern that already had a vectorized scan and hand it a table
/// that reads every byte.
#[test]
fn an_inner_literal_outranks_the_table() {
    let got = facts(
        r"(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))_zqx_",
        Dialect::Rust,
    )
    .strategy;
    assert_eq!(got, SearchStrategy::ReverseInner { precheck: true });
}

/// The tier answers with the same spans the engine would.
///
/// The strategy assertions above say which code runs; these say it is right.
/// Neither is sufficient alone -- a table that is never selected passes every
/// behavioural test in this file, and a table that is always selected passes
/// none of the strategy ones.
#[test]
fn the_table_finds_what_the_engine_would() {
    // Spelled out rather than `WIDE`, because the macro takes a literal.
    regexity::regex!(
        Dates,
        r"(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))"
    );
    let hay = "on 3jan and 12feb, but jan alone and 9zzz, plus 7sun";
    let spans: Vec<(usize, usize)> = Dates.find_iter(hay).map(|m| (m.start(), m.end())).collect();
    assert_eq!(spans, vec![(3, 7), (13, 17), (48, 52)]);

    // Leftmost-first, not longest: the table must prefer the earlier branch of
    // an alternation exactly as the engine does.
    regexity::regex!(Order, r"(?-u:a|ab)(?-u:[0-9]?)");
    assert_eq!(Order.find("ab").map(|m| m.end()), Some(1));
}

/// A start offset the caller chose is answered, not assumed.
///
/// `find_at` takes the caller's offset and the general engine answers `None`
/// past the end. A table that indexed the byte before it would panic instead,
/// which turns an answer into a crash on an engine swap the caller never asked
/// for.
#[test]
fn a_start_at_or_past_the_end_is_answered() {
    regexity::regex!(Digits, r"(?-u:[0-9])(?-u:a|ab)");
    assert_eq!(Digits.find_at("1a", 2), None);
    assert_eq!(Digits.find_at("1a", 0).map(|m| m.end()), Some(2));
}

/// The table finds the span and the ordinary matcher resolves groups once.
#[test]
fn a_pattern_with_captures_uses_the_table_and_preserves_groups() {
    assert_compiles_to(CAPTURED, Dialect::Rust, SearchStrategy::Dfa);
    regexity::regex!(
        CapturedWide,
        r"(?-u:([0-9])(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))"
    );
    let caps = CapturedWide.captures("x7sun 3jan").expect("a date matches");
    assert_eq!(caps.get(0).map(|m| m.as_str()), Some("7sun"));
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("7"));
}

#[test]
fn branch_local_optional_and_named_captures_survive_span_resolution() {
    const PATTERN: &str = r"(?-u:[0-9](?:(?P<one>a)|(b(b)?)|ccc|ddd|eee|fff|ggg|hhh|iii|jjj|kkk|lll|mmm|nnn|ooo|ppp|qqq))";
    assert_compiles_to(PATTERN, Dialect::Rust, SearchStrategy::Dfa);
    regexity::regex!(
        HybridCaptures,
        r"(?-u:[0-9](?:(?P<one>a)|(b(b)?)|ccc|ddd|eee|fff|ggg|hhh|iii|jjj|kkk|lll|mmm|nnn|ooo|ppp|qqq))"
    );

    let first = HybridCaptures
        .captures("x7bb 3a")
        .expect("bb matches first");
    assert_eq!(first.name("one"), None);
    assert_eq!(first.get(2).map(|m| m.as_str()), Some("bb"));
    assert_eq!(first.get(3).map(|m| m.as_str()), Some("b"));

    let named = HybridCaptures.captures("x 3a").expect("a matches");
    assert_eq!(named.name("one").map(|m| m.as_str()), Some("a"));
    assert_eq!(named.get(2), None);
    assert_eq!(named.get(3), None);
}

/// `heuristics(false)` means every position is attempted in order, and swapping
/// the engine underneath that promise would make the flag mean nothing.
#[test]
fn heuristics_off_declines_the_table() {
    let got = RegexBuilder::new("Probe", WIDE.to_string())
        .heuristics(false)
        .codegen_facts()
        .unwrap()
        .strategy;
    assert_eq!(got, SearchStrategy::Disabled);
}

/// The tier can be held back, and holding it back leaves the prefilter analysis
/// running.
///
/// This is what the strategy pins elsewhere in the suite are built on: with the
/// table off, a pattern it would have claimed reports the prefilter the
/// backtracker picks, rather than reporting nothing.
#[test]
fn the_tier_can_be_held_back() {
    let pattern = WIDE;
    let got = RegexBuilder::new("Probe", pattern.to_string())
        .dfa(false)
        .codegen_facts()
        .unwrap()
        .strategy;
    assert_ne!(got, SearchStrategy::Dfa);
    assert_ne!(got, SearchStrategy::Disabled);
}

/// A construct whose meaning depends on how the match was found is declined,
/// and the pattern still compiles and still matches.
///
/// The point is not that these are refused -- it is that refusing them is
/// invisible from outside. A fallback that did not work would show up here as a
/// compile error or a wrong answer, not as a slow matcher.
#[test]
fn the_constructs_the_tier_declines_still_work() {
    regexity::regex!(Back, r"(?-u:[0-9])(?<g>[ab])\k<g>", dialect = DotNet);
    assert_eq!(Back.find("1aa").map(|m| m.end()), Some(3));
    assert_eq!(Back.find("1ab"), None);

    regexity::regex!(Look, r"(?-u:[0-9])(?=[ab])", dialect = DotNet);
    assert_eq!(Look.find("1a").map(|m| m.end()), Some(1));

    regexity::regex!(Word, r"\bcafé\b");
    assert_eq!(Word.find("le café noir").map(|m| m.start()), Some(3));
}

#[test]
fn a_unicode_word_boundary_uses_the_dfa_for_ascii_and_falls_back_for_unicode() {
    const PATTERN: &str = r"\b(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))\b";
    assert_compiles_to(PATTERN, Dialect::Rust, SearchStrategy::Dfa);
    regexity::regex!(
        BoundaryWide,
        r"\b(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))\b"
    );

    assert_eq!(BoundaryWide.find("x 1jan y").map(|m| m.range()), Some(2..6));
    assert_eq!(BoundaryWide.find("α1jan"), None);
    assert_eq!(BoundaryWide.find("α 1jan").map(|m| m.range()), Some(3..7));
}
