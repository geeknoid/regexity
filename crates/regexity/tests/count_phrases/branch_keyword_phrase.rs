#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ModePhrase, r"developer\s+mode|dan\s+mode|jailbreak");
regex!(
    RetryDelay,
    r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b"
);
regex!(
    MovementPhrases,
    r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b",
    dialect = Python
);
regex!(
    LateralPhrases,
    r"\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\b",
    dialect = Python
);
regex!(
    StreamPhrases,
    r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)"
);
regex!(
    ErrorKeywords,
    r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b"
);
regex!(
    PremiumStatus,
    r"(?i)\b(?:expires?\s+in|days?\s+left|premium\s+(?:active|expir(?:ed|ing))|api\s+limit|quota\s+used)\b"
);
regex!(
    NavigationPhrases,
    r"(?i)\b(?:Skip to main content|Back to top|Main navigation|Site navigation)\b"
);
regex!(ProtocolPort, r"\b(?:tcp|udp)\s+dpt:(\d+)\b");
regex!(EpisodeNumber, r"(?i)(?:episodio|ep|cap|capitulo)\s*(\d+)");
regex!(PathAssignment, r"(setenv\s+PATH|set\s+path\s*=)");
regex!(
    UsedToPhrases,
    r"\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\s+used to\b",
    dialect = Python
);
regex!(Hesitation, r"\b(hmm|mm|mhm|mmm|uh|um)\b", dialect = Python);
regex!(
    DeniedAction,
    r"user denied action|user denied tool|denied:\s*"
);
regex!(TaxIdentifier, r"\b(?:VAT|TIN)\s*[:#]?\s*(?:EU)?\d{2,9}\b");
regex!(ShortFirstPhrase, r"(ax|q)\s*(ax|q)");
regex!(SpacedShortPhrase, r"(ax|q)\s+(ax|q)");
regex!(OverlappingShortPhrase, r"(q|qx)\s*(ax|q)");
regex!(OverlappingShortTail, r"(ax|q)\s*(a|ab)\b");

fn assert_parity<R: Regex>(regexity: &R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} {haystack:?}"
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{pattern:?} {haystack:?}"
    );
}

#[test]
fn branch_specific_mode_phrases_preserve_order_and_unicode_whitespace() {
    let pattern = r"developer\s+mode|dan\s+mode|jailbreak";
    for haystack in [
        "",
        "developer mode",
        "developer\u{2003}mode",
        "dan\tmode",
        "jailbreak",
        "developer modejailbreak",
        "developer  modemode",
        "developer-mode danmode jail break",
        "jailbreak developer\nmode dan\u{3000}mode",
    ] {
        assert_parity(&ModePhrase, pattern, haystack);
    }
}

#[test]
fn keyword_continuations_preserve_optional_pieces_and_unicode() {
    let pattern = r"\b(?:VAT|TIN)\s*[:#]?\s*(?:EU)?\d{2,9}\b";
    for haystack in [
        "",
        "VAT",
        "VAT|TIN)",
        "VAT12",
        "TINEU12",
        "VAT:EU12 TIN#34",
        "VAT\u{2003}:\u{2002}EU١٢",
        "TIN\u{3000}٣٤",
        "xVAT12 VAT12x VAT1",
        "VATx TIN| VAT12 TIN#EU56",
        &format!("{} VAT:EU12 TIN٣٤", "VAT|TIN) VATx ".repeat(2_048)),
    ] {
        assert_parity(&TaxIdentifier, pattern, haystack);
    }
}

#[test]
fn one_byte_phrase_starts_preserve_priority_whitespace_and_nonoverlap() {
    for haystack in [
        "",
        "q",
        "axq",
        "qax",
        "qqq",
        "axaxax",
        "q\u{2003}ax ax\u{3000}q",
        "qxq qxax qxxq",
        "q\u{2003}zqax",
        &format!("{} q\u{2003}ax", "axe qz q\u{2003}z ".repeat(2_048)),
    ] {
        assert_parity(&ShortFirstPhrase, r"(ax|q)\s*(ax|q)", haystack);
        assert_parity(&SpacedShortPhrase, r"(ax|q)\s+(ax|q)", haystack);
        assert_parity(&OverlappingShortPhrase, r"(q|qx)\s*(ax|q)", haystack);
        assert_parity(&OverlappingShortTail, r"(ax|q)\s*(a|ab)\b", haystack);
    }
}

#[test]
fn retry_phrases_cover_branches_digits_suffix_priority_and_boundaries() {
    let pattern =
        r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b";
    for haystack in [
        "",
        "please wait 1 second",
        "PLEASE\u{2003}WAIT\u{2002}٢ seconds",
        "try again in 12 secs",
        "Try\tAgain\nIn\u{3000}٣\u{2003}s",
        "retry after 4 seconds",
        "retry after 5 second",
        "retry after 6 sec",
        "retry after 7 secs",
        "retry after 8 s",
        "pleaſe wait 9 ſ",
        "retry after 1 secondsx",
        "retry after seconds",
        "try again 3s",
        "please wait 1 sretry after 2s",
    ] {
        assert_parity(&RetryDelay, pattern, haystack);
    }
    assert_eq!(
        RetryDelay
            .captures("retry after 42 seconds")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("42")
    );
}

#[test]
fn dense_near_phrases_remain_linear_and_match_reference() {
    let modes = format!(
        "{} developer mode dan\u{2003}mode jailbreak",
        "developer-mode developer modeX danmode jail break ".repeat(2_048)
    );
    assert_parity(
        &ModePhrase,
        r"developer\s+mode|dan\s+mode|jailbreak",
        &modes,
    );

    let retries = format!(
        "{} retry after 12 seconds",
        "pleasewait 1s please wait xs try again in seconds retry after 1 sx ".repeat(2_048)
    );
    assert_parity(
        &RetryDelay,
        r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b",
        &retries,
    );
}

#[test]
fn separately_bounded_optional_phrases_match_reference() {
    let pattern = r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b";
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "cannot enter",
        "cannot normally travel",
        "cannot normally walk",
        "cannot go",
        "never enter",
        "never reach",
        "xcannot enter",
        "cannot enterx",
        "never normally reach",
        "cannot normally  enter",
        "cannot normally go never reach",
        &format!(
            "{} cannot normally enter never reach",
            "cannotx cannot normallyx neverx ".repeat(4_096)
        ),
    ] {
        assert_eq!(
            MovementPhrases.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            MovementPhrases
                .find(haystack)
                .map(|matched| matched.range()),
            reference.find(haystack).map(|matched| matched.range()),
            "{haystack:?}"
        );
    }
}

#[test]
fn deterministic_boundary_phrases_match_reference() {
    let used_to =
        r"\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\s+used to\b";
    for haystack in [
        "is used to",
        "be used to can be used to could be\u{2003}used to",
        "to be\tused to only\nused to",
        "xbe used to be used tox",
        &format!(
            "{} can be used to",
            "used to cannot be used toward could be used toward ".repeat(2_048)
        ),
    ] {
        let reference = regex::Regex::new(used_to)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            UsedToPhrases.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }

    let denied = r"user denied action|user denied tool|denied:\s*";
    for haystack in [
        "user denied action",
        "user denied tool denied:",
        "denied:\u{2003}\t\nnext",
        "user denied actions user denied",
        &format!(
            "{} user denied action",
            "user denied actor deniedx: user denies tool ".repeat(2_048)
        ),
    ] {
        assert_parity(&DeniedAction, denied, haystack);
    }
}

#[test]
fn captured_boundary_literal_phrases_preserve_priority() {
    let pattern = r"\b(hmm|mm|mhm|mmm|uh|um)\b";
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "hmm mm mhm mmm uh um",
        "xhmm hmmx _mm mm",
        "世界 hmm Ελληνικά um",
        &format!("{} mhm", "hm mmx mhmx mmmm uhh ".repeat(2_048)),
    ] {
        assert_parity(&Hesitation, pattern, haystack);
        assert_eq!(
            Hesitation
                .captures(haystack)
                .and_then(|captures| captures.get(1))
                .map(|matched| matched.as_str()),
            reference
                .captures(haystack)
                .and_then(|captures| captures.get(1))
                .map(|matched| matched.as_str()),
            "{haystack:?}"
        );
    }
}

#[test]
fn boundary_and_emoji_phrase_streams_match_reference() {
    let lateral = r"\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\b";
    let streams = r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)";
    for haystack in [
        "sideways; no lateral; lateral traversal; lateral level traversal",
        "escape sideways no lateral movement",
        "asideways sideways_ no lateralx",
        "世界 sideways Ελληνικά no lateral движение",
    ] {
        assert_parity(&LateralPhrases, lateral, haystack);
    }
    for haystack in [
        "🚫 no streams found",
        "⚠ streams filtered ⚠️ STREAM BLOCKED",
        "❗\u{2003}no\u{2002}stream\u{3000}available",
        "ℹ filtered ℹ️ streams blocked",
        "🚫 streams filter ⚠️ no streams",
    ] {
        assert_parity(&StreamPhrases, streams, haystack);
    }
}

#[test]
fn long_unicode_and_dense_phrase_candidates_match_reference() {
    let lateral = format!(
        "{} sideways no lateral movement",
        "lateral level traverse escape sideway no lateralx 世界 Ελληνικά ".repeat(2_048)
    );
    assert_parity(
        &LateralPhrases,
        r"\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\b",
        &lateral,
    );

    let streams = format!(
        "{} 🚫 no streams available",
        "⚠️ no stream availablе ❗ streams filter ℹ️ blocked Ελληνικά ".repeat(2_048)
    );
    assert_parity(
        &StreamPhrases,
        r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)",
        &streams,
    );
}

#[test]
fn folded_boundary_suffixes_and_navigation_match_reference() {
    let errors = r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b";
    for haystack in [
        "error exception fail failed failure fatal critical crash panic",
        "FAILURE failed fail",
        "ſailure CRITICAL",
        "errors failurex xpanic panic",
    ] {
        assert_parity(&ErrorKeywords, errors, haystack);
    }

    let premium = r"(?i)\b(?:expires?\s+in|days?\s+left|premium\s+(?:active|expir(?:ed|ing))|api\s+limit|quota\s+used)\b";
    for haystack in [
        "expire in expires in day left days left",
        "PREMIUM ACTIVE premium expired premium expiring",
        "api limit quota used",
        "expire\u{2003}in premium\u{3000}active",
        "expiresin premium expire api limits",
    ] {
        assert_parity(&PremiumStatus, premium, haystack);
    }

    let navigation =
        r"(?i)\b(?:Skip to main content|Back to top|Main navigation|Site navigation)\b";
    assert_parity(
        &NavigationPhrases,
        navigation,
        "ſkip to main content BACK TO TOP main navigation site navigation",
    );
}

#[test]
fn folded_boundary_dense_unicode_candidates_match_reference() {
    let errors = format!(
        "{} FAILURE panic",
        "errorish except failx failurex fatality criticality crashed panicked 世界 ſail "
            .repeat(2_048)
    );
    assert_parity(
        &ErrorKeywords,
        r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b",
        &errors,
    );

    let premium = format!(
        "{} premium expiring quota used",
        "expiresin dayleft premium expire api limits quota user Ελληνικά ſite ".repeat(2_048)
    );
    assert_parity(
        &PremiumStatus,
        r"(?i)\b(?:expires?\s+in|days?\s+left|premium\s+(?:active|expir(?:ed|ing))|api\s+limit|quota\s+used)\b",
        &premium,
    );

    let reference =
        regex::Regex::new(r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b")
            .expect("test fixture must compile or produce the expected match");
    let ours = ErrorKeywords
        .captures("prefix FAILURE suffix")
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures("prefix FAILURE suffix")
        .expect("test fixture must compile or produce the expected match");
    for group in 0..ErrorKeywords.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str())
        );
    }
}

#[test]
fn keyword_class_records_preserve_unicode_fields_and_boundaries() {
    for haystack in [
        "tcp dpt:80 udp\u{2003}dpt:٤٤٣",
        "xtcp dpt:80 tcp dpt:80x udp dpt:",
        "tcp\tdpt:١ udp\ndpt:22",
        &format!("{} tcp dpt:65535", "tcp dpt:x udp dpt: ".repeat(2_048)),
    ] {
        assert_parity(&ProtocolPort, r"\b(?:tcp|udp)\s+dpt:(\d+)\b", haystack);
    }
    assert_eq!(
        ProtocolPort
            .captures("tcp dpt:443")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("443")
    );
}

#[test]
fn folded_keyword_digit_records_preserve_priority_and_unicode_digits() {
    let pattern = r"(?i)(?:episodio|ep|cap|capitulo)\s*(\d+)";
    for haystack in [
        "ep1 episodio ٢ cap\t3 CAPITULO\u{2003}٤",
        "capitulo9 cap8 episodio7 ep6",
        "ePISODIO١ capitulo ep capx1",
        "epi1 capi2 episodiox3",
        &format!("{} episodio 42", "ep cap capitulo episodio ".repeat(2_048)),
    ] {
        assert_parity(&EpisodeNumber, pattern, haystack);
    }
    assert_eq!(
        EpisodeNumber
            .captures("capitulo 12")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("12")
    );
}

#[test]
fn reverse_literal_records_preserve_branch_order_and_unicode_whitespace() {
    let pattern = r"(setenv\s+PATH|set\s+path\s*=)";
    for haystack in [
        "setenv PATH set path=",
        "setenv\u{2003}PATH set\tpath\u{3000}=",
        "setenvPATH setpath= set path",
        "xsetenv PATH set  path =",
        &format!(
            "{} setenv PATH",
            "PATH = setenvPATH setpath= ".repeat(2_048)
        ),
    ] {
        assert_parity(&PathAssignment, pattern, haystack);
    }
    assert_eq!(
        PathAssignment
            .captures("set path =")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("set path =")
    );
}
