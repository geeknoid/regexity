//! Independent contract tests for bounded runtime helper candidates.

use regexity::_private::helpers::{LiteralSet, scan_to};
use regexity::{Regex, regex};

regex!(
    CompactContract,
    r"([ab]{20})(z?)\z",
    force_backend = OnePass
);

regex!(LineStart, r"(?m:^)", force_backend = OnePass);
regex!(EndOfInput, r"a\z", force_backend = OnePass);
regex!(
    GatedAcceptance,
    r"(?-u:\bfoo(?:d\b|\b))",
    force_backend = OnePass
);

#[test]
fn native_onepass_context_and_end_of_input() {
    fn check<R: Regex>(matcher: &R) {
        let pattern = matcher.as_str();
        let oracle = regex::Regex::new(pattern).expect("context oracle");
        for text in [
            "", "a", "ax", "\n", "_", "A\nx", "foo", "food ", "foobar", "é\nfoo",
        ] {
            for at in (0..=text.len()).filter(|&at| text.is_char_boundary(at)) {
                assert_eq!(
                    matcher.find_at(text, at).map(|m| (m.start(), m.end())),
                    oracle.find_at(text, at).map(|m| (m.start(), m.end())),
                    "{pattern}: {text:?} at {at}"
                );
            }
        }
    }
    check(&LineStart);
    check(&EndOfInput);
    check(&GatedAcceptance);
}

#[test]
fn onepass_generated_native_walk_matches_anchored_oracle() {
    let oracle =
        regex::bytes::Regex::new(r"\A([ab]{20})(z?)\z").expect("fixed ASCII oracle pattern");
    let mut haystacks = vec![
        Vec::new(),
        vec![b'a'; 19],
        vec![b'a'; 20],
        vec![b'a'; 21],
        vec![b'b'; 20],
        b"ababababababababababz".to_vec(),
        b"xababababababababababz".to_vec(),
        b"ababababababababababzz".to_vec(),
        b"abababababababababab\n".to_vec(),
    ];
    let mut non_ascii = vec![b'a'; 20];
    non_ascii[10] = 0xFF;
    haystacks.push(non_ascii);
    for bytes in haystacks {
        for at in (0..=bytes.len() + 1).chain([usize::MAX]) {
            let expected = bytes.get(at..).is_some_and(|tail| oracle.is_match(tail));
            assert_eq!(
                __regexity_compactcontract::walk(&bytes, at).is_some(),
                expected,
                "bytes={bytes:?}, at={at}"
            );
        }
    }
}

#[test]
fn scan_to_stop_sets_and_offsets_match_scalar_search() {
    for stops in [
        &b""[..],
        &b"a"[..],
        &b"ab"[..],
        &b"abc"[..],
        &b"abcd"[..],
        &b"aaaa"[..],
        &[0, 0xFF][..],
    ] {
        for bytes in [
            &b""[..],
            &b"a"[..],
            &b"xxxxx"[..],
            &b"dxcxbxa"[..],
            &b"aabcd"[..],
            &[0xFF, b'x', 0][..],
        ] {
            for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
                let expected = bytes
                    .iter()
                    .enumerate()
                    .find(|(at, byte)| *at >= from && stops.contains(byte))
                    .map_or(bytes.len(), |(at, _)| at);
                assert_eq!(
                    scan_to(bytes, from, stops),
                    expected,
                    "bytes={bytes:?}, stops={stops:?}, from={from}"
                );
            }
        }
    }
}

fn decimal_set() -> LiteralSet {
    let patterns: Vec<String> = (0..32)
        .rev()
        .map(|value| format!("item{value:03}x"))
        .collect();
    let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
    LiteralSet::new(&refs, false)
}

#[test]
fn decimal_truncated_fixed_width_prefixes() {
    let set = decimal_set();
    for bytes in [
        &b""[..],
        &b"item"[..],
        &b"item0"[..],
        &b"item00"[..],
        &b"item000"[..],
        &b"itemitem"[..],
        &b"item0item"[..],
        &b"xxitem00"[..],
    ] {
        for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
            assert_eq!(set.find_pattern(bytes, from), None, "{bytes:?} from={from}");
            assert_eq!(set.find(bytes, from), None, "{bytes:?} from={from}");
        }
        assert_eq!(set.count(bytes), 0, "{bytes:?}");
    }
    for cut in 0..8 {
        let mut bytes = b"item031x--".to_vec();
        bytes.extend_from_slice(&b"item000x"[..cut]);
        assert_eq!(set.find_pattern(&bytes, 0), Some((0, 8, 0)));
        assert_eq!(set.find_pattern(&bytes, 8), None);
        assert_eq!(set.count(&bytes), 1, "cut={cut}");
    }
}

#[test]
fn decimal_rejections_preserve_later_valid_matches() {
    let set = decimal_set();
    for rejected in [
        "item999x", "item032x", "item-01x", "item0a1x", "item001y", "itemitem",
    ] {
        let bytes = format!("{rejected}item001xitem000x");
        let start = rejected.len();
        assert_eq!(
            set.find_pattern(bytes.as_bytes(), 0),
            Some((start, start + 8, 30)),
            "{rejected}"
        );
        assert_eq!(
            set.find_pattern(bytes.as_bytes(), start + 1),
            Some((start + 8, start + 16, 31)),
            "{rejected}"
        );
        assert_eq!(set.count(bytes.as_bytes()), 2, "{rejected}");
    }
}
