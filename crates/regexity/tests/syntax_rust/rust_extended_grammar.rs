//! Generated Rust matchers must preserve the linked reference's extended grammar.

use regexity::{Regex, regex};
use std::iter;

regex!(Letter, r"(?x:[ a ])");
regex!(Range, r"(?x:[ a - z ])");
regex!(Negated, r"(?x:[ ^ a ])");
regex!(LeadingDash, r"(?x:[ - a ])");
regex!(OnlyDash, r"(?x:[ - ])");
regex!(InitialClose, r"(?x:[ ] ])");
regex!(NestedInitialClose, r"(?x:[ [ ] a ] ])");
regex!(Intersection, r"(?x:[ [ a ] && [ a b ] ])");
regex!(SeparatedAmpersands, r"(?x:[ a & & b ])");
regex!(SeparatedTildes, r"(?x:[ a ~ ~ b ])");
regex!(SeparatedDashes, r"(?x:[a - - b])");
regex!(EscapedTrivia, r"(?x:[\#\ ])");
regex!(UnicodeTrivia, "(?x:[\u{a0}a\u{a0}])");
regex!(DisabledExtended, r"(?x:[a])(?-x:[ ])");
regex!(CommentLf, "(?x:[ a # ] ( [\n ])(?<tail>b)");
regex!(CommentCrLf, "(?x:[ a # ] ( [\r\n ])(?<tail>b)");
regex!(CommentCr, "(?x:[ a # ] ( [\r still comment\n ])(?<tail>b)");
regex!(PlainExact, r"(a){ 2 }");
regex!(PlainRange, r"(a){2 , 3}");
regex!(PlainUnbounded, r"(a){2 ,}");
regex!(JoinedDigits, r"(a){1 2}", ignore_whitespace);
regex!(CommentDigits, "(?x)(a){1 #c\n2}");
regex!(CommentBounds, "(?x)(a){ # lower\n2, # upper\n3 # close\n}");
regex!(ExtendedUnbounded, r"(?x)(a){2, }");
regex!(SpacedLazy, "(?x)(a){2,3} # lazy\n ?");
regex!(ZeroRepeat, r"(?x)(a){ 0 }");
regex!(ZeroRange, r"(?x)(a){ 0 , 0 }");
regex!(ZeroNamed, r"(?x)(?<x>a){ 0 }");
regex!(ZeroBeforeCapture, r"(?x)(a){ 0 }(b)");
regex!(ZeroAlternative, r"(?x)(a){ 0 }|(b)");
regex!(ZeroNested, r"(?x)((a){ 0 })");
regex!(OptionalCapture, r"(?x)(a){ 0 , 1 }");
regex!(ZeroNamedHole, r"(?x)(?<x>a){ 0 }(?<y>b)");
regex!(TrailingNamedZero, r"(?x)(a)(?<x>b){ 0 }");
regex!(OuterNamedZero, r"(?x)((?<x>a){ 0 })");
regex!(LiteralBraces, r"(?x)a\{2\}");
regex!(ScopedFlags, r"(?im-sx:a)(?-i:b)");
regex!(NestedFlags, r"(?x:(a)(?-x: )(?i:b))(c)");
regex!(PcreClass, r"(?x:[ a#])", dialect = Pcre);
regex!(PythonClass, r"(?x:[ a#])", dialect = Python);
regex!(DotNetClass, r"(?x:[ a#])", dialect = DotNet);
regex!(PosixSpaced, r"[[: alpha :]]");
regex!(PosixTypo, r"[[:loower:]]");
regex!(PosixUnknown, r"[[:bogus:]]");
regex!(PosixUnknownCaret, r"[[:^bogus:]]");
regex!(PosixUnicodeName, "[[:\u{3b1}:]]");
regex!(PosixUppercaseName, r"[[:Alpha:]]");
regex!(PosixExtraSuffix, r"[[:digit:x]]");
regex!(PosixExtendedSpaced, r"(?x:[[: alpha :]])");
regex!(PosixAlpha, r"[[:alpha:]]");
regex!(PosixNotAlpha, r"[[:^alpha:]]");

fn check<R: Regex>(re: &R, haystacks: &[&str]) {
    let reference = regex::Regex::new(re.as_str()).expect("reference pattern must compile");
    assert_eq!(
        re.captures_len(),
        reference.captures_len(),
        "capture metadata for {:?}",
        re.as_str()
    );
    assert_eq!(
        re.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>()
    );
    for &haystack in haystacks {
        let context = (re.as_str(), haystack);
        assert_eq!(
            re.is_match(haystack),
            reference.is_match(haystack),
            "{context:?}"
        );
        assert_eq!(
            re.find(haystack).map(|m| m.range()),
            reference.find(haystack).map(|m| m.range()),
            "{context:?}"
        );
        let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
        assert_eq!(
            re.find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "{context:?}"
        );
        assert_eq!(re.count(haystack), expected.len(), "{context:?}");
        assert_eq!(
            re.count_span_bytes(haystack),
            expected.iter().map(std::ops::Range::len).sum::<usize>(),
            "{context:?}"
        );
        assert_eq!(
            re.captures(haystack)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>()),
            reference
                .captures(haystack)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>()),
            "{context:?}"
        );
        assert_eq!(
            re.captures_iter(haystack)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            reference
                .captures_iter(haystack)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            "{context:?}"
        );
        let mut ours = re.capture_locations();
        let mut theirs = reference.capture_locations();
        assert_eq!(
            re.captures_read(&mut ours, haystack).map(|m| m.range()),
            reference
                .captures_read(&mut theirs, haystack)
                .map(|m| m.range()),
            "{context:?}"
        );
        for group in 0..reference.captures_len() {
            assert_eq!(
                ours.get(group),
                theirs.get(group),
                "{context:?}, group {group}"
            );
        }
        check_offsets(re, &reference, haystack);
        assert_eq!(
            re.replace(haystack, "<$0>"),
            reference.replace(haystack, "<$0>"),
            "{context:?}"
        );
        assert_eq!(
            re.replace_all(haystack, "<$0>"),
            reference.replace_all(haystack, "<$0>"),
            "{context:?}"
        );
        assert_eq!(
            re.replacen(haystack, 2, "<$0>"),
            reference.replacen(haystack, 2, "<$0>"),
            "{context:?}"
        );
        assert_eq!(
            re.split(haystack).collect::<Vec<_>>(),
            reference.split(haystack).collect::<Vec<_>>(),
            "{context:?}"
        );
        assert_eq!(
            re.splitn(haystack, 3).collect::<Vec<_>>(),
            reference.splitn(haystack, 3).collect::<Vec<_>>(),
            "{context:?}"
        );
    }
}

fn check_offsets<R: Regex>(re: &R, reference: &regex::Regex, haystack: &str) {
    let context = (re.as_str(), haystack);
    let mut ours = re.capture_locations();
    let mut theirs = reference.capture_locations();
    for start in haystack
        .char_indices()
        .map(|(offset, _)| offset)
        .chain(iter::once(haystack.len()))
    {
        assert_eq!(
            re.is_match_at(haystack, start),
            reference.is_match_at(haystack, start),
            "{context:?}, start {start}"
        );
        assert_eq!(
            re.find_at(haystack, start).map(|m| m.range()),
            reference.find_at(haystack, start).map(|m| m.range()),
            "{context:?}, start {start}"
        );
        assert_eq!(
            re.captures_at(haystack, start)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>()),
            reference
                .captures_at(haystack, start)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>()),
            "{context:?}, start {start}"
        );
        let actual_read = re
            .captures_read_at(&mut ours, haystack, start)
            .map(|m| m.range());
        let expected_read = reference
            .captures_read_at(&mut theirs, haystack, start)
            .map(|m| m.range());
        assert_eq!(actual_read, expected_read, "{context:?}, start {start}");
        // CaptureLocations documents the last successful read, not failed-read cleanup.
        if expected_read.is_some() {
            for group in 0..reference.captures_len() {
                assert_eq!(
                    ours.get(group),
                    theirs.get(group),
                    "{context:?}, start {start}, group {group}"
                );
            }
        }
    }
}

const CLASS_INPUTS: &[&str] = &[
    "",
    " ",
    "#",
    "-",
    "]",
    "&",
    "~",
    "a",
    "b",
    "z",
    "A",
    "\u{a0}",
    "\u{e9}",
    " a#-]&~abzA\u{a0}\u{e9}\n",
    "aa ba a ",
];

#[test]
fn class_whitespace_ranges_negation_and_initial_literals_match_reference() {
    check(&Letter, CLASS_INPUTS);
    check(&Range, CLASS_INPUTS);
    check(&Negated, CLASS_INPUTS);
    check(&LeadingDash, CLASS_INPUTS);
    check(&OnlyDash, CLASS_INPUTS);
    check(&InitialClose, CLASS_INPUTS);
    check(&NestedInitialClose, CLASS_INPUTS);
}

#[test]
fn nested_sets_and_noncontiguous_operators_match_reference() {
    check(&Intersection, CLASS_INPUTS);
    check(&SeparatedAmpersands, CLASS_INPUTS);
    check(&SeparatedTildes, CLASS_INPUTS);
    check(&SeparatedDashes, CLASS_INPUTS);
    assert!(SeparatedAmpersands.is_match("&"));
    assert!(SeparatedTildes.is_match("~"));
    assert!(!Intersection.is_match("b"));
}

#[test]
fn escaped_unicode_and_disabled_trivia_match_reference() {
    check(&EscapedTrivia, CLASS_INPUTS);
    check(&UnicodeTrivia, CLASS_INPUTS);
    check(&DisabledExtended, CLASS_INPUTS);
    assert!(!UnicodeTrivia.is_match("\u{a0}"));
    assert!(DisabledExtended.is_match("a "));
    assert!(!DisabledExtended.is_match("a"));
}

#[test]
fn class_comments_preserve_real_capture_indices_and_line_endings() {
    let haystacks = ["", "ab", "aab", "ba", "\u{e9}ab ab", "a b", "]b", "ab\nab"];
    check(&CommentLf, &haystacks);
    check(&CommentCrLf, &haystacks);
    check(&CommentCr, &haystacks);
    assert_eq!(CommentLf.captures_len(), 2);
    let captures = CommentLf.captures("ab").expect("ab must match");
    assert_eq!(captures.name_text("tail"), Some("b"));
    assert_eq!(captures.get(1).map(|m| m.range()), Some(1..2));
}

#[test]
fn non_extended_decimal_edges_preserve_repeat_semantics() {
    let haystacks = ["", "a", "aa", "aaa", "aaaa", "a{ 2 }", "\u{e9}aaaa aa"];
    check(&PlainExact, &haystacks);
    check(&PlainRange, &haystacks);
    check(&PlainUnbounded, &haystacks);
    assert_eq!(PlainExact.find("aaaa").map(|m| m.range()), Some(0..2));
}

#[test]
fn extended_comments_join_decimal_digits_and_parse_boundaries() {
    let short = "a".repeat(11);
    let exact = "a".repeat(12);
    let long = "a".repeat(13);
    let embedded = format!("\u{e9}{exact}b{exact}");
    let haystacks = [
        "", "a", "aa", "aaa", "aaaa", &short, &exact, &long, &embedded,
    ];
    // The builder option, like (?x), must affect the original source grammar.
    let reference = regex::RegexBuilder::new(JoinedDigits.as_str())
        .ignore_whitespace(true)
        .build()
        .expect("extended digit joining must compile");
    for haystack in haystacks {
        assert_eq!(
            JoinedDigits.find(haystack).map(|m| m.range()),
            reference.find(haystack).map(|m| m.range())
        );
    }
    check(&CommentDigits, &haystacks);
    check(&CommentBounds, &haystacks);
    check(&ExtendedUnbounded, &haystacks);
    assert!(!CommentDigits.is_match(&short));
    assert_eq!(CommentDigits.find(&long).map(|m| m.range()), Some(0..12));
}

#[test]
fn lazy_and_escaped_brace_cases_match_reference() {
    let haystacks = ["", "a", "aa", "aaa", "aaaa", "a{2}", "\u{e9}aaa aa"];
    check(&SpacedLazy, &haystacks);
    check(&LiteralBraces, &haystacks);
    assert_eq!(SpacedLazy.find("aaaa").map(|m| m.range()), Some(0..2));
    assert!(LiteralBraces.is_match("a{2}"));
    assert!(!LiteralBraces.is_match("aa"));
}

#[test]
fn zero_exact_repeat_preserves_reference_capture_metadata() {
    check(&ZeroRepeat, &["", "a", "aa", "\u{e9}"]);
}

#[test]
fn zero_bounded_repeat_preserves_reference_capture_metadata() {
    check(&ZeroRange, &["", "a", "aa", "\u{e9}"]);
}

#[test]
fn zero_named_repeat_preserves_reference_capture_metadata() {
    check(&ZeroNamed, &["", "a", "\u{e9}"]);
}

#[test]
fn zero_nested_repeat_preserves_reachable_outer_capture() {
    check(&ZeroNested, &["", "a", "\u{e9}"]);
}

#[test]
fn zero_repeat_does_not_renumber_later_reachable_captures() {
    let haystacks = ["", "a", "b", "ab", "\u{e9}b"];
    check(&ZeroBeforeCapture, &haystacks);
    check(&ZeroAlternative, &haystacks);
    let captures = ZeroBeforeCapture.captures("b").expect("b must match");
    assert!(captures.get(1).is_none());
    assert_eq!(captures.get(2).map(|m| m.range()), Some(0..1));
}

#[test]
fn optional_repeat_retains_its_reachable_capture() {
    check(&OptionalCapture, &["", "a", "aa", "\u{e9}"]);
    assert_eq!(OptionalCapture.captures_len(), 2);
}

#[test]
fn zero_named_middle_capture_loses_its_name_without_renumbering() {
    check(&ZeroNamedHole, &["", "a", "b", "ab", "\u{e9}b"]);
    assert_eq!(
        ZeroNamedHole.capture_names().collect::<Vec<_>>(),
        vec![None, None, Some("y")]
    );
}

#[test]
fn zero_trailing_named_capture_does_not_extend_capture_layout() {
    check(&TrailingNamedZero, &["", "a", "ab", "\u{e9}a"]);
}

#[test]
fn zero_nested_named_capture_keeps_only_outer_slot() {
    check(&OuterNamedZero, &["", "a", "\u{e9}"]);
}

#[test]
fn inline_flag_scopes_preserve_case_and_source_whitespace() {
    let haystacks = [
        "",
        "ab",
        "Ab",
        "AB",
        "a Bc",
        "a bc",
        "a BC",
        "\u{e9}a Bc a bc",
    ];
    check(&ScopedFlags, &haystacks);
    check(&NestedFlags, &haystacks);
    assert!(NestedFlags.is_match("a Bc"));
    assert!(!NestedFlags.is_match("a BC"));
}

#[test]
fn other_dialects_retain_class_hash_and_space_in_extended_mode() {
    for haystack in CLASS_INPUTS {
        let expected = haystack.chars().any(|c| matches!(c, ' ' | 'a' | '#'));
        assert_eq!(PcreClass.is_match(haystack), expected, "{haystack:?}");
        assert_eq!(PythonClass.is_match(haystack), expected, "{haystack:?}");
        assert_eq!(DotNetClass.is_match(haystack), expected, "{haystack:?}");
    }
}

#[test]
fn unknown_posix_names_match_nested_literal_classes_not_named_properties() {
    let mut scalars: Vec<String> = (0_u8..=127)
        .map(|byte| char::from(byte).to_string())
        .collect();
    scalars.extend(["\u{85}", "\u{a0}", "\u{e9}", "\u{3b1}", "\u{1f600}"].map(str::to_owned));
    let mut inputs: Vec<&str> = scalars.iter().map(String::as_str).collect();
    inputs.extend(["", ": alpha bogusrw^x", "\u{e9}:\u{3b1}A "]);
    check(&PosixSpaced, &inputs);
    check(&PosixTypo, &inputs);
    check(&PosixUnknown, &inputs);
    check(&PosixUnknownCaret, &inputs);
    check(&PosixUnicodeName, &inputs);
    check(&PosixUppercaseName, &inputs);
    check(&PosixExtraSuffix, &inputs);
    check(&PosixExtendedSpaced, &inputs);
    assert!(PosixTypo.is_match(":"));
    assert!(PosixTypo.is_match("w"));
    assert!(!PosixTypo.is_match("a"));
    assert!(PosixSpaced.is_match(" "));
    assert!(!PosixExtendedSpaced.is_match(" "));
}

#[test]
fn recognized_posix_classes_keep_ascii_membership() {
    let inputs = [
        "",
        "a",
        "A",
        "z",
        "0",
        ":",
        " ",
        "\u{e9}",
        "\u{3b1}",
        "a0A\u{e9}",
    ];
    check(&PosixAlpha, &inputs);
    check(&PosixNotAlpha, &inputs);
    assert!(PosixAlpha.is_match("a"));
    assert!(!PosixAlpha.is_match("\u{e9}"));
    assert!(PosixNotAlpha.is_match("\u{e9}"));
}
