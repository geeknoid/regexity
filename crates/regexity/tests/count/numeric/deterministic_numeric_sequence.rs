#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(TimestampFields, r"\d{4}-\d{2}-\d{2}T", dialect = Go);
regex!(
    OptionalRangeFields,
    r":\d+(?::\d+)?(?:[-–]\d+(?::\d+)?)?$",
    dialect = Rust
);
regex!(
    OptionalRangeEndZ,
    r":\d+(?::\d+)?(?:[-–]\d+(?::\d+)?)?$",
    dialect = Python
);
regex!(CapturedTimestamp, r"(\d{4})-(\d{2})-(\d{2})T", dialect = Go);
regex!(
    HexIdentifier,
    r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
    dialect = Go
);
regex!(
    WideAsciiFields,
    r"[A-F0-9]{6}:[A-F0-9]{4}:[A-F0-9]{10}",
    dialect = Rust
);
regex!(WideUnicodeFields, r"\d{6}:\d{4}:\d{10}", dialect = Rust);
regex!(Year, r"\b(((?:19[0-9]|20[0-9])[0-9]))\b", dialect = Go);
regex!(DateTime, r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}");
regex!(
    PrefixedTimestamp,
    r"^(?:\[[^\]]+\] )?(?:[\w._-]+: )?(\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}) ",
    dialect = Go
);
regex!(CveFix, r"(?m)^Fixes CVE-\d{4}-\d+", dialect = Go);
regex!(
    WholeTimestamp,
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$",
    dialect = Go
);
regex!(
    WholeTimestampEndZ,
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$",
    dialect = Python
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(regex: R, haystack: &str) {
    assert_eq!(
        regex.count(haystack),
        regex.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn fixed_fields_preserve_unicode_widths_and_nonoverlap() {
    for (haystack, expected) in [
        ("2024-08-30T", 1),
        ("٢٠٢٤-٠٨-٣٠T", 1),
        ("prefix 2024-08-30T suffix", 1),
        ("9992024-08-30T", 1),
        ("2024-08-30T2025-01-02T", 2),
        ("202-08-30T", 0),
        ("20245-08-30T", 1),
        ("2024-8-30T", 0),
        ("2024-080-30T", 0),
        ("2024-08-3T", 0),
        ("2024/08/30T", 0),
        ("2024-08-30", 0),
    ] {
        assert_eq!(TimestampFields.count(haystack), expected, "{haystack:?}");
        assert_parity(TimestampFields, haystack);
        assert_parity(CapturedTimestamp, haystack);
    }

    let captures = CapturedTimestamp
        .captures("٢٠٢٤-٠٨-٣٠T")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "٢٠٢٤"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "٠٨"
    );
    assert_eq!(
        captures
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "٣٠"
    );
}

#[test]
fn anchored_timestamp_validates_the_whole_haystack() {
    for (haystack, expected) in [
        ("2026-08-31T02:33:44Z", 1),
        ("２０２６-０８-３１T０２:３３:４４Z", 1),
        ("", 0),
        ("prefix 2026-08-31T02:33:44Z", 0),
        ("2026-08-31T02:33:44Z suffix", 0),
        ("2026-8-31T02:33:44Z", 0),
        ("2026-08-31 02:33:44Z", 0),
        ("2026-08-31T02:33:44", 0),
        ("2026-08-31T02:33:44Z\n", 0),
    ] {
        assert_eq!(WholeTimestamp.count(haystack), expected, "{haystack:?}");
        assert_parity(WholeTimestamp, haystack);
    }
    assert_eq!(WholeTimestamp.count("\n".repeat(65_536)), 0);
    assert_eq!(WholeTimestampEndZ.count("2026-08-31T02:33:44Z\n"), 1);
    assert_parity(WholeTimestampEndZ, "2026-08-31T02:33:44Z\n");
    assert_eq!(WholeTimestampEndZ.count("2026-08-31T02:33:44Z\nnext"), 0);
}

#[test]
fn optional_time_and_range_fields_preserve_branch_semantics() {
    for (haystack, expected) in [
        (":1", 1),
        ("prefix:12", 1),
        (":1:2", 1),
        (":1-2", 1),
        (":1–2", 1),
        (":1:2-3:4", 1),
        (":١٢:٣–٤٥:٦", 1),
        (":1:", 0),
        (":1-", 0),
        (":1–", 0),
        (":1-2:", 0),
        (":", 0),
        (":1\n", 0),
        (":1\n:2", 1),
        ("dense:1:2:3", 1),
    ] {
        assert_eq!(
            OptionalRangeFields.count(haystack),
            expected,
            "{haystack:?}"
        );
        assert_parity(OptionalRangeFields, haystack);
    }
    assert_eq!(OptionalRangeEndZ.count(":1\n"), 1);
    assert_parity(OptionalRangeEndZ, ":1\n");
    assert_eq!(OptionalRangeEndZ.count(":1\nnext"), 0);
    assert_parity(OptionalRangeEndZ, ":1\nnext");
}

#[test]
fn dense_digits_and_alternating_separators_match_find() {
    let digits = format!("{}2024-12-31T", "1".repeat(65_536));
    assert_parity(TimestampFields, &digits);
    assert_eq!(TimestampFields.count(&digits), 1);

    let alternating = format!("{}:12:34–56:78", ":-–:x".repeat(16_384));
    assert_parity(OptionalRangeFields, &alternating);
    assert_eq!(OptionalRangeFields.count(&alternating), 1);
}

#[test]
fn randomized_numeric_candidate_streams_match_find_iteration() {
    let alphabet = ["0", "1", "9", "٢", "８", "-", "–", ":", "T", "x", "\n", " "];
    let mut state = 0x082e_fa98_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..192 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(TimestampFields, &haystack);
        assert_parity(OptionalRangeFields, &haystack);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_reference<R: Regex<str>>(regexity: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count()
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str())
    );
}

#[test]
fn wide_field_rejection_preserves_unicode_widths_and_dense_separators() {
    for text in [
        String::new(),
        WideAsciiFields.as_str().to_owned(),
        ":".to_owned(),
        "ABCDEF:0123:ABCDEF0123".to_owned(),
        "0ABCDEF:0123:ABCDEF0123FF".to_owned(),
        "ABCDEF:0123:ABCDEF012".to_owned(),
        "ABCDEF:0123:ABCDE界F0123".to_owned(),
        "١٢٣٤٥٦:٠١٢٣:١٢٣٤٥٦٧٨٩٠".to_owned(),
        "１２３４５６:０１２３:１２３４５６７８９０".to_owned(),
        "ABCDEF:0123:ABCDEF0123 ABCDEF:0123:ABCDEF0123".to_owned(),
        format!("{}ABCDEF:0123:ABCDEF0123", ":0-F ".repeat(1_024)),
        format!("{}123456:0123:1234567890", "0123456789".repeat(1_024)),
    ] {
        assert_reference(WideAsciiFields, WideAsciiFields.as_str(), &text);
        assert_reference(WideUnicodeFields, WideUnicodeFields.as_str(), &text);
    }
}

#[test]
fn fixed_hex_year_timestamp_and_line_prefixes_match_reference() {
    assert_reference(
        HexIdentifier,
        r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
        "00112233-4455-6677-8899-aabbccddeeff BAD12233-4455-6677-8899-AABBCCDDEEFF",
    );
    assert_reference(
        Year,
        r"\b(((?:19[0-9]|20[0-9])[0-9]))\b",
        "1899 1900 1999 2000 2099 2100 x2024 2024x",
    );
    assert_reference(
        DateTime,
        r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}",
        "2026-08-31 02:33 ２０２６-０８-３１ ０２:３３ malformed 2026-8-31",
    );
    assert_reference(
        CveFix,
        r"(?m)^Fixes CVE-\d{4}-\d+",
        "Fixes CVE-2024-123\nprefix Fixes CVE-2025-1\nFixes CVE-1999-99999",
    );

    for haystack in [
        "2026/08/31 02:33:44 rest",
        "[worker] 2026/08/31 02:33:44 rest",
        "server.main-1: 2026/08/31 02:33:44 rest",
        "[worker] server.main-1: 2026/08/31 02:33:44 rest",
        "[broken 2026/08/31 02:33:44 rest",
        "server.main-1 2026/08/31 02:33:44 rest",
    ] {
        assert_parity(PrefixedTimestamp, haystack);
    }
    let captures = PrefixedTimestamp
        .captures("[worker] server: 2026/08/31 02:33:44 rest")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "2026/08/31 02:33:44"
    );
    for length in [63, 64, 65, 127, 128, 256, 4096] {
        let label = "a".repeat(length);
        for (haystack, expected) in [
            (format!("{label}: 2026/08/31 02:33:44 rest"), 1),
            (format!("[worker] {label}: 2026/08/31 02:33:44 rest"), 1),
            (
                format!("{label}世界: ２０２６/０８/３１ ０２:３３:４４ rest"),
                1,
            ),
            (format!("{label}!: 2026/08/31 02:33:44 rest"), 0),
            (label, 0),
        ] {
            assert_eq!(PrefixedTimestamp.count(&haystack), expected, "{haystack:?}");
            assert_parity(PrefixedTimestamp, &haystack);
        }
    }
}

#[test]
fn randomized_fixed_width_sequences_match_reference() {
    let hex_reference = regex::Regex::new(r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
        .expect("test fixture must compile or produce the expected match");
    let year_reference = regex::Regex::new(r"\b(((?:19[0-9]|20[0-9])[0-9]))\b")
        .expect("test fixture must compile or produce the expected match");
    let alphabet = b"0129abcdefABCDEF-: /x_";
    let mut state = 0x6a09_e667_u32;
    for _ in 0..384 {
        let mut haystack = String::with_capacity(256);
        for _ in 0..256 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push(alphabet[(state as usize) % alphabet.len()] as char);
        }
        assert_eq!(
            HexIdentifier.count(&haystack),
            hex_reference.find_iter(&haystack).count()
        );
        assert_eq!(
            Year.count(&haystack),
            year_reference.find_iter(&haystack).count()
        );
    }
}
