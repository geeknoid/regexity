#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(HexRecord, r"\s*#[0-9]*\s0x([0-9a-f]*)\s.*", dialect = Rust);
regex!(
    BraceAlternatives,
    r"(?:\{<S>*\.{3}(?:[^{}]|<BRACES>)*\})",
    dialect = Rust
);
regex!(
    MixedFieldAlternatives,
    r#"\.(\w+)|\[(\d+)\]|\["([^"]+)"\]|\['([^']+)'\]"#,
    dialect = Rust
);
regex!(
    OtherBraceAlternatives,
    r"(?:\{<e>*\.{4}(?:[^{}]|<INNER>)*\})",
    dialect = Rust
);
regex!(
    OtherFieldAlternatives,
    r#":(\w+)|\{(\d+)\}|\{"([^"]+)"\}|\{'([^']+)'\}"#,
    dialect = Rust
);

#[test]
fn required_guard_order_and_implication_preserve_count() {
    fn check(matcher: &impl Regex<str>, samples: &[String]) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for sample in samples {
            assert_eq!(
                matcher.count(sample),
                reference.find_iter(sample).count(),
                "{}: {sample:?}",
                matcher.as_str()
            );
        }
    }
    let mut samples = Vec::new();
    for length in [0, 1, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257, 4096] {
        let padding = "a".repeat(length);
        samples.extend([
            padding.clone(),
            format!("{padding}..."),
            format!("{padding}<S"),
            format!("...{padding}{{<S>...tail}}"),
            format!("{padding}{{<S>..tail}}"),
            format!("{{<S>...{padding}}}{{<S>...λ<BRACES>}}"),
            format!("{padding}.λ[１２][42][\"é\"]['😀']"),
            format!("]{padding}['incomplete[42].word"),
            format!("}}{padding}:λ{{42}}{{\"é\"}}{{'😀'}}"),
            format!("{{<S>...{padding}}}...{{<S>...}}"),
            format!("....{padding}{{<e>....λ<INNER>}}{{<e>....}}"),
        ]);
    }
    check(&BraceAlternatives, &samples);
    check(&OtherBraceAlternatives, &samples);
    check(&MixedFieldAlternatives, &samples);
    check(&OtherFieldAlternatives, &samples);
}

fn assert_parity(haystack: &str) {
    assert_eq!(
        HexRecord.count(haystack),
        HexRecord.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn empty_runs_unicode_whitespace_and_newlines_are_preserved() {
    for (haystack, expected) in [
        ("# 0x ", 1),
        ("#12 0xabc tail", 1),
        ("\u{2003}\t#9\u{2003}0xdead\u{2003}value", 1),
        ("#12  0xabc tail", 0),
        ("#x 0xabc tail", 0),
        ("#12 0xAB tail", 0),
        ("#12 0xabc", 0),
        ("#12 0xabc tail\nignored", 1),
        ("#1 0xa one\n#2 0xb two", 2),
        ("\n#1\n0xa tail", 1),
    ] {
        assert_eq!(HexRecord.count(haystack), expected, "{haystack:?}");
        assert_parity(haystack);
    }
}

#[test]
fn captures_and_greedy_tail_remain_generic() {
    let captures = HexRecord
        .captures(" \u{2003}#42 0xdead rest\rvalue")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "dead"
    );
    assert_eq!(
        HexRecord
            .find(" \u{2003}#42 0xdead rest\rvalue")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        " \u{2003}#42 0xdead rest\rvalue"
    );
}

#[test]
fn dense_markers_and_long_runs_match_find_iteration() {
    let dense = format!(
        "{}#{} 0x{} value",
        "0x #x0x #123x0x ".repeat(16_384),
        "9".repeat(65_536),
        "a".repeat(65_536)
    );
    assert_parity(&dense);
    assert_eq!(HexRecord.count(&dense), 1);

    let lines = "#1 0xa x\n".repeat(8_192);
    assert_parity(&lines);
    assert_eq!(HexRecord.count(&lines), 8_192);
}

#[test]
fn randomized_candidate_streams_match_find_iteration() {
    let alphabet = [
        "0", "1", "9", "a", "f", "g", "x", "#", " ", "\t", "\u{2003}", "\n", "\r", "z",
    ];
    let mut state = 0x1319_8a2e_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..160 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(&haystack);
    }
}
