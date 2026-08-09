#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Offset, r"[+-]\d+:?\d+$", dialect = Rust);
regex!(
    OffsetNfa,
    r"[+-]\d+:?\d+$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(Optional, r"[+-]\d+:?\d+x?$", dialect = Rust);
regex!(Nullable, r"(?:[+-]\d+:?\d+)?$", dialect = Rust);
regex!(Negated, r"[+-]\d+:?\d+[^x]$", dialect = Rust);
regex!(Folded, r"(?i)[+-]\d+:?\d+[a-z]$", dialect = Rust);
regex!(Multiline, r"(?m)[+-]\d+:?\d+$", dialect = Rust);
regex!(
    Version,
    r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(WordTail, r"\<[^\[\]]*\>$", dialect = Rust);
regex!(AsciiWordTail, r"(?-u:\<)[^\[\]]*(?-u:\>)$", dialect = Rust);
regex!(BoundaryTail, r"\<[^\[\]]*\b$", dialect = Rust);
regex!(NonBoundaryTail, r"\<[^\[\]]*\B$", dialect = Rust);
regex!(InternalBoundary, r"\<[^\[\]]*\>[ ]*$", dialect = Rust);
regex!(MultilineWords, r"(?m)\<[^\[\]]*\>$", dialect = Rust);
regex!(WordStartAtEnd, r"\<[^\[\]]*\<$", dialect = Rust);
regex!(ClassOps, r"[+-]\d+:?\d+[a-z&&[^x]]$", dialect = Rust);
regex!(
    NegatedAlternative,
    r"[+-]\d+:?\d+(?:[^a]|b)$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(NullableAlternative, r"[+-]\d+:?\d+(?:x|)$", dialect = Rust);
regex!(WordTailBytes, r"(?-u:\<[^\[\]]*\>$)", dialect = Rust, bytes);
regex!(OffsetBytes, r"(?-u:[+-]\d+:?\d+$)", dialect = Rust, bytes);
regex!(
    AsciiBytes,
    r"(?-u:[+-][0-9]+:?[0-9]+$)",
    dialect = Rust,
    bytes
);
regex!(
    Checkpoint,
    r"-CPT-([a-z0-9]+)-\d+M-(adamw|muon)-lr([0-9._eE+\-]+?)(?:-exp-muonlr([0-9._eE+\-]+))?-eval\.json$",
    dialect = Rust
);
regex!(
    HexPart,
    r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$",
    dialect = Rust
);
regex!(
    HexPartDfa,
    r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    HexPartMultiline,
    r"(?m)[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$",
    dialect = Rust
);

type Spans = Vec<(usize, usize)>;
type Captures = Vec<Vec<Option<(usize, usize)>>>;
type Case<T> = (
    &'static str,
    fn(&T) -> usize,
    fn(&T) -> bool,
    fn(&T) -> Spans,
    fn(&T, usize) -> Captures,
);

macro_rules! case {
    ($name:ident, $pattern:literal) => {
        (
            $pattern,
            |text| $name.count(text),
            |text| $name.is_match(text),
            |text| {
                $name
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text, groups| {
                $name
                    .captures_iter(text)
                    .map(|caps| {
                        (0..groups)
                            .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                            .collect()
                    })
                    .collect()
            },
        )
    };
}

fn samples() -> Vec<String> {
    let alphabet = ["+", "-", "1", ":", "x", "٣", "🦀", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    let suffixes = [
        "+12",
        "-12:34",
        "+١٢:٣٤",
        "-𝟙𝟚:𝟛𝟜",
        "+12x",
        "+12X",
        "+12é",
        "+12🦀",
        "+12\n",
        "+12\r\n",
        "+12\0",
        "+12\u{2028}",
        "_v123.45-release.6",
        "_v١٢٣.٤٥-release.٦",
        "<record>",
        "<é🦀٣>",
        "record",
        "élève٣",
        "record ",
        "record\n",
        "record🦀",
        "+12a",
        "+12b",
        "-CPT-a1-23M-adamw-lr1e-3-eval.json",
        "-CPT-a1-٢٣M-muon-lr0.1-exp-muonlr0.01-eval.json",
        "-CPT-a1-23M-adamw-lr1e-3-eval.json\n",
        "-CPT-a1-23M-adamw-lr1e-3-eval.jsonx",
        "-CPT-a1-23M-muon-lr0.1-eval.jsox",
        "adamw muon",
        "12345678-abcd-0123-4567-0123456789ab/part.0",
        "12345678-abcd-0123-4567-0123456789ab/part.123",
        "12345678-abcd-0123-4567-0123456789ab/part.1\n",
        "12345678-abcd-0123-4567-0123456789ab/part.1\r\n",
        "12345678-abcd-0123-4567-0123456789ab/part.٣",
        "12345678-abcd-0123-4567-0123456789ab/part.1é",
        "12345678-abcd-0123-4567-0123456789ab/part.",
        "12345678-abcd-0123-4567-0123456789az/part.1",
    ];
    for length in [0, 16, 256, 257, 1024, 4096, 4097] {
        for suffix in suffixes {
            samples.push(format!("{}{}", "~".repeat(length), suffix));
        }
    }
    samples
}

pub(crate) fn bounded_string_screens() -> usize {
    let cases: [Case<str>; 22] = [
        case!(
            HexPart,
            r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$"
        ),
        case!(
            HexPartDfa,
            r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$"
        ),
        case!(
            HexPartMultiline,
            r"(?m)[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$"
        ),
        case!(
            Checkpoint,
            r"-CPT-([a-z0-9]+)-\d+M-(adamw|muon)-lr([0-9._eE+\-]+?)(?:-exp-muonlr([0-9._eE+\-]+))?-eval\.json$"
        ),
        case!(Offset, r"[+-]\d+:?\d+$"),
        case!(OffsetNfa, r"[+-]\d+:?\d+$"),
        case!(Optional, r"[+-]\d+:?\d+x?$"),
        case!(Nullable, r"(?:[+-]\d+:?\d+)?$"),
        case!(Negated, r"[+-]\d+:?\d+[^x]$"),
        case!(Folded, r"(?i)[+-]\d+:?\d+[a-z]$"),
        case!(Multiline, r"(?m)[+-]\d+:?\d+$"),
        case!(Version, r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$"),
        case!(WordTail, r"\<[^\[\]]*\>$"),
        case!(AsciiWordTail, r"(?-u:\<)[^\[\]]*(?-u:\>)$"),
        case!(BoundaryTail, r"\<[^\[\]]*\b$"),
        case!(NonBoundaryTail, r"\<[^\[\]]*\B$"),
        case!(InternalBoundary, r"\<[^\[\]]*\>[ ]*$"),
        case!(MultilineWords, r"(?m)\<[^\[\]]*\>$"),
        case!(WordStartAtEnd, r"\<[^\[\]]*\<$"),
        case!(ClassOps, r"[+-]\d+:?\d+[a-z&&[^x]]$"),
        case!(NegatedAlternative, r"[+-]\d+:?\d+(?:[^a]|b)$"),
        case!(NullableAlternative, r"[+-]\d+:?\d+(?:x|)$"),
    ];
    let samples = samples();
    let mut screens = 0;
    for (pattern, count, is_match, spans, captures) in cases {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for text in &samples {
            let expected: Spans = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(text), expected.len(), "Count {pattern} on {text:?}");
            assert_eq!(
                is_match(text),
                reference.is_match(text),
                "{pattern} on {text:?}"
            );
            assert_eq!(spans(text), expected, "Find {pattern} on {text:?}");
            let expected: Captures = reference
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(
                captures(text, reference.captures_len()),
                expected,
                "Captures {pattern} on {text:?}"
            );
            screens += 1;
        }
    }
    screens
}

pub(crate) fn bounded_byte_screens() -> usize {
    let cases: [Case<[u8]>; 3] = [
        case!(OffsetBytes, r"(?-u:[+-]\d+:?\d+$)"),
        case!(AsciiBytes, r"(?-u:[+-][0-9]+:?[0-9]+$)"),
        case!(WordTailBytes, r"(?-u:\<[^\[\]]*\>$)"),
    ];
    let mut samples: Vec<_> = samples().into_iter().map(String::into_bytes).collect();
    samples.extend([
        b"\xff+12".to_vec(),
        b"+12\x80".to_vec(),
        b"+\xff12".to_vec(),
        b"+12:\xff34".to_vec(),
        b"\xff".to_vec(),
    ]);
    let mut screens = 0;
    for (pattern, count, is_match, spans, captures) in cases {
        let reference = regex::bytes::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for bytes in &samples {
            let expected: Spans = reference
                .find_iter(bytes)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(bytes), expected.len(), "Count {pattern} on {bytes:?}");
            assert_eq!(
                is_match(bytes),
                reference.is_match(bytes),
                "{pattern} on {bytes:?}"
            );
            assert_eq!(spans(bytes), expected, "Find {pattern} on {bytes:?}");
            let expected: Captures = reference
                .captures_iter(bytes)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(
                captures(bytes, reference.captures_len()),
                expected,
                "Captures {pattern} on {bytes:?}"
            );
            screens += 1;
        }
    }
    screens
}

#[test]
fn end_anchored_count_preserves_terminal_and_nullable_semantics() {
    // Eight symbols at lengths 0..=3, plus 37 suffixes at seven padding lengths.
    let short_samples = 1 + 8 + 64 + 512;
    let suffix_samples = 7 * 37;
    // The 22 string and three byte patterns share these samples; bytes add five.
    assert_eq!(
        bounded_string_screens(),
        22 * (short_samples + suffix_samples)
    );
    assert_eq!(
        bounded_byte_screens(),
        3 * (short_samples + suffix_samples + 5)
    );
}

regex!(LongAlphaDotEnd, r"[A-Za-z]{64}.{4}$", dialect = Rust);
regex!(
    OptionalCollateEndRust,
    r"((?: COLLATE.*)?)$",
    dialect = Rust
);
regex!(
    OptionalCollateEndPcre,
    r"((?: COLLATE.*)?)$",
    dialect = Pcre
);
regex!(SkinsWordEnd, r"skins/(\w+)/?$", dialect = Rust);
regex!(
    AnchoredBoundedLazyDfa,
    r"^.{0,80}(?:alpha|beta|gamma|delta|epsilon|zeta|eta|theta)",
    dialect = Rust
);

#[test]
fn end_anchored_dfa_and_prefixed_run_shortcuts_preserve_parity() {
    let alpha_dot_ref = regex::Regex::new(r"[A-Za-z]{64}.{4}$").expect("valid reference regex");
    let collate_ref = regex::Regex::new(r"((?: COLLATE.*)?)$").expect("valid reference regex");
    let skins_ref = regex::Regex::new(r"skins/(\w+)/?$").expect("valid reference regex");
    let anchored_ref =
        regex::Regex::new(r"^.{0,80}(?:alpha|beta|gamma|delta|epsilon|zeta|eta|theta)")
            .expect("valid reference regex");

    for text in [
        String::new(),
        "\n".to_owned(),
        "a".repeat(256),
        format!("{}1234", "a".repeat(64)),
        format!("{}123\n", "a".repeat(64)),
        format!("{}1234\n", "a".repeat(64)),
        format!("{}1234", "a".repeat(200)),
        format!("{} COLLATE foo", "x".repeat(100)),
        format!("{} COLLATE foo\n", "x".repeat(100)),
        format!("{}skins/{}", "x".repeat(100), "a".repeat(200)),
        format!("{}skins/{}/", "x".repeat(100), "a".repeat(200)),
        format!("{}skins/{}!", "x".repeat(100), "a".repeat(200)),
        format!("{}alpha", "x".repeat(79)),
        format!("{}alpha", "x".repeat(80)),
        format!("{}alpha", "x".repeat(81)),
        format!("{}\nalpha", "x".repeat(10)),
    ] {
        assert_eq!(
            LongAlphaDotEnd.count(&text),
            alpha_dot_ref.find_iter(&text).count(),
            "LongAlphaDotEnd on {text:?}"
        );
        assert_eq!(
            OptionalCollateEndRust.count(&text),
            collate_ref.find_iter(&text).count(),
            "OptionalCollateEndRust on {text:?}"
        );
        // PCRE `$` matches both before a trailing `\n` and at EOF.
        let pcre_spans: Vec<_> = OptionalCollateEndPcre
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        let pcre_expected = 1 + usize::from(text.ends_with('\n'));
        assert_eq!(
            OptionalCollateEndPcre.count(&text),
            pcre_spans.len(),
            "OptionalCollateEndPcre count vs find_iter {pcre_spans:?} on {text:?}"
        );
        assert_eq!(
            OptionalCollateEndPcre.count(&text),
            pcre_expected,
            "OptionalCollateEndPcre (spans={pcre_spans:?}) on {text:?}"
        );
        assert_eq!(
            SkinsWordEnd.count(&text),
            skins_ref.find_iter(&text).count(),
            "SkinsWordEnd on {text:?}"
        );
        assert_eq!(
            AnchoredBoundedLazyDfa.count(&text),
            anchored_ref.find_iter(&text).count(),
            "AnchoredBoundedLazyDfa on {text:?}"
        );
    }
}
