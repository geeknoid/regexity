#![allow(missing_docs, reason = "integration tests")]

use regexity::{Regex, regex};

regex!(Pair, "az");
regex!(Triple, "aza");
regex!(Longer, "abracadabra");
regex!(Bordered, "abab");
regex!(Utf8, "éΩ");
regex!(Pairs, "ab|bc|aa|ba|az|xy|yx|01|12|23|34|45|56|67|78|89");
regex!(CapturedLoop, r"^((?:a|aa)+)x");
regex!(NullablePrefix, r"^(a?b)x");
regex!(AnchoredAlternation, r"^(a|b+)x");

fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystack: &str) {
    let expected = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        compiled.count(haystack),
        expected.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        compiled.find_iter(haystack).count(),
        compiled.count(haystack),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn initial_probe_preserves_earlier_and_overlapping_matches() {
    for padding in [
        0, 1, 15, 31, 32, 63, 64, 127, 128, 511, 512, 1023, 1024, 65536,
    ] {
        let prefix = "-".repeat(padding);
        for body in ["", "zzazaazaz", "abababab", "abracadabracadabra", "éΩéΩé"] {
            let haystack = format!("{prefix}{body}");
            assert_parity(Pair, "az", &haystack);
            assert_parity(Triple, "aza", &haystack);
            assert_parity(Longer, "abracadabra", &haystack);
            assert_parity(Bordered, "abab", &haystack);
            assert_parity(Utf8, "éΩ", &haystack);
        }
    }
}

#[test]
fn generated_pair_count_agrees_with_search_across_blocks() {
    for padding in 0..65 {
        for repetitions in [0, 1, 2, 16, 129] {
            let haystack = format!(
                "{}{}",
                "-".repeat(padding),
                "aabcbazxyx0123456789Ωé".repeat(repetitions)
            );
            assert_parity(
                Pairs,
                "ab|bc|aa|ba|az|xy|yx|01|12|23|34|45|56|67|78|89",
                &haystack,
            );
        }
    }
}

#[test]
fn repeated_probe_switches_to_dense_search_without_recounting() {
    let finder = regexity::Substring::new(b"abz");
    for dense in ["abz".repeat(128), "zzzzabz".repeat(128)] {
        let sparse = format!("abz{}abz{}", "-".repeat(1024), "-".repeat(1024));
        let haystack = format!("{sparse}{dense}");
        assert_eq!(
            finder.count_with_byte_probe(haystack.as_bytes(), 3, b'z', 2),
            regex::Regex::new("abz")
                .unwrap()
                .find_iter(&haystack)
                .count(),
        );
    }
}

#[test]
fn anchored_first_character_guard_preserves_nullable_prefixes_and_captures() {
    for haystack in ["", "x", "ax", "bx", "abx", "bbx", "aax", "aaax", "éaax"] {
        assert_parity(CapturedLoop, r"^((?:a|aa)+)x", haystack);
        assert_parity(NullablePrefix, r"^(a?b)x", haystack);
        assert_parity(AnchoredAlternation, r"^(a|b+)x", haystack);
    }
    let late = format!("{}aax", "-".repeat(65536));
    assert_parity(CapturedLoop, r"^((?:a|aa)+)x", &late);
    let captured = CapturedLoop.captures("aaax").unwrap();
    assert_eq!(captured.get(1).unwrap().as_str(), "aaa");
}
