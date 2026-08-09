#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    FoldedCredentials,
    r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
    dialect = Go
);
regex!(
    ApiCredentials,
    r"(?:sk-[a-zA-Z0-9_\-\^=]{20,}|api-key-[a-zA-Z0-9_\-]{16,}|AIza[0-9A-Za-z\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\s+[A-Za-z0-9_\-\\.=]{20,})",
    dialect = Go
);
regex!(
    MixedPrefixes,
    r"(?i)(alpha-[a-z]{3,}|BETA_TOKEN=[a-z]+|gamma\s+[a-z]{2,})",
    dialect = Rust
);

fn reference_count(pattern: &str, haystack: &str) -> usize {
    regex::Regex::new(pattern)
        .unwrap()
        .find_iter(haystack)
        .count()
}

#[test]
fn credential_prefix_count_preserves_priority_captures_and_non_overlap() {
    let pattern = r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)";
    for haystack in [
        "",
        "SK-abcdefgh sk_live_ABC123",
        "Bearer abc.def token=value key=next",
        "sk-short bearer",
        "prefixSK-12345678suffix",
        "token=oneTOKEN=two",
        "σκ-token=unicode",
        "ſK-abcdefgh",
        "sk-abcdefgſ",
        "BEARER\u{2003}Abc.Def",
    ] {
        assert_eq!(
            FoldedCredentials.count(haystack),
            reference_count(pattern, haystack),
            "{haystack:?}"
        );
    }
    let haystack = "x BEARER Abc.Def y";
    assert_eq!(
        FoldedCredentials
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("BEARER Abc.Def")
    );
    assert_eq!(
        FoldedCredentials
            .find("ſK-abcdefgh")
            .map(|matched| matched.as_str()),
        regex::Regex::new(pattern)
            .unwrap()
            .find("ſK-abcdefgh")
            .map(|matched| matched.as_str())
    );
}

#[test]
fn dense_failed_prefixes_make_linear_progress() {
    let mut haystack = "Bearer".repeat(1_366);
    haystack.push_str(" Bearer valid_token");
    assert_eq!(FoldedCredentials.count(&haystack), 1);

    let misses = "Bearer".repeat(10_923);
    assert_eq!(FoldedCredentials.count(&misses), 0);

    let mixed_misses = "bearerTOKENkeysk_live_".repeat(4_096);
    assert_eq!(
        FoldedCredentials.count(&mixed_misses),
        reference_count(
            r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
            &mixed_misses,
        )
    );
}

#[test]
fn large_mixed_prefix_set_matches_reference() {
    let valid = format!(
        "x sk-{} y api-key-{} z AKIA{}",
        "a".repeat(20),
        "b".repeat(16),
        "C".repeat(16)
    );
    let reference = regex::Regex::new(
        r"(?:sk-[a-zA-Z0-9_\-\^=]{20,}|api-key-[a-zA-Z0-9_\-]{16,}|AIza[0-9A-Za-z\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\s+[A-Za-z0-9_\-\\.=]{20,})",
    )
    .unwrap();
    assert_eq!(
        ApiCredentials.count(&valid),
        reference.find_iter(&valid).count()
    );
}

#[test]
fn multi_prefix_count_is_structural() {
    let pattern = r"(?i)(alpha-[a-z]{3,}|BETA_TOKEN=[a-z]+|gamma\s+[a-z]{2,})";
    let haystack = "ALPHA-one beta_token=TWO Gamma three nope";
    assert_eq!(
        MixedPrefixes.count(haystack),
        reference_count(pattern, haystack)
    );
}
