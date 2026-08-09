#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "differential integration tests"
)]

use regexity::_private::{FoldedPrefixBranch, FoldedPrefixSearcher, find_folded_prefix};
use regexity::{Regex, regex};

regex!(
    Names,
    r"(?i)Sherlock|Holmes|Watson|Irene|Adler|John|Baker",
    dialect = Rust
);
regex!(
    Priority,
    r"(?i)(?:(sba)|(sbakkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk)|(kba)|(ssba))",
    dialect = Rust
);
regex!(
    LongFirst,
    r"(?i)(?:(sbakkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk)|(sba)|(kba))",
    dialect = Rust
);
regex!(
    UnicodePublic,
    r"(?i)(kba)|(sba)|(\u{3a3}ba)|(\u{1f600}ba)|(\u{301}ba)|(ssba)",
    dialect = Rust
);
regex!(
    ByteNames,
    r"(?i)(Sherlock)|(Holmes)|(Watson)|(Irene)|(Adler)|(John)|(Baker)",
    bytes,
    dialect = Rust
);

fn branch(literal: &'static str, anchor: &'static str, leading_chars: usize) -> FoldedPrefixBranch {
    FoldedPrefixBranch {
        literal,
        anchor,
        leading_chars,
        unicode_leads: &[0xc5, 0xe2, 0xce, 0xcf, 0xf0, 0xcc],
    }
}

fn searcher(branches: &[FoldedPrefixBranch], teddy: bool) -> FoldedPrefixSearcher {
    let searcher = FoldedPrefixSearcher::new(branches);
    // Debug exposes the actual constructed scanner, not a guessed pattern route.
    let debug = format!("{searcher:?}");
    assert_eq!(
        debug.contains(", teddy: Some("),
        teddy,
        "unexpected runtime scanner: {debug}"
    );
    if !teddy {
        assert!(debug.contains(", teddy: None,"), "{debug}");
    }
    searcher
}

fn reference(branches: &[FoldedPrefixBranch], tail: bool) -> regex::Regex {
    let alternatives = branches
        .iter()
        .map(|branch| regex::escape(branch.literal))
        .collect::<Vec<_>>()
        .join("|");
    let suffix = if tail { r"[0-9\u{1f600}\u{301}]+" } else { "" };
    regex::Regex::new(&format!("(?i)(?:{alternatives}){suffix}"))
        .expect("test fixture must compile or produce the expected match")
}

fn tail(character: char) -> bool {
    character.is_ascii_digit() || matches!(character, '\u{1f600}' | '\u{301}')
}

fn tail_mask() -> u128 {
    (b'0'..=b'9').fold(0, |mask, byte| mask | (1u128 << byte))
}

fn assert_helper(branches: &[FoldedPrefixBranch], teddy: bool, haystack: &str, with_tail: bool) {
    let searcher = searcher(branches, teddy);
    let oracle = reference(branches, with_tail);
    let predicate = with_tail.then_some(tail as fn(char) -> bool);
    for from in haystack.char_indices().map(|(offset, _)| offset).chain([
        haystack.len(),
        haystack.len() + 1,
        usize::MAX,
    ]) {
        let expected = if from > haystack.len() {
            None
        } else {
            oracle.find_at(haystack, from).map(|m| (m.start(), m.end()))
        };
        assert_eq!(
            find_folded_prefix(haystack.as_bytes(), from, &searcher, tail_mask(), predicate),
            expected,
            "from={from}, tail={with_tail}, haystack={haystack:?}"
        );
    }
    assert_eq!(
        searcher.count(haystack.as_bytes(), tail_mask(), predicate),
        oracle.find_iter(haystack).count(),
        "count: {haystack:?}"
    );
}

fn assert_public<R: Regex>(matcher: &R, haystack: &str) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected = oracle
        .find_iter(haystack)
        .map(|m| m.range())
        .collect::<Vec<_>>();
    assert_eq!(matcher.count(haystack), expected.len(), "{haystack:?}");
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{haystack:?}"
    );
    for from in haystack
        .char_indices()
        .map(|(offset, _)| offset)
        .chain([haystack.len()])
    {
        assert_eq!(
            matcher.find_at(haystack, from).map(|m| m.range()),
            oracle.find_at(haystack, from).map(|m| m.range()),
            "find from={from}: {haystack:?}"
        );
        let ours = matcher.captures_at(haystack, from);
        let theirs = oracle.captures_at(haystack, from);
        assert_eq!(ours.is_some(), theirs.is_some(), "{haystack:?}");
        if let (Some(ours), Some(theirs)) = (ours, theirs) {
            for group in 0..matcher.captures_len() {
                assert_eq!(
                    ours.get(group).map(|m| m.range()),
                    theirs.get(group).map(|m| m.range()),
                    "group={group}, from={from}: {haystack:?}"
                );
            }
        }
    }
}

#[test]
fn empty_searcher_tiny_inputs_and_out_of_range_starts() {
    let empty = searcher(&[], false);
    for input in ["", "SBA", "\u{17f}BA"] {
        for from in [0, input.len(), input.len() + 1, usize::MAX] {
            assert_eq!(
                find_folded_prefix(input.as_bytes(), from, &empty, 0, None),
                None
            );
        }
        assert_eq!(empty.count(input.as_bytes(), 0, None), 0);
    }
    let branches = [branch("sba", "ba", 1), branch("kqux", "qux", 1)];
    for input in ["", "s", "sb", "ba", "SBA", "kqu", "\u{212a}", "\u{17f}"] {
        assert_helper(&branches, false, input, false);
    }
}

#[test]
fn short_anchor_forces_fallback_and_later_branch_replaces_late_best() {
    let branches = [
        branch("sba", "ba", 1),
        branch("kqux", "qux", 1),
        branch("ssbazz", "ba", 2),
    ];
    for input in [
        "\u{212a}QUX --- \u{17f}BA",
        "SSBAZZ --- KQUX --- SBA",
        "SBA --- KQUX --- SSBAZZ",
        "ba ba ba invalid --- SSBAZZ",
        "qux ba qux ba",
    ] {
        assert_helper(&branches, false, input, false);
    }
}

#[test]
fn duplicate_anchor_fingerprints_force_fallback() {
    let branches = [
        branch("sabcdef", "abcdef", 1),
        branch("kkabcxyz", "abcxyz", 2),
        branch("ssabcdefghi", "abcdefghi", 2),
    ];
    for input in [
        "KKABCXYZ --- SABCDEF",
        "\u{17f}\u{17f}ABCDEFGHI SABCDEF",
        "abcxyz abcdef abcdefghi",
        "SABCDEFKKABCXYZSSABCDEFGHI",
    ] {
        assert_helper(&branches, false, input, false);
    }
}

#[test]
fn distinct_three_byte_anchors_are_a_real_teddy_control() {
    let branches = [
        branch("salpha", "alpha", 1),
        branch("kbravo", "bravo", 1),
        branch("ssdelta", "delta", 2),
    ];
    for input in [
        "",
        "\u{212a}BRAVO --- SALPHA",
        "SSDELTA SALPHA KBRAVO",
        "alpha bravo delta",
        "\u{17f}ALPHA \u{17f}\u{17f}DELTA",
    ] {
        assert_helper(&branches, true, input, false);
    }
}

#[test]
fn same_start_keeps_earlier_branch_even_when_later_match_is_longer() {
    let short = branch("sba", "ba", 1);
    let long = branch("sbakkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk", "ba", 1);
    let input = "\u{17f}BAKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK";
    for branches in [[short, long], [long, short]] {
        assert_helper(&branches, false, input, false);
        assert_helper(&branches, false, &format!("{input} {input}"), false);
    }
}

#[test]
fn full_literal_confirmation_extends_beyond_bounded_scanner() {
    let long: &'static str = Box::leak(format!("ksba{}", "k".repeat(4096)).into_boxed_str());
    let branches = [branch("ba", "ba", 0), branch(long, "ba", 2)];
    let input = format!("\u{212a}\u{17f}BA{}", "K".repeat(4096));
    let scanner = searcher(&branches, false);
    let best_start = input
        .find("BA")
        .expect("test fixture must compile or produce the expected match");
    let bounded_end = best_start + 2 * 4 + 2;
    assert!(bounded_end < input.len());
    assert_eq!(
        find_folded_prefix(input.as_bytes(), 0, &scanner, 0, None),
        Some((0, input.len()))
    );
    let truncated = &input[..bounded_end];
    assert_ne!(
        find_folded_prefix(truncated.as_bytes(), 0, &scanner, 0, None),
        Some((0, input.len()))
    );
}

#[test]
fn full_greedy_tail_extends_beyond_bound_and_empty_tail_is_rejected() {
    let branches = [branch("ba", "ba", 0), branch("ksba", "ba", 2)];
    for suffix in ["", "123456789", "\u{1f600}\u{301}42"] {
        let input = format!("\u{212a}\u{17f}BA{suffix}!");
        assert_helper(&branches, false, &input, true);
    }
    let input = format!("\u{212a}\u{17f}BA{}!", "123456789".repeat(4096));
    let scanner = searcher(&branches, false);
    assert_eq!(
        find_folded_prefix(input.as_bytes(), 0, &scanner, tail_mask(), Some(tail)),
        Some((0, input.len() - 1))
    );
    assert_eq!(scanner.count(input.as_bytes(), tail_mask(), Some(tail)), 1);
}

#[test]
fn four_byte_leading_scalars_and_heldout_prefix_lengths() {
    for length in [1, 2, 31, 32, 33, 63, 64, 65, 129] {
        let prefix = "\u{1f600}".repeat(length);
        let literal: &'static str =
            Box::leak(format!("{prefix}bakkkkkkkkkkkkkkkk").into_boxed_str());
        let branches = [
            branch("sba", "ba", 1),
            branch(literal, "ba", length),
            branch("kkqux", "qux", 2),
        ];
        for padding in [0, 1, 31, 32, 33, 63, 64, 65] {
            let input = format!("{}{prefix}BAKKKKKKKKKKKKKKKK --- SBA", "!".repeat(padding));
            assert_helper(&branches, false, &input, false);
        }
    }
}

#[test]
fn high_scalar_counts_allow_variable_width_kelvin_and_long_s_prefixes() {
    for length in [31, 32, 33, 63, 64, 65, 257] {
        let literal: &'static str =
            Box::leak(format!("{}ba{}", "ks".repeat(length), "s".repeat(128)).into_boxed_str());
        let branches = [branch("ba", "ba", 0), branch(literal, "ba", length * 2)];
        let scanner = searcher(&branches, false);
        let oracle = reference(&branches, false);
        for prefix in [
            "ks".repeat(length),
            "\u{212a}\u{17f}".repeat(length),
            "K\u{17f}".repeat(length),
        ] {
            let input = format!("{prefix}BA{}", "\u{17f}".repeat(128));
            assert_eq!(
                find_folded_prefix(input.as_bytes(), 0, &scanner, 0, None),
                oracle.find(&input).map(|m| (m.start(), m.end())),
                "length={length}"
            );
            assert_eq!(
                scanner.count(input.as_bytes(), 0, None),
                oracle.find_iter(&input).count()
            );
        }
    }
}

#[test]
fn many_branches_have_independent_leading_counts_and_anchor_lengths() {
    let branches = [
        branch("sba", "ba", 1),
        branch("kkqux", "qux", 2),
        branch("\u{3a3}de", "de", 1),
        branch("\u{1f600}\u{1f600}fghi", "fghi", 2),
        branch("\u{301}\u{301}\u{301}j", "j", 3),
        branch("ssmno", "mno", 2),
        branch("kkkkpqrstu", "pqrstu", 4),
    ];
    for input in [
        "\u{301}\u{301}\u{301}J --- SBA",
        "\u{1f600}\u{1f600}FGHI --- KKQUX --- SBA",
        "\u{3c2}DE --- \u{3c3}de --- \u{3a3}DE",
        "\u{17f}\u{17f}MNO KKKKPQRSTU SBA",
        "ba qux de fghi j mno pqrstu",
        "ssmnoKKQuxSBA",
    ] {
        assert_helper(&branches, false, input, false);
    }
}

#[test]
fn exhaustive_small_unicode_candidates_match_independent_oracle() {
    let branches = [
        branch("sba", "ba", 1),
        branch("kba", "ba", 1),
        branch("ssba", "ba", 2),
    ];
    let scanner = searcher(&branches, false);
    let oracle = reference(&branches, false);
    let alphabet = ["s", "\u{17f}", "k", "\u{212a}", "b", "a", "!"];
    for length in 0..=5 {
        for mut encoded in 0..alphabet.len().pow(length) {
            let mut input = String::new();
            for _ in 0..length {
                input.push_str(alphabet[encoded % alphabet.len()]);
                encoded /= alphabet.len();
            }
            for from in input.char_indices().map(|(at, _)| at).chain([input.len()]) {
                assert_eq!(
                    find_folded_prefix(input.as_bytes(), from, &scanner, 0, None),
                    oracle.find_at(&input, from).map(|m| (m.start(), m.end())),
                    "from={from}, {input:?}"
                );
            }
            assert_eq!(
                scanner.count(input.as_bytes(), 0, None),
                oracle.find_iter(&input).count(),
                "{input:?}"
            );
        }
    }
}

#[test]
fn punctuation_led_branches_match_unicode_variants_after_the_lead() {
    let single = [branch("<svg", "vg", 2)];
    let triple = [
        branch("<sba", "ba", 2),
        branch("-kqux", "qux", 2),
        branch("/ssde", "de", 3),
    ];
    let dense = format!("{}<\u{17f}VG", "<".repeat(300));
    for input in [
        "",
        "<",
        "<\u{17f}VG <svg <SVG",
        "<<svg<\u{17f}vg",
        "x<sv<svg12 <SVG\u{1f600}\u{301}!",
        "-\u{212a}QUX /\u{17f}SDE <SBA <sb -kqu",
        "--kqux//ssde<<sba/\u{17f}\u{17f}de42",
        dense.as_str(),
    ] {
        for with_tail in [false, true] {
            assert_helper(&single, false, input, with_tail);
            assert_helper(&triple, false, input, with_tail);
        }
    }
}

#[test]
fn no_match_and_last_branch_late_match_on_long_inputs() {
    let branches = [
        branch("sba", "ba", 1),
        branch("kqux", "qux", 1),
        branch("ssde", "de", 2),
    ];
    let scanner = searcher(&branches, false);
    let padding = "ba qux de !".repeat(16384);
    assert_eq!(
        find_folded_prefix(padding.as_bytes(), 0, &scanner, 0, None),
        None
    );
    let input = format!("{padding}\u{17f}\u{17f}DE");
    assert_eq!(
        find_folded_prefix(input.as_bytes(), 0, &scanner, 0, None),
        Some((padding.len(), input.len()))
    );
    assert_eq!(scanner.count(input.as_bytes(), 0, None), 1);
}

#[test]
fn public_find_captures_count_and_iteration_match_reference() {
    for input in [
        "",
        "BAKER --- SHERLOCK",
        "\u{17f}HERLOC\u{212a} HOLMES WATSON IRENE ADLER JOHN BAKER",
        "JohnBakerSherlockHolmes",
        "\u{3c3}\u{1f600}\u{301}SHERLOCK",
        "BakerBakerBAKER",
        "Sherloc Sherlock Holmesx",
    ] {
        assert_public(&Names, input);
    }
    for length in [31, 32, 33, 63, 64, 65] {
        let input = format!(
            "{}BAKER{} \u{17f}HERLOC\u{212a}",
            "\u{1f600}".repeat(length),
            "!".repeat(length)
        );
        assert_public(&Names, &input);
    }
}

#[test]
fn public_same_start_branch_priority_and_capture_participation() {
    for input in [
        "\u{17f}BAKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK",
        "KBA SBA",
        "SSBA SBA KBA",
        "\u{17f}\u{17f}BA \u{212a}BA",
    ] {
        assert_public(&Priority, input);
        assert_public(&LongFirst, input);
    }
    let input = "SBAKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK";
    assert!(
        Priority
            .captures(input)
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .is_some()
    );
    assert!(
        Priority
            .captures(input)
            .expect("test fixture must compile or produce the expected match")
            .get(2)
            .is_none()
    );
    assert!(
        LongFirst
            .find(input)
            .expect("test fixture must compile or produce the expected match")
            .len()
            > Priority
                .find(input)
                .expect("test fixture must compile or produce the expected match")
                .len()
    );
}

#[test]
fn exhaustive_small_public_matches_include_capture_groups_and_start_offsets() {
    let alphabet = ["s", "\u{17f}", "k", "\u{212a}", "b", "a", "!"];
    for length in 0..=4 {
        for mut encoded in 0..alphabet.len().pow(length) {
            let mut input = String::new();
            for _ in 0..length {
                input.push_str(alphabet[encoded % alphabet.len()]);
                encoded /= alphabet.len();
            }
            assert_public(&Priority, &input);
        }
    }
}

#[test]
fn public_unicode_simple_folding_does_not_expand_sharp_s() {
    for input in [
        "\u{212a}BA \u{17f}BA",
        "\u{3a3}BA \u{3c3}BA \u{3c2}BA",
        "\u{1f600}BA \u{301}BA",
        "\u{df}BA SSBA \u{1e9e}BA",
        "k\u{301}ba",
    ] {
        assert_public(&UnicodePublic, input);
    }
    assert!(UnicodePublic.find("\u{df}BA").is_none());
    assert!(UnicodePublic.find("\u{1e9e}BA").is_none());
}

#[test]
fn byte_mode_uses_ascii_folding_with_invalid_utf8_and_captures() {
    use regexity::bytes::Regex as _;

    let oracle = regex::bytes::RegexBuilder::new(ByteNames.as_str())
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for input in [
        b"".as_slice(),
        b"\xffBAKER\x80SHERLOCK",
        b"John\x00Baker",
        "\u{17f}HERLOC\u{212a} HOLMES BAKER".as_bytes(),
        b"\xf0\x9f\xffBaker\x80Holmes",
    ] {
        assert_eq!(
            ByteNames
                .find_iter(input)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            oracle
                .find_iter(input)
                .map(|m| m.range())
                .collect::<Vec<_>>()
        );
        assert_eq!(ByteNames.count(input), oracle.find_iter(input).count());
        for from in 0..=input.len() {
            assert_eq!(
                ByteNames.find_at(input, from).map(|m| m.range()),
                oracle.find_at(input, from).map(|m| m.range())
            );
            let ours = ByteNames.captures_at(input, from);
            let theirs = oracle.captures_at(input, from);
            assert_eq!(ours.is_some(), theirs.is_some());
            if let (Some(ours), Some(theirs)) = (ours, theirs) {
                for group in 0..ByteNames.captures_len() {
                    assert_eq!(
                        ours.get(group).map(|m| m.range()),
                        theirs.get(group).map(|m| m.range())
                    );
                }
            }
        }
    }
}
