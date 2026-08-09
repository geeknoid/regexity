//! Independent public-operation oracles for the frozen structural Count proofs.

use std::thread;

use std::ops::Range;

use regexity::{Regex, regex};
use std::iter;

fn parity<R: Regex>(matcher: &R, input: &str) {
    parity_against(matcher, matcher.as_str(), input);
}

fn parity_against<R: Regex>(matcher: &R, oracle_pattern: &str, input: &str) {
    let oracle = regex::Regex::new(oracle_pattern).expect("shared Rust syntax");
    let expected: Vec<_> = oracle.find_iter(input).map(|m| m.range()).collect();
    assert_eq!(
        matcher.count(input),
        expected.len(),
        "{:?}: {input:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(input)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "FindIter {:?}: {input:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count_span_bytes(input),
        expected.iter().map(Range::len).sum::<usize>(),
        "span bytes {:?}: {input:?}",
        matcher.as_str()
    );
    let actual: Vec<Vec<_>> = matcher
        .captures_iter(input)
        .map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    let expected: Vec<Vec<_>> = oracle
        .captures_iter(input)
        .map(|caps| caps.iter().map(|m| m.map(|m| m.range())).collect())
        .collect();
    assert_eq!(
        actual,
        expected,
        "Captures {:?}: {input:?}",
        matcher.as_str()
    );
    for at in input.char_indices().map(|(at, _)| at).chain([input.len()]) {
        assert_eq!(
            matcher.find_at(input, at).map(|m| m.range()),
            oracle.find_at(input, at).map(|m| m.range()),
            "Find at {at}: {:?}: {input:?}",
            matcher.as_str()
        );
    }
}

const INPUTS: &[&str] = &[
    "",
    "a",
    "aa",
    "abcd",
    "ababa",
    "abcdabcd",
    "bbb",
    "xayb",
    "axby",
    "\n",
    "\n\n",
    "a\n",
    "\r\n",
    "\r\n\r\n",
    "\r",
    "a\0b\n\0",
    "\u{e9}",
    "\u{1f642}",
    "\u{301}",
    "\u{e9}\u{1f642}ab\u{301}",
    "\u{1f642}abab\u{e9}\n\u{2028}\u{85}\0",
    "a\u{301}b\u{1f642}a",
];

macro_rules! rust_case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust);
        #[test]
        fn $test() {
            for input in INPUTS {
                parity(&$matcher, input);
            }
        }
    };
}

rust_case!(
    negated_union_counts_characters_not_runs,
    Negated,
    r"[^a]|[b-d]"
);
rust_case!(
    overlapping_negated_union_is_not_negation_of_union,
    NegatedBoth,
    r"[^a]|[^b]"
);
rust_case!(
    intersection_union_preserves_set_operands,
    Intersection,
    r"[a-z&&[^aeiou]]|[b-d]"
);
rust_case!(
    difference_union_preserves_set_operands,
    Difference,
    r"[a-z--[b-y]]|[^a-z]"
);
rust_case!(
    unicode_property_union_counts_scalars_once,
    Properties,
    r"\p{L}|[^a-z]"
);
rust_case!(
    captured_union_preserves_branch_participation,
    CapturedUnion,
    r"(?<whole>(?<left>[^a])|(?<right>[b-d]))"
);
rust_case!(
    multiline_beginning_counts_empty_and_terminal_lines,
    Bol,
    r"(?m)^"
);
rust_case!(multiline_end_counts_empty_and_terminal_lines, Eol, r"(?m)$");
rust_case!(
    captured_line_anchor_retains_captures,
    CapturedBol,
    r"(?m)(^)"
);
rust_case!(
    nonmultiline_beginning_is_not_a_line_counter,
    AbsoluteBol,
    r"^"
);
rust_case!(nonmultiline_end_is_not_a_line_counter, AbsoluteEol, r"$");
rust_case!(
    crlf_beginning_is_not_a_single_byte_line_counter,
    CrlfBol,
    r"(?mR)^"
);
rust_case!(
    crlf_end_is_not_a_single_byte_line_counter,
    CrlfEol,
    r"(?mR)$"
);
rust_case!(
    two_absolute_anchors_are_not_every_boundary,
    BothEnds,
    r"\A|\z"
);
rust_case!(
    anchor_context_must_not_be_discarded,
    ContextBol,
    r"(?m)^[ab]"
);
rust_case!(
    beginning_first_skips_only_the_first_scalar,
    BeginningFirst,
    r"\A|ab|a|bc"
);
rust_case!(
    literal_first_retains_start_priority,
    LiteralFirst,
    r"ab|a|bc|\A"
);
rust_case!(
    beginning_literal_prefix_priority_is_not_longest,
    PrefixFirst,
    r"\A|abc|ab|cd|ab"
);
rust_case!(
    beginning_unicode_literals_do_not_start_inside_utf8,
    UnicodeFirst,
    r"\A|\x{1f642}a|\x{e9}|a"
);
rust_case!(
    captured_beginning_alternatives_preserve_groups,
    CapturedFirst,
    r"(?<all>(?<start>\A)|(?<literal>ab|a|bc))"
);
rust_case!(
    folded_beginning_literals_keep_case_semantics,
    FoldedFirst,
    r"(?i:\A|ab|a)"
);
rust_case!(
    nullable_literal_alternative_keeps_terminal_empty,
    NullableFirst,
    r"\A|a?|bc"
);
rust_case!(
    empty_last_absent_survivors_count_utf8_boundaries,
    EmptyLast,
    r"ax|ay|"
);
rust_case!(
    empty_first_keeps_priority_even_when_survivors_exist,
    EmptyFirst,
    r"|ax|ay"
);
rust_case!(
    captured_empty_survivor_preserves_participation,
    CapturedEmpty,
    r"(?<all>(?<x>ax)|(?<y>ay)|(?<empty>))"
);
rust_case!(
    nullable_nonempty_branch_is_not_unconditionally_absent,
    NullableSurvivor,
    r"a*|bx|"
);
rust_case!(
    bounded_union_is_not_single_character_count,
    Bounded,
    r"(?:[^a]|[b-d]){2,3}"
);
rust_case!(
    unbounded_union_counts_matches_not_each_character,
    Unbounded,
    r"(?:[^a]|[b-d])+"
);
rust_case!(
    distinct_branch_witnesses_need_no_common_required_byte,
    DistinctWitnesses,
    r"a[0-9]+|b[0-9]+|"
);
rust_case!(
    an_unproved_unicode_survivor_must_still_be_matched,
    UnicodeSurvivor,
    r"ax|\x{1f642}+|"
);
rust_case!(
    nullable_assertion_survivors_do_not_prove_required_ascii,
    AssertionSurvivor,
    r"ax|\b|"
);
rust_case!(
    captured_distinct_witnesses_preserve_empty_branch_groups,
    CapturedWitnesses,
    r"(a[0-9]+)|(b[0-9]+)|()"
);

#[test]
fn per_branch_witnesses_require_every_other_branch_to_be_absent() {
    for input in [
        "",
        "xyz",
        "a1",
        "b2",
        "a123b456",
        "a1xyz",
        "b2xyz",
        "\u{1f642}\u{1f642}",
        "ax\u{1f642}\u{1f642}",
        "\u{e9}a1b2",
        "a",
        "b",
        "123",
        "a\u{1f642}",
        "b\u{301}",
    ] {
        parity(&DistinctWitnesses, input);
        parity(&CapturedWitnesses, input);
        parity(&UnicodeSurvivor, input);
        parity(&AssertionSurvivor, input);
    }
}

regex!(
    ForcedNfaStart,
    r"\A|ab|a|bc",
    dialect = Rust,
    force_backend = Nfa
);
regex!(ForcedCpsLine, r"(?m)^", dialect = Rust, force_backend = Cps);
regex!(
    ForcedDfaUnion,
    r"[^a]|[b-d]",
    dialect = Rust,
    force_backend = Dfa
);

#[test]
fn alternate_primary_routes_preserve_all_operations() {
    for input in INPUTS {
        parity(&ForcedNfaStart, input);
        parity(&ForcedCpsLine, input);
        parity(&ForcedDfaUnion, input);
    }
}

regex!(AtomicUnion, r"(?>([^a])|([b-d]))", dialect = Pcre);
regex!(AtomicStart, r"(?>\A|ab|a|bc)", dialect = Pcre);
regex!(LookaheadSurvivor, r"ax|(?=b)", dialect = Pcre);
regex!(BackrefSurvivor, r"(a)\1|", dialect = Pcre);

#[test]
fn atomic_wrappers_keep_public_count_span_and_capture_agreement() {
    // A single-character branch or a completed root match cannot backtrack.
    for input in INPUTS {
        parity_against(&AtomicUnion, r"([^a])|([b-d])", input);
        parity_against(&AtomicStart, r"\A|ab|a|bc", input);
    }
}

#[test]
fn assertion_and_backreference_dependencies_are_not_erased() {
    // PCRE-only constructs have explicit expectations, not a Rust-regex oracle.
    for (input, count) in [
        ("", 0),
        ("ccc", 0),
        ("b", 1),
        ("bb", 2),
        ("ax", 1),
        ("axb", 1),
    ] {
        assert_eq!(LookaheadSurvivor.count(input), count, "{input:?}");
        assert_eq!(LookaheadSurvivor.find_iter(input).count(), count);
        assert_eq!(LookaheadSurvivor.captures_iter(input).count(), count);
    }
    for (input, spans) in [
        ("", iter::once(0..0).collect()),
        ("aa", iter::once(0..2).collect()),
        ("ab", vec![0..0, 1..1, 2..2]),
    ] {
        assert_eq!(BackrefSurvivor.count(input), spans.len(), "{input:?}");
        assert_eq!(
            BackrefSurvivor
                .find_iter(input)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            spans
        );
        assert_eq!(BackrefSurvivor.captures_iter(input).count(), spans.len());
    }
}

regex!(ByteUnion, r"[^a]|[b-d]", bytes, dialect = Rust);
regex!(ByteStart, r"\A|ab|a|bc", bytes, dialect = Rust);
regex!(ByteBol, r"(?m)^", bytes, dialect = Rust);
regex!(ByteEol, r"(?m)$", bytes, dialect = Rust);
regex!(ByteEmpty, r"ax|ay|", bytes, dialect = Rust);

fn byte_parity<R: Regex<[u8]>>(matcher: &R, input: &[u8]) {
    let oracle = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("shared byte syntax");
    let expected: Vec<_> = oracle.find_iter(input).map(|m| m.range()).collect();
    assert_eq!(
        matcher.count(input),
        expected.len(),
        "{:?}: {input:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(input)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(matcher.captures_iter(input).count(), expected.len());
}

#[test]
fn byte_routes_step_invalid_utf8_one_byte_at_a_time() {
    for input in [
        b"".as_slice(),
        b"\xff",
        b"\x80ab\xffbc",
        b"\xc3\xa9ab",
        b"\xf0\x9f\x99\x82abc",
        b"a\0\r\n\xff\n",
        b"axay",
        b"xxxx",
    ] {
        byte_parity(&ByteUnion, input);
        byte_parity(&ByteStart, input);
        byte_parity(&ByteBol, input);
        byte_parity(&ByteEol, input);
        byte_parity(&ByteEmpty, input);
    }
}

#[test]
fn exhaustive_short_inputs_preserve_order_and_empty_progress() {
    let alphabet = ["a", "b", "\n", "\u{1f642}"];
    for length in 0..=5 {
        for mut value in 0..4_usize.pow(length) {
            let mut input = String::new();
            for _ in 0..length {
                input.push_str(alphabet[value % alphabet.len()]);
                value /= alphabet.len();
            }
            parity(&BeginningFirst, &input);
            parity(&LiteralFirst, &input);
            parity(&EmptyLast, &input);
            parity(&BothEnds, &input);
            parity(&NegatedBoth, &input);
        }
    }
}

#[test]
fn dense_adjacent_matches_and_absence_guards_cross_large_boundaries() {
    for size in [31, 32, 63, 64, 65, 4095, 4096, 4097] {
        let dense = "b".repeat(size);
        assert_eq!(Negated.count(&dense), size);
        let absent = "\u{1f642}\u{301}\0".repeat(size);
        assert_eq!(EmptyLast.count(&absent), size * 3 + 1);
        let present = format!("{absent}ax");
        let oracle = regex::Regex::new(EmptyLast.as_str()).expect("shared Rust syntax");
        assert_eq!(
            EmptyLast.count(&present),
            oracle.find_iter(&present).count()
        );
        assert_eq!(
            BeginningFirst.count(format!("\u{1f642}{}", "ab".repeat(size))),
            size + 1
        );
    }
}

#[test]
fn shared_literal_initialization_and_count_state_are_thread_safe() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    parity(&UnicodeFirst, "\u{1f642}a\u{e9}ab\u{1f642}a");
                    parity(&CapturedEmpty, "\u{e9}\u{1f642}axay");
                    byte_parity(&ByteStart, b"\xffabab\x80bc");
                }
            });
        }
    });
}
