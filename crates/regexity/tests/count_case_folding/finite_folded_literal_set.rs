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
regex!(
    MixedWords,
    r"(?<word>Live|[Aa]udio|[Vv]ideo)",
    dialect = Rust
);
regex!(MixedLongFirst, r"([Aa]b|a|[Bb]c)", dialect = Rust);
regex!(MixedShortFirst, r"(a|[Aa]b|[Bb]c)", dialect = Rust);
regex!(
    MixedUnicodeWords,
    r"((?i:K)ite|(?i:S)and|fixed)",
    dialect = Rust
);
regex!(
    LargerMixedWords,
    r"([Aa][Bb][Cc][Dd]tail|plain)",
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
fn small_mixed_case_word_counts_preserve_priority_and_unicode_fallbacks() {
    for haystack in [
        "",
        MixedWords.as_str(),
        "Live Audio audio Video video LIVE AUDIO VIDEO",
        "界Live🙂audio video",
        "LiveAudioaudioVideovideo",
        "Liver Audiophile video Live",
    ] {
        assert_parity(MixedWords, MixedWords.as_str(), haystack);
        let reference = regex::Regex::new(MixedWords.as_str())
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            MixedWords
                .captures_iter(haystack)
                .map(|captures| captures.get(1).map(|matched| matched.as_str()))
                .collect::<Vec<_>>(),
            reference
                .captures_iter(haystack)
                .map(|captures| captures.get(1).map(|matched| matched.as_str()))
                .collect::<Vec<_>>(),
        );
    }
    for haystack in ["abc", "abcbc", "aabcabBc", "AbBc aBC", "界abc🙂Abc"] {
        assert_parity(MixedLongFirst, MixedLongFirst.as_str(), haystack);
        assert_parity(MixedShortFirst, MixedShortFirst.as_str(), haystack);
    }
    assert_eq!(MixedLongFirst.count("abc"), 1);
    assert_eq!(MixedShortFirst.count("abc"), 2);
    for haystack in [
        "\u{212a}ite \u{17f}and Kite kite Sand sand fixed FIXED kITE",
        "Kiteſandfixed",
    ] {
        assert_parity(MixedUnicodeWords, MixedUnicodeWords.as_str(), haystack);
    }
    assert_parity(
        LargerMixedWords,
        LargerMixedWords.as_str(),
        "ABCDtail plain aBCdtail Abcdtail PLAin ABCDTAIL",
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
        "to\u{212a}en \u{212a}EY \u{17f}ecret pa\u{17f}\u{17f}word coo\u{212a}ie AUTH",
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
        "\u{3c2}IGMA \u{1e9e}ETA \u{212a}ELVIN",
    );
}

#[test]
fn captures_stay_on_the_full_matcher() {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new(
            r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
        )
        .expect("test fixture must compile or produce the expected match")
    });
    let haystack = "prefix UNRECOGNIZED FLAG suffix";
    let ours = Arguments
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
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
        "\u{43d}\u{435}\u{43e}\u{436}\u{438}\u{434}\u{430}\u{43d}\u{43d}\u{44b}\u{439} \u{430}\u{440}\u{433}\u{443}\u{43c}\u{435}\u{43d}\u{442} unknownish option invalidated flag \u{4e16}\u{754c} \u{17f}\u{17f}\u{17f} \u{212a}\u{212a} ".repeat(2_048)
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
