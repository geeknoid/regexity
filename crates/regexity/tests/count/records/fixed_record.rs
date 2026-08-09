#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    AccessTier,
    r"\\textbf\{Access tier\.\}\s*(\w+)",
    dialect = Python
);
regex!(
    Siren,
    r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b",
    dialect = Go
);
regex!(ParenNumber, r" \((\d+)\)$", dialect = Rust);
regex!(PragmaKey, r"PRAGMA\s*key\s*=", dialect = Python);
regex!(LineNumber, r" \(line \d+\)$", dialect = Python);
regex!(HashNumber, r"\(#(\d+)\)$", dialect = Rust);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn fixed_label_word_field_preserves_unicode_and_dense_candidates() {
    let pattern = r"\\textbf\{Access tier\.\}\s*(\w+)";
    let dense = r"\textbf{Access tier.}".repeat(8_192);
    assert_parity(
        AccessTier,
        pattern,
        &[
            "",
            r"\textbf{Access tier.}public",
            "\\textbf{Access tier.}\u{2003}\u{540d}\u{524d}_12",
            r"\textbf{Access tier.}",
            r"\textbf{Access tier} public",
            r"x\textbf{Access tier.}one \textbf{Access tier.}two",
            &dense,
        ],
    );
    assert_eq!(
        AccessTier
            .captures("\\textbf{Access tier.}\u{2003}\u{540d}\u{524d}")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("\u{540d}\u{524d}")
    );
}

#[test]
fn folded_numeric_record_preserves_boundaries_spacing_and_unicode() {
    let pattern = r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b";
    let dense = "sirensirensiren".repeat(8_192);
    assert_parity(
        Siren,
        pattern,
        &[
            "",
            "SIREN 123456789",
            "siren:# 123 456 789",
            "SIREN\u{2003}:\u{2003}\u{661}\u{662}\u{663}\u{2003}\u{664}\u{665}\u{666}\u{2003}\u{667}\u{668}\u{669}",
            "SiReN 123456789",
            "xSIREN 123456789",
            "SIREN 123 45 6789",
            "SIREN 123 456 7890",
            "SIREN 123-456-789",
            &dense,
        ],
    );
    assert_eq!(
        Siren.count("\u{17f}IREN 123456789"),
        usize::from(Siren.find("\u{17f}IREN 123456789").is_some())
    );
}

#[test]
fn end_wrapped_numeric_fields_preserve_unicode_digits_and_end_z() {
    assert_parity(
        ParenNumber,
        r" \((\d+)\)$",
        &[
            "",
            "name (12)",
            "name (\u{661}\u{662})",
            "name(12)",
            "name (12)x",
            "old (1) new (2)",
            "name ()",
        ],
    );
    assert_parity(
        HashNumber,
        r"\(#(\d+)\)$",
        &[
            "",
            "issue (#12)",
            "issue (#\u{661}\u{662})",
            "issue #12)",
            "issue (#12)x",
            "(#1)(#2)",
        ],
    );
    assert_parity(
        LineNumber,
        r" \(line \d+\)$",
        &[
            "",
            "path (line 12)",
            "path (line \u{661}\u{662})",
            "path(line 12)",
            "path (line 12)x",
            "old (line 1) new (line 2)",
        ],
    );
    assert_eq!(LineNumber.count("path (line 12)\n"), 1);

    assert_eq!(
        ParenNumber
            .captures("name (12)")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("12")
    );
    assert_eq!(
        HashNumber
            .captures("issue (#12)")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("12")
    );
}

#[test]
fn fixed_whitespace_literal_rejects_dense_incomplete_records() {
    let pattern = r"PRAGMA\s*key\s*=";
    let dense = "PRAGMA".repeat(32_768);
    assert_parity(
        PragmaKey,
        pattern,
        &[
            "",
            "PRAGMAkey=",
            "PRAGMA\u{2003}key\t=",
            "xPRAGMA key =",
            "PRAGMA value=",
            "PRAGMA key",
            "PRAGMA key== PRAGMAkey=",
            &dense,
        ],
    );
}
