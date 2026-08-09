#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    SemanticVersion,
    r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
regex!(GroupedThousands, r"\b\d{1,3}(?:,\d{3})+\b", dialect = Rust);
regex!(QuotedMinutes, r"'(\d+)m'", dialect = Go);
regex!(Revision, r"R[0-9]+", dialect = Python);
regex!(TrailingNumber, r"-\d+$", dialect = Python);
regex!(NamedNumber, r"n(\d+)$", dialect = Go);
regex!(VersionTuple, r"-v\d+(:\d+)?$", dialect = Rust);
regex!(
    BackupTimestamp,
    r"\/?\d{4}\/\d{2}\/\d{2}-\d{6}\.\d{2}\/?",
    dialect = Go
);
regex!(
    TdbctlVersion,
    r"tdbctl-(\d+)\.?(\d+)?\.?(\d+)?",
    dialect = Go
);
regex!(NarrowDigitPrefix, r"\b[45]\d{2}\b", dialect = Rust);
regex!(LongerDigitPrefix, r"\b[67]\d{3}\b", dialect = Rust);

#[test]
fn sparse_prefix_windows_preserve_unicode_boundaries_and_offsets() {
    for padding in [0, 256, 981, 982, 983, 4096] {
        for suffix in [
            "456",
            "4١𝟚",
            "4١",
            "45x",
            "4567",
            "x456",
            "456 567",
            "6789",
            "6١𝟚٣",
            "6١𝟚",
            "x6789",
            "6789 7890",
            "456\u{301}",
            "6789\u{301}",
        ] {
            for separator in ["!", "界", " "] {
                let text = format!("{}{separator}{suffix}", "x".repeat(padding));
                assert_parity(NarrowDigitPrefix, r"\b[45]\d{2}\b", &[&text]);
                assert_parity(LongerDigitPrefix, r"\b[67]\d{3}\b", &[&text]);
            }
        }
    }
}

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
            compiled.find_iter(haystack).count(),
            "count/find parity for {pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "reference parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn prefixed_numeric_tokens_match_reference() {
    let dense_versions = "-v1.2x.3 -1.2.3-alpha.beta ".repeat(4_096);
    assert_parity(
        SemanticVersion,
        r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
        &[
            "",
            "-1.2.3",
            "-v1.2.3",
            "-v١.٢.٣",
            "-1.2.3alpha",
            "-1.2.3-alpha.beta-2",
            "-1.2.3.",
            "-v1.2",
            "-v1.2.3-v2.3.4",
            dense_versions.as_str(),
        ],
    );
    assert_parity(
        QuotedMinutes,
        r"'(\d+)m'",
        &["'1m'", "'١٢m'", "x '42m' y '7m'", "''m'", "'12m", "'12mm'"],
    );
    assert_parity(
        Revision,
        r"R[0-9]+",
        &["R1", "R123R4", "R١", "RR12", "R", &"R9x".repeat(4_096)],
    );
}

#[test]
fn grouped_and_end_anchored_numbers_match_reference() {
    let dense_commas = "123,45,678 1234,567 123,456 ".repeat(4_096);
    assert_parity(
        GroupedThousands,
        r"\b\d{1,3}(?:,\d{3})+\b",
        &[
            "1,000",
            "123,456,789",
            "١٢٣,٤٥٦",
            "1234,567",
            "a123,456",
            "123,456a",
            "12,34",
            "1,0002,000",
            dense_commas.as_str(),
        ],
    );
    assert_parity(
        TrailingNumber,
        r"-\d+$",
        &["-1", "value-١٢", "x-12\nnext", "-12x", &"x-".repeat(4096)],
    );
    assert_eq!(
        TrailingNumber.count("x-12\n"),
        TrailingNumber.find_iter("x-12\n").count()
    );
    assert_parity(
        NamedNumber,
        r"n(\d+)$",
        &[
            "n1",
            "value n١٢",
            "nn12",
            "n12\n",
            "n12x",
            &"nx".repeat(4096),
        ],
    );
    assert_parity(
        VersionTuple,
        r"-v\d+(:\d+)?$",
        &[
            "-v1",
            "-v1:2",
            "-v١:٢",
            "x-v12:34",
            "-v1:",
            "-v1:2\n",
            "-v1:2x",
            &"-vx".repeat(4096),
        ],
    );
}

#[test]
fn long_anchored_numeric_runs_preserve_late_prefixes_and_unicode() {
    for len in [255, 256, 257, 512, 8_192] {
        let digits = "0".repeat(len);
        assert_parity(
            VersionTuple,
            r"-v\d+(:\d+)?$",
            &[
                &digits,
                &format!("-v{digits}"),
                &format!("{digits}-v١٢"),
                &format!("-v{digits}:٣٤"),
                &format!("-v{digits}x"),
                &format!("-v{digits}\n"),
            ],
        );
        assert_parity(
            NamedNumber,
            r"n(\d+)$",
            &[&digits, &format!("n{digits}"), &format!("{digits}n١٢")],
        );
    }
}

#[test]
fn captures_remain_on_the_generic_matcher() {
    let version = SemanticVersion
        .captures("-v1.2.3-alpha.beta")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        version
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "-alpha.beta"
    );
    assert_eq!(
        version
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ".beta"
    );

    assert_eq!(
        QuotedMinutes
            .captures("'42m'")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("42")
    );
    assert_eq!(
        VersionTuple
            .captures("-v1:2")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some(":2")
    );
    let version = TdbctlVersion
        .captures("tdbctl-1.٢.33")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        version
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "1"
    );
    assert_eq!(
        version
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "٢"
    );
    assert_eq!(
        version
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "33"
    );
}

#[test]
fn randomized_inputs_preserve_count_find_parity() {
    let alphabet = [
        "-", "v", "R", "n", "'", "m", ".", ",", ":", "0", "9", "١", "A", "z", " ", "\n",
    ];
    let backup_reference = regex::Regex::new(r"\/?\d{4}\/\d{2}\/\d{2}-\d{6}\.\d{2}\/?")
        .expect("test fixture must compile or produce the expected match");
    let tdbctl_reference = regex::Regex::new(r"tdbctl-(\d+)\.?(\d+)?\.?(\d+)?")
        .expect("test fixture must compile or produce the expected match");
    let mut state = 0x85eb_ca6b_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..128 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        for count in [
            SemanticVersion.count(&haystack),
            GroupedThousands.count(&haystack),
            QuotedMinutes.count(&haystack),
            Revision.count(&haystack),
            TrailingNumber.count(&haystack),
            NamedNumber.count(&haystack),
            VersionTuple.count(&haystack),
            BackupTimestamp.count(&haystack),
            TdbctlVersion.count(&haystack),
        ] {
            assert!(count <= haystack.len() + 1);
        }
        assert_eq!(
            SemanticVersion.count(&haystack),
            SemanticVersion.find_iter(&haystack).count()
        );
        assert_eq!(
            GroupedThousands.count(&haystack),
            GroupedThousands.find_iter(&haystack).count()
        );
        assert_eq!(
            VersionTuple.count(&haystack),
            VersionTuple.find_iter(&haystack).count()
        );
        assert_eq!(
            BackupTimestamp.count(&haystack),
            BackupTimestamp.find_iter(&haystack).count()
        );
        assert_eq!(
            TdbctlVersion.count(&haystack),
            TdbctlVersion.find_iter(&haystack).count()
        );
        assert_eq!(
            BackupTimestamp.count(&haystack),
            backup_reference.find_iter(&haystack).count()
        );
        assert_eq!(
            TdbctlVersion.count(&haystack),
            tdbctl_reference.find_iter(&haystack).count()
        );
    }
}

#[test]
fn optional_edges_and_independent_numeric_fields_match_reference() {
    assert_parity(
        BackupTimestamp,
        r"\/?\d{4}\/\d{2}\/\d{2}-\d{6}\.\d{2}\/?",
        &[
            "2024/08/30-123456.78",
            "/2024/08/30-123456.78/",
            "/٢٠٢٤/٠٨/٣٠-١٢٣٤٥٦.٧٨/",
            "12024/08/30-123456.78",
            "2024/8/30-123456.78",
            "2024/08/30-12345.78",
            "2024/08/30-123456.7",
            &"-".repeat(65_536),
            &"1/2-.".repeat(16_384),
        ],
    );
    assert_parity(
        TdbctlVersion,
        r"tdbctl-(\d+)\.?(\d+)?\.?(\d+)?",
        &[
            "tdbctl-1",
            "tdbctl-1.",
            "tdbctl-1..",
            "tdbctl-1.2",
            "tdbctl-1..3",
            "tdbctl-1.2.",
            "tdbctl-1.2.3",
            "tdbctl-١.٢.٣",
            "tdbctl-x",
            &"tdbctl-x.".repeat(8_192),
        ],
    );
}
