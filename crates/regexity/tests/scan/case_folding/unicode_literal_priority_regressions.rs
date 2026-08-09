#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::regex_creation_in_loops,
    reason = "integration test assertions and independently constructed reference engines"
)]

use regexity::_private::helpers::{CiFoldedLiteralSet, Prefilter};
use regexity::{Regex, regex};

regex!(LongFirst, r"(?i:ss|s)", dialect = Rust);
regex!(ShortFirst, r"(?i:s|ss)", dialect = Rust);
regex!(HiddenLong, r"(?i:sssss|ssss)", dialect = Rust);
regex!(LongBoundary, r"(?i:\b(?:ss|s)\b)", dialect = Rust);
regex!(ShortBoundary, r"(?i:\b(?:s|ss)\b)", dialect = Rust);
regex!(HiddenBoundary, r"(?i:\b(?:sssss|ssss)\b)", dialect = Rust);
regex!(
    WideLongS,
    r"(?i:s000|s001|s002|s003|s004|s005|s006|s007|s008|s009|s010|s011|s012|s013|s014|s015|s016|s017|s018|s019|s020|s021|s022|s023|s024|s025|s026|s027|s028|s029|s030|s031|s032)",
    dialect = Rust
);
regex!(
    WideKelvin,
    r"(?i:k000|k001|k002|k003|k004|k005|k006|k007|k008|k009|k010|k011|k012|k013|k014|k015|k016|k017|k018|k019|k020|k021|k022|k023|k024|k025|k026|k027|k028|k029|k030|k031|k032)",
    dialect = Rust
);
regex!(
    OriginalUnicode,
    r"(?i:\u{017f}000|\u{212a}000)",
    dialect = Rust
);
regex!(BytePriority, r"(?i:ss|s)", bytes, dialect = Rust);

#[cfg(regexity_backend)]
#[test]
fn requested_simd_backend_is_selected() {
    let selected = regexity::_private::helpers::selected_backend_name();
    #[cfg(regexity_backend = "scalar")]
    assert_eq!(selected, "scalar");
    #[cfg(regexity_backend = "sse2")]
    assert_eq!(selected, "sse2");
    #[cfg(all(regexity_backend = "native", target_arch = "x86_64"))]
    assert_eq!(
        selected,
        if std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "sse2"
        }
    );
}

fn literal_pattern(patterns: &[&str]) -> String {
    format!(
        "(?i:{})",
        patterns
            .iter()
            .map(|pattern| regex::escape(pattern))
            .collect::<Vec<_>>()
            .join("|")
    )
}

#[track_caller]
fn assert_helper_parity(set: &CiFoldedLiteralSet, reference: &regex::Regex, text: &str) {
    let expected = reference
        .find_iter(text)
        .map(|matched| (matched.start(), matched.end()))
        .collect::<Vec<_>>();
    let mut actual = Vec::new();
    let mut from = 0;
    while let Some(span) = set.find_for_count(text.as_bytes(), from) {
        assert!(span.1 > from, "nonempty literals must make progress");
        actual.push(span);
        from = span.1;
    }
    assert_eq!(actual, expected, "{text:?}");
    assert_eq!(set.count(text.as_bytes()), expected.len(), "{text:?}");
    for from in text
        .char_indices()
        .map(|(offset, _)| offset)
        .chain([text.len(), text.len() + 1])
    {
        let expected = (from <= text.len())
            .then(|| reference.find_at(text, from))
            .flatten()
            .map(|matched| (matched.start(), matched.end()));
        assert_eq!(
            set.find(text.as_bytes(), from),
            expected,
            "{text:?} at {from}"
        );
    }
}

#[track_caller]
fn assert_public_parity<R: Regex>(ours: &R, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .find_iter(text)
        .map(|matched| (matched.start(), matched.end()))
        .collect::<Vec<_>>();
    assert_eq!(
        ours.find(text)
            .map(|matched| (matched.start(), matched.end())),
        expected.first().copied(),
        "{pattern:?} on {text:?}"
    );
    assert_eq!(
        ours.find_iter(text)
            .map(|matched| (matched.start(), matched.end()))
            .collect::<Vec<_>>(),
        expected,
        "{pattern:?} on {text:?}"
    );
    assert_eq!(ours.count(text), expected.len(), "{pattern:?} on {text:?}");
}

#[test]
fn same_start_unicode_recovery_preserves_original_branch_priority() {
    for (patterns, span, count) in [(["ss", "s"], (0, 3, 0), 1), (["s", "ss"], (0, 1, 0), 2)] {
        let set = CiFoldedLiteralSet::new(&patterns, false);
        assert_eq!(
            set.find_pattern_for_count("s\u{017f}".as_bytes(), 0),
            Some(span)
        );
        assert_eq!(set.count("s\u{017f}".as_bytes()), count);
        let reference = regex::Regex::new(&literal_pattern(&patterns))
            .expect("test fixture must compile or produce the expected match");
        for text in [
            "",
            "x",
            "s\u{017f}",
            "\u{017f}s",
            "s\u{017f} ss s",
            "xss\u{017f}",
        ] {
            assert_helper_parity(&set, &reference, text);
        }
    }
}

#[test]
fn unicode_after_fast_fingerprint_does_not_hide_the_longer_branch() {
    let patterns = ["sssss", "ssss"];
    let reference = regex::Regex::new(&literal_pattern(&patterns))
        .expect("test fixture must compile or produce the expected match");
    for mode in 0..3 {
        let set = match mode {
            0 => CiFoldedLiteralSet::new(&patterns, false),
            1 => CiFoldedLiteralSet::new(&patterns, true),
            _ => CiFoldedLiteralSet::new_stable_teddy(&patterns),
        };
        for padding in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
            let text = format!("{}ssss\u{017f}{} ssss", "!".repeat(padding), "!".repeat(96));
            assert_eq!(
                set.find_pattern_for_count(text.as_bytes(), 0),
                Some((padding, padding + 6, 0))
            );
            assert_helper_parity(&set, &reference, &text);
        }
    }
}

#[test]
fn rare_recovery_handles_multiple_widened_scalars_without_a_widened_bound() {
    for patterns in [["sssss", "ssss"], ["kkkkk", "kkkk"], ["sskkss", "sskk"]] {
        let reference = regex::Regex::new(&literal_pattern(&patterns))
            .expect("test fixture must compile or produce the expected match");
        for prefer_teddy in [false, true] {
            let set = CiFoldedLiteralSet::new(&patterns, prefer_teddy);
            for text in [
                "s\u{017f}\u{017f}\u{017f}\u{017f}",
                "k\u{212a}\u{212a}\u{212a}\u{212a}",
                "s\u{017f}\u{212a}k\u{017f}s",
                "!!s\u{017f}\u{017f}\u{017f}\u{017f} ssss",
            ] {
                assert_helper_parity(&set, &reference, text);
            }
        }
    }
}

#[test]
fn capped_expansion_preserves_long_s_kelvin_and_original_unicode_literals() {
    for width in [31, 32, 33, 64] {
        for (literal, folded) in [
            ("s", "\u{017f}"),
            ("k", "\u{212a}"),
            ("\u{017f}", "S"),
            ("\u{212a}", "K"),
        ] {
            let owned = (0..width)
                .map(|index| format!("{literal}{index:03}"))
                .collect::<Vec<_>>();
            let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
            let reference = regex::Regex::new(&literal_pattern(&patterns))
                .expect("test fixture must compile or produce the expected match");
            let prefilter = Prefilter::new(&patterns, true);
            for prefer_teddy in [false, true] {
                let set = CiFoldedLiteralSet::new(&patterns, prefer_teddy);
                for text in [
                    String::new(),
                    "!!!".to_owned(),
                    format!("{folded}000"),
                    format!("!!{folded}{:03} {literal}000", width - 1),
                    format!("{folded}999"),
                    format!("{} {folded}000", "!".repeat(65)),
                ] {
                    if let Some(found) = reference.find(&text) {
                        let candidate = prefilter.find(text.as_bytes(), 0);
                        assert!(
                            candidate.is_some_and(|offset| offset <= found.start()),
                            "lost candidate for width={width}, {patterns:?} on {text:?}"
                        );
                    }
                    assert_helper_parity(&set, &reference, &text);
                }
            }
        }
    }
}

#[test]
fn public_priority_and_boundary_operations_match_regex() {
    for text in [
        "",
        "!",
        "s\u{017f}",
        "\u{017f}s",
        "s\u{017f} s ssss\u{017f}",
        "xs\u{017f}x s\u{017f}! \u{017f}\u{017f}",
        "ssss\u{017f} ssss sssss",
    ] {
        assert_public_parity(&LongFirst, r"(?i:ss|s)", text);
        assert_public_parity(&ShortFirst, r"(?i:s|ss)", text);
        assert_public_parity(&HiddenLong, r"(?i:sssss|ssss)", text);
        assert_public_parity(&LongBoundary, r"(?i:\b(?:ss|s)\b)", text);
        assert_public_parity(&ShortBoundary, r"(?i:\b(?:s|ss)\b)", text);
        assert_public_parity(&HiddenBoundary, r"(?i:\b(?:sssss|ssss)\b)", text);
    }
}

#[test]
fn public_wide_and_original_unicode_literals_match_regex() {
    let long_s = (0..33)
        .map(|index| format!("s{index:03}"))
        .collect::<Vec<_>>();
    let kelvin = (0..33)
        .map(|index| format!("k{index:03}"))
        .collect::<Vec<_>>();
    let long_s_refs = long_s.iter().map(String::as_str).collect::<Vec<_>>();
    let kelvin_refs = kelvin.iter().map(String::as_str).collect::<Vec<_>>();
    for text in [
        "",
        "!!!",
        "\u{017f}000",
        "\u{212a}000",
        "S032 K032 \u{017f}000 \u{212a}000",
        "\u{017f}999 \u{212a}999",
    ] {
        assert_public_parity(&WideLongS, &literal_pattern(&long_s_refs), text);
        assert_public_parity(&WideKelvin, &literal_pattern(&kelvin_refs), text);
        assert_public_parity(&OriginalUnicode, r"(?i:\u{017f}000|\u{212a}000)", text);
    }
}

#[test]
fn byte_mode_keeps_ascii_folding_and_malformed_input_semantics() {
    use regexity::bytes::Regex as _;

    let reference = regex::bytes::Regex::new(r"(?i-u:ss|s)")
        .expect("test fixture must compile or produce the expected match");
    for text in [
        b"".as_slice(),
        b"s\xffS",
        b"\xffss\xc0s",
        b"\xc5\xbfss",
        b"s\xc5\xbf",
        b"\xe2\x84\xaa",
    ] {
        let expected = reference
            .find_iter(text)
            .map(|matched| (matched.start(), matched.end()))
            .collect::<Vec<_>>();
        assert_eq!(
            BytePriority
                .find(text)
                .map(|matched| (matched.start(), matched.end())),
            expected.first().copied()
        );
        assert_eq!(
            BytePriority
                .find_iter(text)
                .map(|matched| (matched.start(), matched.end()))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(BytePriority.count(text), expected.len());
    }
}
