#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(FoldedRDigit, r"(?i)\b(R([0-9]))\b", dialect = Rust);
regex!(FoldedRDigitGo, r"(?i)\b(R([0-9]))\b", dialect = Go);
regex!(FoldedPair, r"(?i)\b((HC))\b", dialect = Rust);
regex!(
    OptionalWordPrefix,
    r"(?i)\b(?:Notice-)?KTS\b",
    dialect = Rust
);
regex!(RepeatedWordPrefix, r"(?i)\b(?:KTS-)?KTS\b", dialect = Rust);
regex!(
    MultiplePrefixWords,
    r"(?i)\b(?:KTS-extra-)?KTS\b",
    dialect = Rust
);
regex!(
    RepeatedProbeWord,
    r"(?i)\b(?:Notice-)?TTT\b",
    dialect = Rust
);

const SAMPLES: [&str; 12] = [
    "",
    "r1 R2 r3",
    "ér1 r2é é r3 é",
    "日r4 r5日 日 r6 日",
    "r7\u{301} r8",
    "\u{301}r9 r0",
    "hc HC Hc hC",
    "éhc hcé é hc é",
    "x\u{2003}HC\u{2003}y",
    "r1r2 hchc r1_ hc_",
    "aaaaé R1 aaaa\u{10348}hc\u{10348} hc",
    "\u{17f} R1 \u{212a} hc",
];

#[test]
fn folded_boundary_tokens_count_like_rust_regex_on_unicode_text() {
    let unicode = ::regex::Regex::new(r"(?i)\b(R([0-9]))\b")
        .expect("test fixture must compile or produce the expected match");
    let pair = ::regex::Regex::new(r"(?i)\b((HC))\b")
        .expect("test fixture must compile or produce the expected match");
    for sample in SAMPLES {
        assert_eq!(
            FoldedRDigit.count(sample),
            unicode.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            FoldedRDigitGo.count(sample),
            FoldedRDigitGo.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            FoldedPair.count(sample),
            pair.find_iter(sample).count(),
            "{sample:?}"
        );
    }
}

#[test]
fn optional_word_prefixes_preserve_count_without_changing_match_spans() {
    let optional = ::regex::Regex::new(r"(?i)\b(?:Notice-)?KTS\b")
        .expect("test fixture must compile or produce the expected match");
    let repeated = ::regex::Regex::new(r"(?i)\b(?:KTS-)?KTS\b")
        .expect("test fixture must compile or produce the expected match");
    let multiple = ::regex::Regex::new(r"(?i)\b(?:KTS-extra-)?KTS\b")
        .expect("test fixture must compile or produce the expected match");
    let repeated_probe = ::regex::Regex::new(r"(?i)\b(?:Notice-)?TTT\b")
        .expect("test fixture must compile or produce the expected match");
    for sample in [
        "",
        "Notice-KTS KTS notice-kts",
        "KTS-KTS KTS-extra-KTS KTS-extra-KTS-KTS",
        "xNotice-KTS Notice-KTSx éKTS KTSé",
        "Notice-\u{212a}T\u{17f} \u{212a}TS \u{212a}T\u{17f} Notice-KT\u{17f}",
        "KTS\u{301} \u{301}KTS Notice-\u{212a}T\u{17f}\u{301}",
        "_KTS KTS_ Notice_KTS Notice--KTS",
        "Notice-KTSNotice-KTS KTS-Notice-KTS",
    ] {
        assert_eq!(
            OptionalWordPrefix.count(sample),
            optional.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            RepeatedWordPrefix.count(sample),
            repeated.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            MultiplePrefixWords.count(sample),
            multiple.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            OptionalWordPrefix
                .find_iter(sample)
                .map(|found| found.as_str())
                .collect::<Vec<_>>(),
            optional
                .find_iter(sample)
                .map(|found| found.as_str())
                .collect::<Vec<_>>(),
            "{sample:?}"
        );
    }
    for padding in [0, 1, 15, 16, 30, 31, 32, 33, 63, 64, 65] {
        let sample = format!(
            "{} Notice-\u{212a}T\u{17f} {} Notice-KTS KTS-KTS KTS-extra-KTS Ttt TTTTT TTT TTTTTT",
            "x".repeat(padding),
            "bB".repeat(256)
        );
        assert_eq!(
            OptionalWordPrefix.count(&sample),
            optional.find_iter(&sample).count(),
            "padding {padding}"
        );
        assert_eq!(
            RepeatedProbeWord.count(&sample),
            repeated_probe.find_iter(&sample).count(),
            "repeated probe, padding {padding}"
        );
    }
    for near_misses in [3, 4, 5, 32] {
        let sample = format!(
            "KTS TTT {} Notice-\u{212a}T\u{17f} TTT KTS\u{301} TTT\u{301} Notice-KTS TTT",
            "xKTSy xTTTy ".repeat(near_misses),
        );
        assert_eq!(
            OptionalWordPrefix.count(&sample),
            optional.find_iter(&sample).count(),
            "fallback after {near_misses} near misses"
        );
        assert_eq!(
            RepeatedProbeWord.count(&sample),
            repeated_probe.find_iter(&sample).count(),
            "repeated probe fallback after {near_misses} near misses"
        );
    }
}
