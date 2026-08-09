#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::{Regex, regex};

regex!(
    Secrets,
    r"(?i)token|key|secret|password|cookie|auth",
    dialect = Go
);
regex!(
    Permission,
    r"(?i)(permission denied|access denied|not permitted)",
    dialect = Rust
);
regex!(
    UserChoice,
    r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
    dialect = Rust
);
regex!(
    Arguments,
    r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
    dialect = Rust
);
regex!(PrefixPriority, r"(?i)(secret|secrets|sec)", dialect = Rust);
regex!(UnicodeOrbit, r"(?i)(Σigma|ßeta|kelvin)", dialect = Rust);
regex!(
    UrlSchemes,
    r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
    dialect = Rust
);

fn assert_parity<R: Regex>(ours: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern).unwrap();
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
fn every_finite_phrase_branch_and_mixed_case_matches_reference() {
    const CASES: &[(&str, &str)] = &[
        (
            r"(?i)token|key|secret|password|cookie|auth",
            "TOKEN key SeCrEt password COOKIE auth",
        ),
        (
            r"(?i)(permission denied|access denied|not permitted)",
            "Permission Denied; ACCESS DENIED; not PERMITTED",
        ),
        (
            r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
            "user doesn't want; USER DECLINED; user rejected; user CANCELLED; \
             operation cancelled by user; OPERATION ABORTED BY USER",
        ),
        (
            r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
            "unexpected ARGUMENT; UNKNOWN option; unknown FLAG; unrecognized OPTION; \
             UNRECOGNIZED flag; invalid option; INVALID FLAG",
        ),
    ];
    assert_parity(Secrets, CASES[0].0, CASES[0].1);
    assert_parity(Permission, CASES[1].0, CASES[1].1);
    assert_parity(UserChoice, CASES[2].0, CASES[2].1);
    assert_parity(Arguments, CASES[3].0, CASES[3].1);
}

#[test]
fn unicode_simple_folds_and_prefix_priority_match_reference() {
    assert_parity(
        Secrets,
        r"(?i)token|key|secret|password|cookie|auth",
        "toKen KEY ſecret paſſword cooKie AUTH",
    );
    assert_parity(
        Permission,
        r"(?i)(permission denied|access denied|not permitted)",
        "permiſſion denied acceſſ denied not permitted",
    );
    assert_parity(
        UserChoice,
        r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
        "uſer declined operation aborted by uſer",
    );
    assert_parity(
        PrefixPriority,
        r"(?i)(secret|secrets|sec)",
        "SECRETS ſecrets sec",
    );
    assert_parity(
        UnicodeOrbit,
        r"(?i)(Σigma|ßeta|kelvin)",
        "ςIGMA ẞETA KELVIN",
    );
}

#[test]
fn captures_stay_on_the_full_matcher() {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new(
            r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
        )
        .unwrap()
    });
    let haystack = "prefix UNRECOGNIZED FLAG suffix";
    let ours = Arguments.captures(haystack).unwrap();
    let theirs = reference.captures(haystack).unwrap();
    for group in 0..Arguments.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}

#[test]
fn dense_prose_and_near_misses_match_reference() {
    let dense = format!(
        "{} TOKEN {} permission denied",
        "tokex keyhole secre passworded cook authx ".repeat(2048),
        "permission allow access allow not permit ".repeat(2048)
    );
    assert_parity(
        Secrets,
        r"(?i)token|key|secret|password|cookie|auth",
        &dense,
    );
    assert_parity(
        Permission,
        r"(?i)(permission denied|access denied|not permitted)",
        &dense,
    );

    let unicode = format!(
        "{} UNRECOGNIZED FLAG operation aborted by uſer",
        "неожиданный аргумент unknownish option invalidated flag 世界 ſſſ KK ".repeat(2_048)
    );
    assert_parity(
        Arguments,
        r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
        &unicode,
    );
    assert_parity(
        UserChoice,
        r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
        &unicode,
    );
}

#[test]
fn folded_url_scheme_variants_and_prefixes_match_reference() {
    const PATTERN: &str = r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://";
    for haystack in [
        "http:// https:// ftp:// ftps:// ssh:// git:// s3:// gs://",
        "git+http:// git+https:// git+ftp:// git+ftps:// git+ssh:// git+git:// git+s3:// git+gs://",
        "GIT+HTTPS:// Git+Http:// FTPſ:// ſſh:// git+gſ://",
        "git+git+https:// httpss:// httpx:// git++https://",
        "git+https://git+http://https://http://",
    ] {
        assert_parity(UrlSchemes, PATTERN, haystack);
    }
}

#[test]
fn dense_folded_url_scheme_candidates_match_reference() {
    const PATTERN: &str = r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://";
    let dense = format!(
        "{} git+https:// {} FTPſ://",
        "git+httx:// httpsx:// ftp: ssh:/ s3: gs/ ".repeat(8_192),
        "gitgit+ httpſ:/ ſſx:// gſ:/ ".repeat(8_192)
    );
    assert_parity(UrlSchemes, PATTERN, &dense);
}
