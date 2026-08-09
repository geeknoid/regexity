#![allow(missing_docs, clippy::unwrap_used, reason = "regression tests")]
#![allow(unexpected_cfgs, reason = "standalone native builder regression modes")]
//! Candidate recovery subtracts byte widths, not Unicode scalar counts.
// Native reproduction: compile this file without --test and run it with an
// output .rs path; then compile this unchanged file with --test,
// --cfg prefilter_native and REGEXITY_PREFILTER_MATCHERS pointing at that output.
// Both invocations link the same Cargo-built runtime, codegen and regex libraries.

#[cfg(test)]
use regexity::Regex;
#[cfg(not(prefilter_native))]
use regexity::regex;
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

#[cfg(not(prefilter_native))]
macro_rules! fixed_fixture {
    ($matcher:ident, $pattern:literal) => {
        regex!(
            $matcher,
            $pattern,
            dialect = Rust,
            force_backend = BranchCandidates
        );
    };
}

const FIXED: &str = r"\u{e9}{2}ZXQ_TOKEN|alpha_id=[0-9]{2,3}[0-9]|BRAVO_ID=[0-9]{4}|charlie_id=[a-f]{3}|DELTA_ID=[a-f]{4}|echo_id=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|golf_id=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|india_id=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|kilo_id=[0-9]{5}|LIMA_ID=[0-9]{6}|mike_id=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|oscar_id=[A-Z]{5}";

#[cfg(not(prefilter_native))]
fixed_fixture!(
    Fixed,
    r"\u{e9}{2}ZXQ_TOKEN|alpha_id=[0-9]{2,3}[0-9]|BRAVO_ID=[0-9]{4}|charlie_id=[a-f]{3}|DELTA_ID=[a-f]{4}|echo_id=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|golf_id=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|india_id=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|kilo_id=[0-9]{5}|LIMA_ID=[0-9]{6}|mike_id=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|oscar_id=[A-Z]{5}"
);

const HOMOGENEOUS: &str = r"[\u{e9}\u{ea}]{2}ZXQ_TOKEN|alpha_id=[0-9]{2,3}[0-9]|BRAVO_ID=[0-9]{4}|charlie_id=[a-f]{3}|DELTA_ID=[a-f]{4}|echo_id=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|golf_id=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|india_id=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|kilo_id=[0-9]{5}|LIMA_ID=[0-9]{6}|mike_id=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|oscar_id=[A-Z]{5}";

#[cfg(not(prefilter_native))]
fixed_fixture!(
    Homogeneous,
    r"[\u{e9}\u{ea}]{2}ZXQ_TOKEN|alpha_id=[0-9]{2,3}[0-9]|BRAVO_ID=[0-9]{4}|charlie_id=[a-f]{3}|DELTA_ID=[a-f]{4}|echo_id=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|golf_id=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|india_id=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|kilo_id=[0-9]{5}|LIMA_ID=[0-9]{6}|mike_id=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|oscar_id=[A-Z]{5}"
);

#[cfg(not(prefilter_native))]
regex!(Mixed, r"[\u{e9}A]{2}ZXQ_TOKEN", dialect = Rust);
#[cfg(not(prefilter_native))]
regex!(Negated, r"[^x]{2}ZXQ_TOKEN", dialect = Rust);
#[cfg(not(prefilter_native))]
regex!(
    RawBytes,
    r"\xE9{2}ZXQ_TOKEN|alpha_id=[0-9]{2,3}[0-9]|BRAVO_ID=[0-9]{4}|charlie_id=[a-f]{3}|DELTA_ID=[a-f]{4}|echo_id=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|golf_id=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|india_id=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|kilo_id=[0-9]{5}|LIMA_ID=[0-9]{6}|mike_id=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|oscar_id=[A-Z]{5}",
    bytes,
    dialect = Rust,
    force_backend = BranchCandidates
);

#[cfg(prefilter_native)]
include!(env!("REGEXITY_PREFILTER_MATCHERS"));

#[cfg(not(test))]
fn main() {
    let output = std::env::args_os()
        .nth(1)
        .expect("generated matcher output path");
    let mut generated = String::new();
    for (name, pattern, bytes, lead) in [
        ("Fixed", FIXED.to_owned(), false, Some(4)),
        ("Homogeneous", HOMOGENEOUS.to_owned(), false, Some(4)),
        ("RawBytes", FIXED.replace(r"\u{e9}", r"\xE9"), true, Some(2)),
        ("Mixed", r"[\u{e9}A]{2}ZXQ_TOKEN".to_owned(), false, None),
        ("Negated", r"[^x]{2}ZXQ_TOKEN".to_owned(), false, None),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .dialect(Dialect::Rust)
            .dfa(false)
            .bytes(bytes)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        if let Some(lead) = lead {
            assert_eq!(
                facts.plans.find.backend,
                PlanBackend::BranchCandidates,
                "{name}"
            );
            let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
            let actual_lead = compact
                .split_once("needle:b\"ZXQ_TOKEN\",lead:")
                .expect("ZXQ_TOKEN candidate descriptor")
                .1
                .split_once("u32")
                .expect("u32 candidate byte lead")
                .0
                .parse::<u32>()
                .expect("test fixture must compile or produce the expected match");
            generated.push_str(&format!(
                "#[test] fn native_{}_byte_lead() {{ let actual = {actual_lead}u32; assert_eq!(actual, {lead}u32); }}\n",
                name.to_ascii_lowercase()
            ));
            println!(
                "{name}: {:?}, actual byte lead {actual_lead}",
                facts.strategy
            );
        } else {
            println!("{name}: {:?}", facts.strategy);
        }
        generated.push_str(&source);
        generated.push('\n');
    }
    std::fs::write(output, generated)
        .expect("test fixture must compile or produce the expected match");
}

#[cfg(test)]
#[track_caller]
fn check_text(matcher: &impl Regex, pattern: &str, haystack: &str, expected: &[(usize, usize)]) {
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let reference: Vec<_> = oracle
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(reference, expected, "independent fixture: {haystack:?}");
    let actual: Vec<_> = matcher
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected, "{haystack:?}");
    assert_eq!(
        matcher.find(haystack).map(|m| (m.start(), m.end())),
        expected.first().copied()
    );
    assert_eq!(matcher.is_match(haystack), !expected.is_empty());
    assert_eq!(matcher.count(haystack), expected.len());
    assert_eq!(
        matcher
            .captures(haystack)
            .and_then(|c| c.get(0).map(|m| (m.start(), m.end()))),
        expected.first().copied()
    );
    for start in (0..=haystack.len()).filter(|&at| haystack.is_char_boundary(at)) {
        let want = oracle
            .find_at(haystack, start)
            .map(|m| (m.start(), m.end()));
        assert_eq!(
            matcher
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end())),
            want,
            "start={start}, {haystack:?}"
        );
        assert_eq!(matcher.is_match_at(haystack, start), want.is_some());
        assert_eq!(
            matcher
                .captures_at(haystack, start)
                .and_then(|c| c.get(0).map(|m| (m.start(), m.end()))),
            want
        );
    }
}

#[test]
fn unforced_builder_selects_branch_candidates_with_dfa_disabled() {
    // Native mode includes the exact build_reporting output from main above.
    // The default macro fixtures are controls, not proof of this builder route.
    let facts = RegexBuilder::new("AutoWidthProbe", FIXED.to_owned())
        .dialect(Dialect::Rust)
        .dfa(false)
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.plans.find.backend, PlanBackend::BranchCandidates);
}

#[test]
fn repeated_multibyte_literal_recovers_byte_start() {
    for (haystack, expected) in [
        ("\u{e9}\u{e9}ZXQ_TOKEN", &[(0, 13)][..]),
        ("!\u{e9}\u{e9}ZXQ_TOKEN", &[(1, 14)][..]),
        ("\u{1f600}\u{e9}\u{e9}ZXQ_TOKEN", &[(4, 17)][..]),
        (
            "\u{e9}\u{e9}ZXQ_TOKEN\u{e9}\u{e9}ZXQ_TOKEN",
            &[(0, 13), (13, 26)][..],
        ),
        (
            "alpha_id=123 \u{e9}\u{e9}ZXQ_TOKEN",
            &[(0, 12), (13, 26)][..],
        ),
        ("", &[][..]),
        ("ZXQ_TOKEN", &[][..]),
        ("\u{e9}ZXQ_TOKEN", &[][..]),
        ("\u{e9}\u{e9}ZXQ_TOKE", &[][..]),
        ("AAZXQ_TOKEN", &[][..]),
    ] {
        check_text(&Fixed, FIXED, haystack, expected);
    }
}

#[test]
fn homogeneous_class_has_four_byte_prefix() {
    for prefix in [
        "\u{e9}\u{e9}",
        "\u{e9}\u{ea}",
        "\u{ea}\u{e9}",
        "\u{ea}\u{ea}",
    ] {
        let haystack = format!("!{prefix}ZXQ_TOKEN");
        check_text(&Homogeneous, HOMOGENEOUS, &haystack, &[(1, 14)]);
    }
    check_text(&Homogeneous, HOMOGENEOUS, "AZXQ_TOKEN", &[]);
}

#[test]
fn mixed_width_class_preserves_all_prefix_widths() {
    for (prefix, end) in [
        ("AA", 11),
        ("A\u{e9}", 12),
        ("\u{e9}A", 12),
        ("\u{e9}\u{e9}", 13),
    ] {
        check_text(
            &Mixed,
            r"[\u{e9}A]{2}ZXQ_TOKEN",
            &format!("{prefix}ZXQ_TOKEN"),
            &[(0, end)],
        );
    }
    check_text(&Mixed, r"[\u{e9}A]{2}ZXQ_TOKEN", "A!ZXQ_TOKEN", &[]);
}

#[test]
fn negated_class_preserves_variable_utf8_widths() {
    for (prefix, end) in [
        ("AA", 11),
        ("A\u{e9}", 12),
        ("\u{e9}\u{e9}", 13),
        ("\u{1f600}\u{1f600}", 17),
    ] {
        check_text(
            &Negated,
            r"[^x]{2}ZXQ_TOKEN",
            &format!("{prefix}ZXQ_TOKEN"),
            &[(0, end)],
        );
    }
    check_text(&Negated, r"[^x]{2}ZXQ_TOKEN", "xAZXQ_TOKEN", &[]);
    check_text(&Negated, r"[^x]{2}ZXQ_TOKEN", "AZXQ_TOKEN", &[]);
}

#[test]
fn raw_bytes_recover_two_byte_prefix_even_in_invalid_utf8() {
    let pattern = FIXED.replace(r"\u{e9}", r"(?-u:\xE9)");
    let oracle = regex::bytes::Regex::new(&pattern)
        .expect("test fixture must compile or produce the expected match");
    for (haystack, expected) in [
        (&b"\xe9\xe9ZXQ_TOKEN"[..], &[(0, 11)][..]),
        (&b"\xff\xe9\xe9ZXQ_TOKEN"[..], &[(1, 12)][..]),
        (
            &b"\xe9\xe9ZXQ_TOKEN\xe9\xe9ZXQ_TOKEN"[..],
            &[(0, 11), (11, 22)][..],
        ),
        (&b"ZXQ_TOKEN"[..], &[][..]),
        (&b"\xe9ZXQ_TOKEN"[..], &[][..]),
        (&b""[..], &[][..]),
    ] {
        let reference: Vec<_> = oracle
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(reference, expected);
        let actual: Vec<_> = RawBytes
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            RawBytes.find(haystack).map(|m| (m.start(), m.end())),
            expected.first().copied()
        );
        assert_eq!(RawBytes.is_match(haystack), !expected.is_empty());
        assert_eq!(RawBytes.count(haystack), expected.len());
        for start in 0..=haystack.len() {
            let want = oracle
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end()));
            assert_eq!(
                RawBytes
                    .find_at(haystack, start)
                    .map(|m| (m.start(), m.end())),
                want
            );
            assert_eq!(RawBytes.is_match_at(haystack, start), want.is_some());
            assert_eq!(
                RawBytes
                    .captures_at(haystack, start)
                    .and_then(|c| c.get(0).map(|m| (m.start(), m.end()))),
                want
            );
        }
    }
}
