#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(PairBeforeClass, r"ab|[abλ]", dialect = Rust);
regex!(CapturedPair, r"(xy)|([xyδ])", dialect = Rust);
regex!(
    UnicodeLineBreaks,
    r"\r\n|[\r\n\u2028\u2029]",
    dialect = Rust
);
regex!(AsciiPair, r"pq|[pqr]", dialect = Rust);
regex!(SelfOverlappingPair, r"aa|[abλ]", dialect = Rust);
regex!(MissingPairMember, r"ab|[aλ]", dialect = Rust);
regex!(DisjointClassWords, r"[qx]|cab|def", dialect = Rust);
regex!(
    CapturedDisjointClassWords,
    r"(cab)|([qx])|(def)",
    dialect = Rust
);
regex!(DisjointSelfOverlap, r"[qxyz]|aba", dialect = Rust);
regex!(DisjointNarrowStarts, r"[#]|olive|brass", dialect = Rust);
regex!(CompetingClassLiterals, r"[qx]|abc|bcd", dialect = Rust);
regex!(CssSeparators, r"[\t\n\f\r ,]|\/\*", dialect = Rust);
regex!(CssDirectives, r"[=]|url\(|@import", dialect = Rust);
regex!(EncodedApostrophes, r"'|&quot;|&apos;", dialect = Rust);
regex!(EncodedQuotes, r#"["']|&quot;|&apos;"#, dialect = Rust);
regex!(
    LeadingPathAlternatives,
    r"node_modules|astro[/\\]dist",
    dialect = Rust
);
regex!(
    LeadingHeldOutPaths,
    r"cobalt|ivory[/+-]stem",
    dialect = Rust
);
regex!(LeadingPrefixes, r"maple|cedar|cedars", dialect = Rust);
regex!(LeadingOverlapFallback, r"cab|abc|abd", dialect = Rust);
regex!(InitialPunctuation, r"[\x00-\x1f\x7f ]|^<", dialect = Rust);
regex!(InitialDifferentAscii, r"[ab]|\Ax", dialect = Rust);
regex!(InitialCapturedUnicode, r"(^λ)|([βγ])", dialect = Rust);
regex!(InitialOverlap, r"[aλ]|^λ", dialect = Rust);
regex!(InitialNegatedClass, r"[^ab]|^a", dialect = Rust);
regex!(InitialMultilineFallback, r"(?m)[ab]|^x", dialect = Rust);
regex!(InitialLongFallback, r"[ab]|^xy", dialect = Rust);
regex!(InitialEmptyFallback, r"[ab]|^", dialect = Rust);

fn parity(matcher: &impl Regex<str>, samples: &[String]) {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        assert_eq!(
            matcher.count(text),
            reference.find_iter(text).count(),
            "{}: {text:?}",
            matcher.as_str()
        );
    }
}

#[test]
fn initial_class_counts_preserve_overlap_unicode_and_absolute_anchors() {
    let mut samples = vec![String::new()];
    let pieces = ["a", "b", "x", "y", "λ", "β", "γ", "<", " ", "\0", "\n"];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    for length in [15, 16, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            format!("<{}<", "a β\n".repeat(length)),
            format!("λ{}λ", "βa".repeat(length)),
            format!("{}x", "z".repeat(length)),
            format!("{}x\nx", "λ".repeat(length)),
        ]);
    }
    parity(&InitialPunctuation, &samples);
    parity(&InitialDifferentAscii, &samples);
    parity(&InitialCapturedUnicode, &samples);
    parity(&InitialOverlap, &samples);
    parity(&InitialNegatedClass, &samples);
    parity(&InitialMultilineFallback, &samples);
    parity(&InitialLongFallback, &samples);
    parity(&InitialEmptyFallback, &samples);
}

#[test]
fn disjoint_class_literals_preserve_counts_and_literal_overlap() {
    let pieces = [
        "q",
        "x",
        "cab",
        "def",
        "ab",
        "aba",
        "bcd",
        "/*",
        " ",
        "\t",
        "λ",
        "=",
        "url(",
        "@import",
        "#",
        "olive",
        "brass",
        "u",
        "@",
        "ol",
        "br",
        "'",
        "\"",
        "&quot;",
        "&apos;",
        "&quo",
        "&apo",
        "&",
        "quot;",
        "node",
        "astro",
        "/dist",
        "\\dist",
        "node_modules",
        "cobalt",
        "ivory/stem",
        "ivory+stem",
        "ivory-stem",
        "maple",
        "cedar",
        "cedars",
        "cabin",
        "bin",
    ];
    let mut samples = vec![String::new()];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    parity(&DisjointClassWords, &samples);
    parity(&CapturedDisjointClassWords, &samples);
    parity(&DisjointSelfOverlap, &samples);
    parity(&DisjointNarrowStarts, &samples);
    parity(&CompetingClassLiterals, &samples);
    parity(&CssSeparators, &samples);
    parity(&CssDirectives, &samples);
    parity(&EncodedApostrophes, &samples);
    parity(&EncodedQuotes, &samples);
    parity(&LeadingPathAlternatives, &samples);
    parity(&LeadingHeldOutPaths, &samples);
    parity(&LeadingPrefixes, &samples);
    parity(&LeadingOverlapFallback, &samples);
}

#[test]
fn disjoint_class_literal_counts_preserve_sparse_and_vector_boundaries() {
    let mut samples = Vec::new();
    for length in [0, 1, 2, 15, 16, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            "qcabxdefabababc/* \t=url(@importλ#olivebrass'&quot;\"&apos;".repeat(length),
            "node_modulesastro/distastro\\distcobaltivory/stemcabinbrass".repeat(length),
            format!(
                "{}cab λ def/* url(@import={}",
                "z".repeat(length),
                "z".repeat(length)
            ),
            format!(
                "{}cab λ def/* url(@import={}",
                "λ".repeat(length),
                "λ".repeat(length)
            ),
            format!("{}a{}", "z".repeat(length), "z".repeat(length)),
        ]);
    }
    for length in [254, 255, 256, 257, 258] {
        for suffix in [
            r#"'&quot;"&apos;"#,
            "λ'&quot;\"&apos;",
            "node_modulesastro/dist",
            "λcobaltivory+stem",
        ] {
            samples.push(format!("{}{suffix}", "z".repeat(length - suffix.len())));
        }
    }
    parity(&DisjointClassWords, &samples);
    parity(&CapturedDisjointClassWords, &samples);
    parity(&DisjointSelfOverlap, &samples);
    parity(&DisjointNarrowStarts, &samples);
    parity(&CompetingClassLiterals, &samples);
    parity(&CssSeparators, &samples);
    parity(&CssDirectives, &samples);
    parity(&EncodedApostrophes, &samples);
    parity(&EncodedQuotes, &samples);
    parity(&LeadingPathAlternatives, &samples);
    parity(&LeadingHeldOutPaths, &samples);
    parity(&LeadingPrefixes, &samples);
    parity(&LeadingOverlapFallback, &samples);
}

#[test]
fn pair_correction_preserves_order_overlap_and_unicode_members() {
    let alphabet = [
        "a", "b", "λ", "x", "y", "δ", "\r", "\n", "\u{2028}", "\u{2029}", "p", "q",
    ];
    let mut samples = vec![String::new()];
    for first in alphabet {
        for second in alphabet {
            for third in alphabet {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    parity(&PairBeforeClass, &samples);
    parity(&CapturedPair, &samples);
    parity(&UnicodeLineBreaks, &samples);
    parity(&AsciiPair, &samples);
    parity(&SelfOverlappingPair, &samples);
    parity(&MissingPairMember, &samples);
}

#[test]
fn pair_correction_handles_long_dense_and_sparse_inputs() {
    let mut samples = Vec::new();
    for length in [0, 1, 2, 15, 16, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            "aababbλxxyyδ\r\r\n\n\u{2028}\u{2029}ppqqr".repeat(length),
            format!(
                "{}ab{}xy{}\r\n{}pq",
                "z".repeat(length),
                "λ".repeat(length),
                "δ".repeat(length),
                "z".repeat(length)
            ),
            "ordinary text with no members 0123456789".repeat(length),
        ]);
    }
    parity(&PairBeforeClass, &samples);
    parity(&CapturedPair, &samples);
    parity(&UnicodeLineBreaks, &samples);
    parity(&AsciiPair, &samples);
}
