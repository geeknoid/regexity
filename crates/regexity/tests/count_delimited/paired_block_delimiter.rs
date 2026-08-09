#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    AsciiLabelBlock,
    r"(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
    dialect = Rust
);
regex!(
    ExcludedLabelBlock,
    r"(?is)-----BEGIN [^-\r\n]*PRIVATE KEY-----.*?-----END [^-\r\n]*PRIVATE KEY-----",
    dialect = Rust
);
regex!(
    CapturedBlock,
    r"(?is)-----BEGIN ([A-Z0-9 ]*)PRIVATE KEY-----(.*?)-----END ([A-Z0-9 ]*)PRIVATE KEY-----",
    dialect = Rust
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
fn label_variants_case_folding_and_exclusions_are_preserved() {
    let cases = [
        "-----BEGIN PRIVATE KEY----------END PRIVATE KEY-----",
        "-----begin rsa private key-----body-----end rsa private key-----",
        "-----BeGiN FOO 9 PRIVATE \u{212a}EY-----\r\nbody\n-----eNd BAR PRIVATE \u{212a}EY-----",
        "prefix-----BEGIN A PRIVATE KEY-----body-----END B PRIVATE KEY-----suffix",
        "-----BEGIN FOO PRIVATE KEY BAR PRIVATE KEY-----x-----END PRIVATE KEY-----",
    ];
    for haystack in cases {
        assert_eq!(AsciiLabelBlock.count(haystack), 1, "{haystack:?}");
        assert_parity(AsciiLabelBlock, haystack);
        assert_parity(ExcludedLabelBlock, haystack);
    }

    let excluded = "-----BEGIN α:[] PRIVATE KEY-----x-----END β_!? PRIVATE KEY-----";
    assert_eq!(ExcludedLabelBlock.count(excluded), 1);
    assert_eq!(AsciiLabelBlock.count(excluded), 0);

    for malformed in [
        "-----BEGIN A-PRIVATE KEY-----x-----END PRIVATE KEY-----",
        "-----BEGIN A\rPRIVATE KEY-----x-----END PRIVATE KEY-----",
        "-----BEGIN PRIVATE KEY-----x-----END B\nPRIVATE KEY-----",
        "-----BEGIN PRIVATE KEY-----x-----END PRIVATE KEY----",
        "-----BEGIN PRIVATE KEY-----x",
    ] {
        assert_parity(AsciiLabelBlock, malformed);
        assert_parity(ExcludedLabelBlock, malformed);
    }
}

#[test]
fn lazy_end_selection_and_nonoverlap_match_find() {
    let first = "-----BEGIN A PRIVATE KEY-----body-----END -PRIVATE KEY-----noise\
                 -----END A PRIVATE KEY-----";
    assert_eq!(AsciiLabelBlock.count(first), 1);
    assert_parity(AsciiLabelBlock, first);

    let block = "-----BEGIN PRIVATE KEY-----x-----END PRIVATE KEY-----";
    let adjacent = format!("{block}{block}");
    assert_eq!(AsciiLabelBlock.count(&adjacent), 2);
    assert_parity(AsciiLabelBlock, &adjacent);

    let captures = CapturedBlock.captures(
        "-----BEGIN A PRIVATE KEY-----one-----END B PRIVATE KEY-----\
         -----END C PRIVATE KEY-----",
    );
    let captures = captures.expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "A "
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "one"
    );
    assert_eq!(
        captures
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "B "
    );
}

#[test]
fn long_alternating_and_dense_candidates_remain_linear() {
    let alternating = format!(
        "{}-----BEGIN PRIVATE KEY-----payload-----END PRIVATE KEY-----",
        "----x-----began -----endless ".repeat(16_384)
    );
    assert_parity(AsciiLabelBlock, &alternating);
    assert_eq!(AsciiLabelBlock.count(&alternating), 1);

    let dense = format!(
        "{}-----BEGIN α PRIVATE KEY-----x-----END β PRIVATE KEY-----",
        "----------BEGIN- ----------END- ".repeat(8_192)
    );
    assert_parity(ExcludedLabelBlock, &dense);
    assert_eq!(ExcludedLabelBlock.count(&dense), 1);
}

#[test]
fn randomized_candidate_streams_match_find_iteration() {
    let alphabet = [
        "-", "B", "E", "G", "I", "N", "D", "P", "R", "V", "A", "T", "K", "Y", " ", "9", "\r", "\n",
        "α", "x",
    ];
    let mut state = 0xa409_3822_u32;
    for _ in 0..256 {
        let mut haystack = String::new();
        for _ in 0..192 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(AsciiLabelBlock, &haystack);
        assert_parity(ExcludedLabelBlock, &haystack);
    }
}
