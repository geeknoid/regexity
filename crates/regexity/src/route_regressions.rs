//! Public-operation witnesses for compiler route selection.

use alloc::vec::Vec;

use crate::Regex;

crate::regex!(Priority, r"(a|ab)");
crate::regex!(Nullable, r"((a?)*)((b?)*)c");
crate::regex!(WildcardChain, r"(.*a.*b)");
crate::regex!(WildcardClass, r"(.*[ab].*c)");
crate::regex!(BoundedRepeat, r"(a(b){1,3}c?z)");
crate::regex!(BoundedOnePass, r"(a(b){1,3}c?z)", force_backend = OnePass);
crate::regex!(SoftEnd, r"([ab]+)(b?)\Z", dialect = Pcre);

fn assert_oracle(matcher: &impl Regex, pattern: &str, haystacks: &[&str]) {
    let reference = ::regex::Regex::new(pattern).unwrap();
    for &haystack in haystacks {
        assert_eq!(
            matcher.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} {haystack:?}"
        );
        assert_eq!(
            matcher
                .find_iter(haystack)
                .map(|matched| (matched.start(), matched.end()))
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| (matched.start(), matched.end()))
                .collect::<Vec<_>>(),
            "{pattern:?} {haystack:?}"
        );
        for from in (0..=haystack.len()).filter(|&from| haystack.is_char_boundary(from)) {
            assert_eq!(
                matcher
                    .find_at(haystack, from)
                    .map(|matched| (matched.start(), matched.end())),
                reference
                    .find_at(haystack, from)
                    .map(|matched| (matched.start(), matched.end())),
                "{pattern:?} {haystack:?} from={from}"
            );
            assert_eq!(
                matcher.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{pattern:?} {haystack:?} from={from}"
            );
            assert_eq!(
                matcher.captures_at(haystack, from).map(|captures| {
                    captures
                        .iter()
                        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                        .collect::<Vec<_>>()
                }),
                reference.captures_at(haystack, from).map(|captures| {
                    captures
                        .iter()
                        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                        .collect::<Vec<_>>()
                }),
                "{pattern:?} {haystack:?} from={from}"
            );
        }
    }
}

#[test]
fn priority_and_nullable_repetitions_preserve_public_operations() {
    let haystacks = ["", "a", "ab", "abc", "aaabbc", "acbc", "xxc", "\u{e9}abc"];
    assert_oracle(&Priority, r"(a|ab)", &haystacks);
    assert_oracle(&Nullable, r"((a?)*)((b?)*)c", &haystacks);
}

#[test]
fn wildcard_chain_and_nonchain_preserve_capture_endpoints() {
    let haystacks = [
        "",
        "ab",
        "ac",
        "abc",
        "aabbcc",
        "xxaabyyb",
        "a\nb",
        "\u{e9}a\u{1f600}bc",
    ];
    assert_oracle(&WildcardChain, r"(.*a.*b)", &haystacks);
    assert_oracle(&WildcardClass, r"(.*[ab].*c)", &haystacks);
}

#[test]
fn bounded_onepass_repetitions_preserve_last_capture() {
    let haystacks = [
        "",
        "az",
        "abz",
        "abbz",
        "abbbcz",
        "abbbbz",
        "abczabbbz",
        "\u{e9}abbcz",
    ];
    assert_oracle(&BoundedRepeat, r"(a(b){1,3}c?z)", &haystacks);
    assert_oracle(&BoundedOnePass, r"(a(b){1,3}c?z)", &haystacks);
}

#[test]
fn soft_end_preserves_forward_spans_and_captures() {
    for (haystack, end) in [
        ("", None),
        ("ab", Some(2)),
        ("abb", Some(3)),
        ("ab\n", Some(2)),
        ("abb\r\n", None),
    ] {
        assert_eq!(
            SoftEnd
                .find(haystack)
                .map(|matched| (matched.start(), matched.end())),
            end.map(|end| (0, end)),
            "{haystack:?}"
        );
        assert_eq!(SoftEnd.is_match(haystack), end.is_some(), "{haystack:?}");
        assert_eq!(
            SoftEnd.count(haystack),
            usize::from(end.is_some()),
            "{haystack:?}"
        );
        assert_eq!(
            SoftEnd.captures(haystack).map(|captures| {
                captures
                    .iter()
                    .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                    .collect::<Vec<_>>()
            }),
            end.map(|end| alloc::vec![Some((0, end)), Some((0, end)), Some((end, end))]),
            "{haystack:?}"
        );
    }
}

#[cfg(feature = "unicode-script")]
#[test]
fn greek_script_runs_preserve_public_operations_at_utf8_boundaries() {
    crate::regex!(Greek, r"\p{Greek}+");
    crate::regex!(GreekPair, r"\p{Greek}{2,}");
    crate::regex!(GreekCps, r"\p{Greek}+", force_backend = Cps);
    crate::regex!(GreekPairCps, r"\p{Greek}{2,}", force_backend = Cps);
    let haystacks = [
        "",
        "ASCII",
        "\u{e9}\u{4e2d}\u{1f600}",
        "\u{3b1}",
        "\u{3b1}\u{3b2}",
        "\u{10140}\u{10141}",
        "\u{1d200}\u{1d201}",
        "x\u{3b1}\u{3b2}y\u{10140}\u{3b3}z",
        "\u{3b1}x\u{3b2}\u{3b3}\n\u{3b4}",
    ];
    assert_oracle(&Greek, r"\p{Greek}+", &haystacks);
    assert_oracle(&GreekPair, r"\p{Greek}{2,}", &haystacks);
    assert_oracle(&GreekCps, r"\p{Greek}+", &haystacks);
    assert_oracle(&GreekPairCps, r"\p{Greek}{2,}", &haystacks);
}
