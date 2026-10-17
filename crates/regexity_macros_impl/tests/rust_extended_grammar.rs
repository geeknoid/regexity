//! Rust source admission is checked against the linked `regex` syntax contract.

use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

fn assert_rust_admission(pattern: &str, accepted: bool) {
    let reference = regex::Regex::new(pattern);
    assert_eq!(
        reference.is_ok(),
        accepted,
        "reference admission for {pattern:?}: {reference:?}"
    );
    let generated = RegexBuilder::new("ExtendedGrammar", pattern)
        .dialect(Dialect::Rust)
        .build();
    assert_eq!(
        generated.is_ok(),
        accepted,
        "front-end admission for {pattern:?}: {generated:?}"
    );
}

#[test]
fn extended_classes_accept_trivia_without_joining_operators() {
    for pattern in [
        r"(?x:[ a ])",
        r"(?x:[ a - z ])",
        r"(?x:[ ^ a ])",
        r"(?x:[ - a ])",
        r"(?x:[ - ])",
        r"(?x:[ ] ])",
        r"(?x:[ [ a ] && [ a b ] ])",
        r"(?x:[ a & & b ])",
        r"(?x:[ a ~ ~ b ])",
        r"(?x:[a - - b])",
        r"(?x:[\#\ ])",
        "(?x:[\u{a0}a\u{a0}])",
        r"(?x:[a])(?-x:[ ])",
        r"(?x:[ [ ] a ] ])",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn extended_class_comments_hide_delimiters_and_capture_openers() {
    for pattern in [
        "(?x:[ a # ] ( [\n ])(?<tail>b)",
        "(?x:[ a # ] ( [\r\n ])(?<tail>b)",
        "(?x:[ a # ] ( [\r still comment\n ])(?<tail>b)",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn empty_classes_and_unterminated_ranges_are_errors() {
    for pattern in [r"(?x:[ ])", "(?x:[a- # c\n ])", "(?x:[a # unterminated])"] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn decimal_edges_accept_whitespace_even_without_extended_mode() {
    for pattern in [
        r"a{ 2 }",
        r"a{2 , 3}",
        r"a{2 ,}",
        "a{\u{85}2\u{2003}}",
        r"a{0}",
        r"a{0,0}",
        r"a{2,2}",
    ] {
        assert_rust_admission(pattern, true);
    }
    for pattern in [r"a{1 2}", r"a{2, }", "a{2, #c\n3}"] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn extended_repeat_bounds_join_digits_and_skip_comments() {
    for pattern in [
        r"(?x)a{ 2 }",
        r"(?x)a{2 , 3}",
        r"(?x)a{2, }",
        r"(?x)a{1 2}",
        "(?x)a{1 #c\n2}",
        "(?x)a{ # lower\n2, # upper\n3 # close\n}",
        "(?x)a{2,3} # lazy\n ?",
        r"(?x)a\{2\}",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn malformed_or_overflowing_bounds_do_not_become_literals() {
    for pattern in [
        r"a{,2}",
        r"a{2,1}",
        r"a{2,3,4}",
        r"a{4294967296}",
        r"a{2,4294967296}",
        r"a{99999999999999999999999999999999999999999}",
        r"(?x)a{,2}",
        r"(?x)a{2,1}",
        r"(?x)a{2,#unterminated}",
        r"(?x)a{2,3,4}",
        r"(?x)a{4294967296}",
        r"(?x)a{2\ 3}",
    ] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn inline_flags_accept_scopes_and_a_single_nonempty_disable_list() {
    for pattern in [
        r"(?:a)",
        r"(?-i)a",
        r"(?-i:a)",
        r"(?im-sx:a)",
        r"(?x:a(?-x: )b)c",
        r"(?i:a)(?-i:b)",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn inline_flags_reject_duplicates_empty_lists_and_repeated_minus() {
    for pattern in [
        r"(?ii)a",
        r"(?i-i)a",
        r"(?i--m)a",
        r"(?-)a",
        r"(?i-)a",
        r"(?--i)a",
        r"(?-ii)a",
        r"(?)",
        r"(?ii:a)",
        r"(?i-i:a)",
        r"(?i--m:a)",
        r"(?-:a)",
        r"(?i-:a)",
        r"(?--i:a)",
        r"(?-ii:a)",
    ] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn non_rust_extended_classes_keep_spaces_and_hashes_as_members() {
    for dialect in [Dialect::Pcre, Dialect::Python, Dialect::DotNet] {
        for pattern in [r"(?x:[ ])", r"(?x:[#])", r"(?x:[ a#])"] {
            let generated = RegexBuilder::new("OtherDialect", pattern)
                .dialect(dialect)
                .build();
            assert!(
                generated.is_ok(),
                "{dialect:?} must retain class members in {pattern:?}: {generated:?}"
            );
        }
    }
}

#[test]
fn tentative_posix_names_fall_back_to_nested_rust_classes() {
    for pattern in [
        r"[[: alpha :]]",
        r"[[:loower:]]",
        r"[[:bogus:]]",
        r"[[:^bogus:]]",
        "[[:\u{3b1}:]]",
        r"[[:Alpha:]]",
        r"[[:digit:x]]",
        r"(?x:[[: alpha :]])",
        r"[[:alpha:]]",
        r"[[:^alpha:]]",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn unknown_posix_names_remain_errors_in_pcre_and_go() {
    for dialect in [Dialect::Pcre, Dialect::Go] {
        for pattern in [r"[[:bogus:]]", r"[[:loower:]]"] {
            assert!(
                RegexBuilder::new("UnknownPosix", pattern)
                    .dialect(dialect)
                    .build()
                    .is_err(),
                "{dialect:?} must reject unknown POSIX names: {pattern:?}"
            );
        }
    }
}

#[test]
fn zero_repeats_do_not_hide_invalid_source() {
    for pattern in [
        r"(?<x>a){0}(?<x>b)",
        r"(a\q){0}",
        r"(a){0,0,0}",
        r"(a){0,0",
    ] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn zero_repeat_sources_codegen_with_and_without_reduction() {
    for pattern in [
        r"(a){0}",
        r"(?<x>a){0}(?<y>b)",
        r"(a)(?<x>b){0}",
        r"((?<x>a){0})",
    ] {
        for reduce in [false, true] {
            assert!(
                RegexBuilder::new("ZeroRepeat", pattern)
                    .dialect(Dialect::Rust)
                    .reduce(reduce)
                    .build()
                    .is_ok(),
                "{pattern:?}, reduce={reduce}"
            );
        }
    }
}

#[test]
fn linked_reference_removes_unreachable_names_but_preserves_numbering_holes() {
    for (pattern, names) in [
        (r"(?<x>a){0}(?<y>b)", &[None, None, Some("y")][..]),
        (r"(a)(?<x>b){0}", &[None, None][..]),
        (r"((?<x>a){0})", &[None, None][..]),
    ] {
        let reference = regex::Regex::new(pattern).expect("reference control must compile");
        assert_eq!(reference.capture_names().collect::<Vec<_>>(), names);
    }
}

#[test]
fn linked_reference_trims_only_unreachable_trailing_capture_slots() {
    for (pattern, slots) in [
        (r"(a){0}", 1),
        (r"(?<x>a){0}", 1),
        (r"(a){0}(b)", 3),
        (r"(a){0}|(b)", 3),
        (r"((a){0})", 2),
        (r"(a){0,0}", 1),
        (r"(a){0,1}", 2),
    ] {
        let reference = regex::Regex::new(pattern).expect("reference control must compile");
        assert_eq!(reference.captures_len(), slots, "{pattern:?}");
        assert_eq!(reference.capture_names().count(), slots, "{pattern:?}");
    }
}
