#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    HungarianTax,
    r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b",
    dialect = Rust
);
regex!(GreekTax, r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b", dialect = Rust);
regex!(
    FinnishTax,
    r"(?i)\bY-tunnus\s*:?\s*\d{7}-\d\b",
    dialect = Rust
);
regex!(BulgarianTax, r"(?i)ЕИК\s*[:#]?\s*\d{9}\b", dialect = Rust);
regex!(
    GermanTax,
    r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}",
    dialect = Rust
);
regex!(
    ExactGermanTax,
    r"Steuernummer\s*:?\s*[\d/]{10,15}",
    dialect = Rust
);
regex!(
    GermanVatIdentifier,
    r"USt[- ]?IdNr\.?\s*:?\s*DE\d{9}",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(ours: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        ours.find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        ours.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn multilingual_labels_whitespace_and_punctuation_match_reference() {
    assert_eq!(FinnishTax.count("Y-tunnuſ\u{2002}１２３４５６７-８"), 1);
    assert_eq!(
        FinnishTax.count("y-TUNNUS: 1234567-8 Y-tunnuſ\u{2002}１２３４５６７-８"),
        2
    );
    assert_parity(
        HungarianTax,
        r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b",
        "ADÓSZÁM:\u{2003}12345678-9-01 adóſzám # １２３４５６７８-９-０１",
    );
    assert_parity(
        GreekTax,
        r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b",
        "αφμ:\t123456789 ΑΦΜ # １２３４５６７８９",
    );
    assert_parity(
        FinnishTax,
        r"(?i)\bY-tunnus\s*:?\s*\d{7}-\d\b",
        "y-TUNNUS: 1234567-8 Y-TUNNUS\u{2002}１２３４５６７-８",
    );
    assert_parity(
        BulgarianTax,
        r"(?i)ЕИК\s*[:#]?\s*\d{9}\b",
        "еик:123456789 ЕИК #\u{2003}１２３４５６７８９",
    );
    assert_parity(
        GermanTax,
        r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}",
        "STEUERNUMMER: 12/345/67890 Steuernummer\u{2003}１２/３４５/６７８９０",
    );
}

#[test]
fn field_bounds_and_boundaries_match_reference() {
    assert_parity(
        HungarianTax,
        r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b",
        "xAdószám 12345678-9-01 Adószám 1234567-9-01 \
         Adószám 123456789-9-01 Adószám 12345678-9-012 \
         Adószám 12345678-9-01!",
    );
    assert_parity(
        FinnishTax,
        r"(?i)\bY-tunnus\s*:?\s*\d{7}-\d\b",
        "aY-tunnus 1234567-8 Y-tunnus 123456-8 \
         Y-tunnus 12345678-8 Y-tunnus 1234567-89 Y-tunnus 1234567-8.",
    );
    assert_parity(
        GermanTax,
        r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}",
        "Steuernummer 123456789 Steuernummer 1234567890 \
         Steuernummer 12/345/67890123456",
    );
}

#[test]
fn dense_near_labels_and_multiple_identifiers_match_reference() {
    let dense = format!(
        "{} Adószám: 12345678-9-01 {} ΑΦΜ#123456789",
        "Adoszam 12345678-9-01 Adószáx:12345678-9-01 ".repeat(2048),
        "ΑΦΝ:123456789 ΑΦΜ:12345678 ".repeat(2048)
    );
    assert_parity(
        HungarianTax,
        r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b",
        &dense,
    );
    assert_parity(GreekTax, r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b", &dense);
}

#[test]
fn long_unicode_prose_and_dense_probe_near_misses_match_reference() {
    let unicode_prose = format!(
        "{} ЕИΧ:123456789 ΑΦΝ:123456789 Adóſzáx:12345678-9-01 \
         ЕИК:123456789 ΑΦΜ:123456789 ADÓSZÁM:12345678-9-01",
        "Καλημέρα κόσμε Примерен текст Árvíztűrő tükörfúrógép ".repeat(1024)
    );
    assert_parity(
        HungarianTax,
        r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b",
        &unicode_prose,
    );
    assert_parity(BulgarianTax, r"(?i)ЕИК\s*[:#]?\s*\d{9}\b", &unicode_prose);
    assert_parity(GreekTax, r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b", &unicode_prose);

    let dense = format!(
        "{} Steuernummer:12/345/67890",
        "SteuernummeX:12/345/67890 Steuernummer::12/345/67890 ".repeat(1024)
    );
    assert_parity(ExactGermanTax, r"Steuernummer\s*:?\s*[\d/]{10,15}", &dense);
}

#[test]
fn finite_exact_labels_and_optional_punctuation_match_reference() {
    const PATTERN: &str = r"USt[- ]?IdNr\.?\s*:?\s*DE\d{9}";
    for haystack in [
        "",
        "UStIdNrDE123456789",
        "USt-IdNr.: DE123456789",
        "USt IdNr\u{2003}:\u{00a0}DE１２３４５６７８９",
        "ust-IdNr: DE123456789",
        "USt--IdNr: DE123456789",
        "USt-IdNr: DE12345678",
        "USt-IdNr: DE1234567890",
        "USt-IdNr: DE123456789 USt IdNr.DE１２３４５６７８９",
        &format!(
            "{}USt-IdNr: DE123456789",
            "USt-IdNx: DE123456789 ".repeat(4096)
        ),
    ] {
        assert_parity(GermanVatIdentifier, PATTERN, haystack);
    }
}
