#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};
use std::fmt::Write as _;

regex!(
    RetryDelay,
    r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b",
    dialect = Go
);
regex!(
    Encoding,
    r"(?is)\s+ENCODE\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\b",
    dialect = Go
);
regex!(
    GenericLeading,
    r"(?i)(?:alpha\s+one|beta\s+two)\s+(\d+)",
    dialect = Rust
);
regex!(
    GenericInner,
    r"(?i)\s+MARKER\s+(?:left|right)\b",
    dialect = Rust
);

#[test]
fn folded_literal_candidate_counts_preserve_matches_and_captures() {
    let retry = "Please wait 12 seconds; RETRY AFTER 3s; try again in ٤ secs";
    assert_eq!(RetryDelay.count(retry), 3);
    assert_eq!(
        RetryDelay
            .captures(retry)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("12")
    );

    let encodings = " x ENCODE raw y\n\tencode ZSTD z encode unknown";
    assert_eq!(Encoding.count(encodings), 2);
    assert_eq!(
        Encoding.find(encodings).map(|matched| matched.as_str()),
        Some(" ENCODE raw")
    );
}

#[test]
fn folded_encoding_suffixes_preserve_boundaries_and_unicode_fallback() {
    let suffixes = [
        "AUTO",
        "RAW",
        "AZ64",
        "BYTEDICT",
        "DELTA",
        "DELTA32K",
        "LZO",
        "MOSTLY8",
        "MOSTLY16",
        "MOSTLY32",
        "RUNLENGTH",
        "TEXT255",
        "TEXT32K",
        "ZSTD",
    ];
    let mut sample = String::new();
    for (index, suffix) in suffixes.iter().enumerate() {
        let suffix = if index % 2 == 0 {
            suffix.to_ascii_lowercase()
        } else {
            (*suffix).to_string()
        };
        write!(sample, "\tEnCoDe {suffix} ").expect("writing to a String cannot fail");
    }
    sample.push_str(" encode DELTA32K_more encode unknown");
    assert_eq!(Encoding.count(&sample), suffixes.len());

    let unicode = "\u{2003}encode\u{2002}raw \u{2003}ENCODE MOSTLY8é \
        \u{2003}encode moſtly16";
    let reference = regex::Regex::new(
        r"(?is)\s+ENCODE\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\b",
    )
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Encoding.count(unicode),
        reference.find_iter(unicode).count()
    );

    let dense = format!(
        "{}\n encode ZSTD",
        " encode nope ENCODE_ RAW encode DELTA32K_more".repeat(2048)
    );
    assert_eq!(Encoding.count(&dense), 1);
}

#[test]
fn folded_literal_candidate_scans_are_structural() {
    let leading = "ALPHA one 1 beta TWO 22 alpha nope";
    let leading_reference = regex::Regex::new(r"(?i)(?:alpha\s+one|beta\s+two)\s+(\d+)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        GenericLeading.count(leading),
        leading_reference.find_iter(leading).count()
    );

    let inner = "x MARKER left y\n marker RIGHT z marker none";
    let inner_reference = regex::Regex::new(r"(?i)\s+MARKER\s+(?:left|right)\b")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        GenericInner.count(inner),
        inner_reference.find_iter(inner).count()
    );
}
