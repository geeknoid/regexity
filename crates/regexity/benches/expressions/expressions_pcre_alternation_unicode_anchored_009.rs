//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_009";
regexity::regex!(
    Native0,
    "; {0,2}(LG-)([A-Z]{1,2}\\d{2,}[^,;/\\)\\(]*?)(?:Build| V\\d+|[,;/\\)\\(]|$)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(LG-)([A-Z]{1,2}\\d{2,}[^,;/\\)\\(]*?)(?:Build| V\\d+|[,;/\\)\\(]|$)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; ?(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|) Build\\b",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; ?(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|) Build\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(ARIZONA|(?:ATLAS|Atlas) W|D930|Grand (?:[SX][^;]{0,200}?|Era|Memo[^;]{0,200}?)|JOE|(?:Kis|KIS)\\b[^;]{0,200}?|Libra|Light [^;]{0,200}?|N8[056][01]|N850L|N8000|N9[15]\\d{2}|N9810|NX501|Optik|(?:Vip )Racer[^;]{0,200}?|RacerII|RACERII|San Francisco[^;]{0,200}?|V9[AC]|V55|V881|Z[679][0-9]{2}[A-z]?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(ARIZONA|(?:ATLAS|Atlas) W|D930|Grand (?:[SX][^;]{0,200}?|Era|Memo[^;]{0,200}?)|JOE|(?:Kis|KIS)\\b[^;]{0,200}?|Libra|Light [^;]{0,200}?|N8[056][01]|N850L|N8000|N9[15]\\d{2}|N9810|NX501|Optik|(?:Vip )Racer[^;]{0,200}?|RacerII|RACERII|San Francisco[^;]{0,200}?|V9[AC]|V55|V881|Z[679][0-9]{2}[A-z]?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "<a(?:rea)?[^a-z0-9>]+([^>]*?)(?:>|$)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "<a(?:rea)?[^a-z0-9>]+([^>]*?)(?:>|$)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "https?://(?:central|repo\\d+)\\.maven\\.org/maven2/(.+)$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "https?://(?:central|repo\\d+)\\.maven\\.org/maven2/(.+)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "#\\ssteep:ignore(\\s|\\z)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "#\\ssteep:ignore(\\s|\\z)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    " (?: \\A | [^\\\\] ) (?: \\\\\\\\)* [\\$\\@] ",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    " (?: \\A | [^\\\\] ) (?: \\\\\\\\)* [\\$\\@] ",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "-(?:\\d+x\\d+|scaled|rotated)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "-(?:\\d+x\\d+|scaled|rotated)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:[;,] {0,2}|^)(?:htccn_chs-|)HTC[ _-]?([^;]{1,200}?)(?: {0,2}Build|clay|Android|-?Mozilla| Opera| Profile| UNTRUSTED|[;/\\(\\)]|$)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:[;,] {0,2}|^)(?:htccn_chs-|)HTC[ _-]?([^;]{1,200}?)(?: {0,2}Build|clay|Android|-?Mozilla| Opera| Profile| UNTRUSTED|[;/\\(\\)]|$)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:/Taps/[\\w-]+|^)/(homebrew-[\\w-]+)/",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:/Taps/[\\w-]+|^)/(homebrew-[\\w-]+)/",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?:; {0,2}|^)((?:GT\\-[BIiNPS]\\d{4}|I9\\d{2}0[A-Za-z\\+]?\\b)[^;/\\)]*?)(?:Build|Linux|MIUI|[;/\\)])",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?:; {0,2}|^)((?:GT\\-[BIiNPS]\\d{4}|I9\\d{2}0[A-Za-z\\+]?\\b)[^;/\\)]*?)(?:Build|Linux|MIUI|[;/\\)])",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?:^|[._-]?)v?(\\d{4}-\\d{2}-\\d{2})",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?:^|[._-]?)v?(\\d{4}-\\d{2}-\\d{2})",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:^|\\W)[+\\-<>~\"()]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:^|\\W)[+\\-<>~\"()]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?:^|\\s)net-", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?:^|\\s)net-", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?:^|,)\\s*welcome(?:\\s*,|$)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?:^|,)\\s*welcome(?:\\s*,|$)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?:^|; )SAMSUNG\\-([A-Za-z0-9\\-]{1,50}).{0,200} Bada/",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?:^|; )SAMSUNG\\-([A-Za-z0-9\\-]{1,50}).{0,200} Bada/",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:ARCHOS|Archos)[ _]?(.{0,200}?)(?: Build|[;/\\(\\)\\-]|$)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:ARCHOS|Archos)[ _]?(.{0,200}?)(?: Build|[;/\\(\\)\\-]|$)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?:MSIE|XBMC).{0,200}\\b(Xbox)\\b",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?:MSIE|XBMC).{0,200}\\b(Xbox)\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?:sourceforge\\.net|sf\\.net)/.*/download$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?:sourceforge\\.net|sf\\.net)/.*/download$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(^\\s*<\\!--)|(-->\\s*$)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(^\\s*<\\!--)|(-->\\s*$)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(Predicted genes)|(Gene)|\\s+\\#",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(Predicted genes)|(Gene)|\\s+\\#", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^[\\pZ\\p{Cc}\\p{Cf}]+|[\\pZ\\p{Cc}\\p{Cf}]+$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^[\\pZ\\p{Cc}\\p{Cf}]+|[\\pZ\\p{Cc}\\p{Cf}]+$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(?:^[^\\[]+)|\\[[^]]*\\]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(?:^[^\\[]+)|\\[[^]]*\\]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\?|^null\\s*\\||\\s*\\|\\s*null$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\?|^null\\s*\\||\\s*\\|\\s*null$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A%Q[^\"]+\\z|'", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A%Q[^\"]+\\z|'", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\A```(?:json)?\\s*|\\s*```\\z", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\A```(?:json)?\\s*|\\s*```\\z", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\bid\\b|id_\\w+|\\bid[A-Z]\\w+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\bid\\b|id_\\w+|\\bid[A-Z]\\w+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[\\s'\"\\:\\{\\}\\[\\],&\\*\\#\\?] | \\A[\\-?|<>=!%@`\\p{Zs}]",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "[\\s'\"\\:\\{\\}\\[\\],&\\*\\#\\?] | \\A[\\-?|<>=!%@`\\p{Zs}]",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\^(.?)|([^^\"]+)|(\"[^\"]*(?:\"|\\z))",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\^(.?)|([^^\"]+)|(\"[^\"]*(?:\"|\\z))",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "use\\s+version\\b|version\\->|qv\\(",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "use\\s+version\\b|version\\->|qv\\(",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "[\\[\\]:`\\{\\}#'\";\\(\\)\\|\\$,\\.\\d\\s!?=]|(?i)^[+\\-]?(inf(inity)?|nan)$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "[\\[\\]:`\\{\\}#'\";\\(\\)\\|\\$,\\.\\d\\s!?=]|(?i)^[+\\-]?(inf(inity)?|nan)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?x)\\s | $ | (?:// | /\\*)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?x)\\s | $ | (?:// | /\\*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3983usize,
        id: "062f99d1e5f97b99",
        pattern: "; {0,2}(LG-)([A-Z]{1,2}\\d{2,}[^,;/\\)\\(]*?)(?:Build| V\\d+|[,;/\\)\\(]|$)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 3764usize,
        id: "e6f2693ec00f76c5",
        pattern: "; ?(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|) Build\\b",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 3884usize,
        id: "b73f9dd2aad17640",
        pattern: "; {0,2}(ARIZONA|(?:ATLAS|Atlas) W|D930|Grand (?:[SX][^;]{0,200}?|Era|Memo[^;]{0,200}?)|JOE|(?:Kis|KIS)\\b[^;]{0,200}?|Libra|Light [^;]{0,200}?|N8[056][01]|N850L|N8000|N9[15]\\d{2}|N9810|NX501|Optik|(?:Vip )Racer[^;]{0,200}?|RacerII|RACERII|San Francisco[^;]{0,200}?|V9[AC]|V55|V881|Z[679][0-9]{2}[A-z]?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 4352usize,
        id: "d27a98193ceaddba",
        pattern: "<a(?:rea)?[^a-z0-9>]+([^>]*?)(?:>|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 13414usize,
        id: "2f9f53cfc22f1075",
        pattern: "https?://(?:central|repo\\d+)\\.maven\\.org/maven2/(.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 333usize,
        id: "31d2407efc08d9f6",
        pattern: "#\\ssteep:ignore(\\s|\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/commented_keyword.rb",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 105usize,
        id: "08f6fb2e0e70f5c8",
        pattern: " (?: \\A | [^\\\\] ) (?: \\\\\\\\)* [\\$\\@] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils/PPI.pm",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 3295usize,
        id: "dc18f6fcf53ac48f",
        pattern: "-(?:\\d+x\\d+|scaled|rotated)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 934usize,
        id: "e0f542fe8e82577d",
        pattern: "(?:[;,] {0,2}|^)(?:htccn_chs-|)HTC[ _-]?([^;]{1,200}?)(?: {0,2}Build|clay|Android|-?Mozilla| Opera| Profile| UNTRUSTED|[;/\\(\\)]|$)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 880usize,
        id: "6fe613d61c66a716",
        pattern: "(?:/Taps/[\\w-]+|^)/(homebrew-[\\w-]+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/extend/formula_cop.rb",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 893usize,
        id: "f9857d5da4361777",
        pattern: "(?:; {0,2}|^)((?:GT\\-[BIiNPS]\\d{4}|I9\\d{2}0[A-Za-z\\+]?\\b)[^;/\\)]*?)(?:Build|Linux|MIUI|[;/\\)])",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1048usize,
        id: "b306fc952804fb1c",
        pattern: "(?:^|[._-]?)v?(\\d{4}-\\d{2}-\\d{2})",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1061usize,
        id: "61190d7cb30bdf9f",
        pattern: "(?:^|\\W)[+\\-<>~\"()]",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Mysql.pm",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1075usize,
        id: "791460dbd4157072",
        pattern: "(?:^|\\s)net-",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/list-bad-rules",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1036usize,
        id: "1936d6b2ba49ef69",
        pattern: "(?:^|,)\\s*welcome(?:\\s*,|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/article.rb",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1042usize,
        id: "8ed08467a2da0afa",
        pattern: "(?:^|; )SAMSUNG\\-([A-Za-z0-9\\-]{1,50}).{0,200} Bada/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 897usize,
        id: "900a6f1d1fd83f75",
        pattern: "(?:ARCHOS|Archos)[ _]?(.{0,200}?)(?: Build|[;/\\(\\)\\-]|$)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 913usize,
        id: "72fd69679a143817",
        pattern: "(?:MSIE|XBMC).{0,200}\\b(Xbox)\\b",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1113usize,
        id: "12f5df6a46a05c02",
        pattern: "(?:sourceforge\\.net|sf\\.net)/.*/download$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version/parser.rb",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 2911usize,
        id: "1d227dfadd351576",
        pattern: "(^\\s*<\\!--)|(-->\\s*$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 9586usize,
        id: "dceae5fc0121906d",
        pattern: "^(Predicted genes)|(Gene)|\\s+\\#",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Glimmer.pm",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 11257usize,
        id: "cf41acae291d1745",
        pattern: "^[\\pZ\\p{Cc}\\p{Cf}]+|[\\pZ\\p{Cc}\\p{Cf}]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Form/Util/StringUtil.php",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1031usize,
        id: "3dbd3f03814ef6f8",
        pattern: "(?:^[^\\[]+)|\\[[^]]*\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Upload.php",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 11866usize,
        id: "c94f6c6e87a0d261",
        pattern: "^\\?|^null\\s*\\||\\s*\\|\\s*null$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Input/File/InputFileType.php",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 6968usize,
        id: "d1d609088ea12f82",
        pattern: "\\A%Q[^\"]+\\z|'",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/redundant_percent_q.rb",
        dialect: "pcre",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 7202usize,
        id: "95985bf82c529bb3",
        pattern: "\\A```(?:json)?\\s*|\\s*```\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/articles/detect_code_block_languages.rb",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 7917usize,
        id: "cf9dcb6833b041cb",
        pattern: "\\bid\\b|id_\\w+|\\bid[A-Z]\\w+",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/AddressFormat.php",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 5724usize,
        id: "7a57858ff042a35e",
        pattern: "[\\s'\"\\:\\{\\}\\[\\],&\\*\\#\\?] | \\A[\\-?|<>=!%@`\\p{Zs}]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Escaper.php",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 7562usize,
        id: "7e8f71dfec4fb20a",
        pattern: "\\^(.?)|([^^\"]+)|(\"[^\"]*(?:\"|\\z))",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Win32/ShellQuote.pm",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 13860usize,
        id: "403365eaef7b6b9e",
        pattern: "use\\s+version\\b|version\\->|qv\\(",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 5641usize,
        id: "6230bcf0c811a4eb",
        pattern: "[\\[\\]:`\\{\\}#'\";\\(\\)\\|\\$,\\.\\d\\s!?=]|(?i)^[+\\-]?(inf(inity)?|nan)$",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-utils/src/quoting.rs#L10",
        dialect: "pcre",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1778usize,
        id: "ea8a7df1de7478b9",
        pattern: "(?x)\\s | $ | (?:// | /\\*)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_062f99d1e5f97b99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_062F99D1E5F97B99,
        GROUP_NAME,
        "count_pcre_0_2_lg_a_062f99d1e5f97b99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::space_run(args = (8usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::alternating(args = (10usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_062f99d1e5f97b99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_062f99d1e5f97b99)]
    fn native_062f99d1e5f97b99(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_062f99d1e5f97b99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_062f99d1e5f97b99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_062F99D1E5F97B99,
        GROUP_NAME,
        "count_rust_0_2_lg_a_062f99d1e5f97b99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_062f99d1e5f97b99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_062f99d1e5f97b99)]
    fn rust_062f99d1e5f97b99(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_062f99d1e5f97b99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_062f99d1e5f97b99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_062F99D1E5F97B99,
        GROUP_NAME,
        "count_rust_0_2_lg_a_062f99d1e5f97b99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_062f99d1e5f97b99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_062f99d1e5f97b99)]
    fn reference_062f99d1e5f97b99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_062f99d1e5f97b99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6f2693ec00f76c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6F2693EC00F76C5,
        GROUP_NAME,
        "count_pcre_silk_d_d_0_e6f2693ec00f76c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6f2693ec00f76c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6f2693ec00f76c5)]
    fn native_e6f2693ec00f76c5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6f2693ec00f76c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f2693ec00f76c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6F2693EC00F76C5,
        GROUP_NAME,
        "count_rust_silk_d_d_0_e6f2693ec00f76c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f2693ec00f76c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f2693ec00f76c5)]
    fn rust_e6f2693ec00f76c5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f2693ec00f76c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f2693ec00f76c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F2693EC00F76C5,
        GROUP_NAME,
        "count_rust_silk_d_d_0_e6f2693ec00f76c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f2693ec00f76c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f2693ec00f76c5)]
    fn reference_e6f2693ec00f76c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f2693ec00f76c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b73f9dd2aad17640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B73F9DD2AAD17640,
        GROUP_NAME,
        "count_pcre_0_2_arizona_atlas_b73f9dd2aad17640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::space_run(args = (8usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::alternating(args = (10usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b73f9dd2aad17640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b73f9dd2aad17640)]
    fn native_b73f9dd2aad17640(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b73f9dd2aad17640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b73f9dd2aad17640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B73F9DD2AAD17640,
        GROUP_NAME,
        "count_rust_0_2_arizona_atlas_b73f9dd2aad17640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b73f9dd2aad17640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b73f9dd2aad17640)]
    fn rust_b73f9dd2aad17640(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b73f9dd2aad17640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b73f9dd2aad17640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B73F9DD2AAD17640,
        GROUP_NAME,
        "count_rust_0_2_arizona_atlas_b73f9dd2aad17640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b73f9dd2aad17640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b73f9dd2aad17640)]
    fn reference_b73f9dd2aad17640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b73f9dd2aad17640"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d27a98193ceaddba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D27A98193CEADDBA,
        GROUP_NAME,
        "count_pcre_a_rea_a_z0_d27a98193ceaddba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::space_run(args = (8usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::alternating(args = (10usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d27a98193ceaddba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d27a98193ceaddba)]
    fn native_d27a98193ceaddba(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d27a98193ceaddba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d27a98193ceaddba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D27A98193CEADDBA,
        GROUP_NAME,
        "count_rust_a_rea_a_z0_d27a98193ceaddba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d27a98193ceaddba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d27a98193ceaddba)]
    fn rust_d27a98193ceaddba(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d27a98193ceaddba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d27a98193ceaddba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D27A98193CEADDBA,
        GROUP_NAME,
        "count_rust_a_rea_a_z0_d27a98193ceaddba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d27a98193ceaddba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d27a98193ceaddba)]
    fn reference_d27a98193ceaddba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d27a98193ceaddba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f9f53cfc22f1075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F9F53CFC22F1075,
        GROUP_NAME,
        "count_pcre_https_central_repo_d_2f9f53cfc22f1075"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f9f53cfc22f1075)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f9f53cfc22f1075)]
    fn native_2f9f53cfc22f1075(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f9f53cfc22f1075"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f9f53cfc22f1075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F9F53CFC22F1075,
        GROUP_NAME,
        "count_rust_https_central_repo_d_2f9f53cfc22f1075"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f9f53cfc22f1075)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f9f53cfc22f1075)]
    fn rust_2f9f53cfc22f1075(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f9f53cfc22f1075"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f9f53cfc22f1075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F9F53CFC22F1075,
        GROUP_NAME,
        "count_rust_https_central_repo_d_2f9f53cfc22f1075"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f9f53cfc22f1075)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f9f53cfc22f1075)]
    fn reference_2f9f53cfc22f1075(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f9f53cfc22f1075"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31d2407efc08d9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31D2407EFC08D9F6,
        GROUP_NAME,
        "count_pcre_ssteep_ignore_s_z_31d2407efc08d9f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31d2407efc08d9f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31d2407efc08d9f6)]
    fn native_31d2407efc08d9f6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31d2407efc08d9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31d2407efc08d9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31D2407EFC08D9F6,
        GROUP_NAME,
        "count_rust_ssteep_ignore_s_z_31d2407efc08d9f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31d2407efc08d9f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31d2407efc08d9f6)]
    fn rust_31d2407efc08d9f6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31d2407efc08d9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31d2407efc08d9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31D2407EFC08D9F6,
        GROUP_NAME,
        "count_rust_ssteep_ignore_s_z_31d2407efc08d9f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31d2407efc08d9f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31d2407efc08d9f6)]
    fn reference_31d2407efc08d9f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31d2407efc08d9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08f6fb2e0e70f5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08F6FB2E0E70F5C8, GROUP_NAME, "count_rust_a_08f6fb2e0e70f5c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08f6fb2e0e70f5c8)]
    fn rust_08f6fb2e0e70f5c8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08f6fb2e0e70f5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08f6fb2e0e70f5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08F6FB2E0E70F5C8,
        GROUP_NAME,
        "count_rust_a_08f6fb2e0e70f5c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08f6fb2e0e70f5c8)]
    fn reference_08f6fb2e0e70f5c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08f6fb2e0e70f5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc18f6fcf53ac48f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC18F6FCF53AC48F,
        GROUP_NAME,
        "count_pcre_d_x_d_scaled_dc18f6fcf53ac48f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc18f6fcf53ac48f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc18f6fcf53ac48f)]
    fn native_dc18f6fcf53ac48f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc18f6fcf53ac48f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc18f6fcf53ac48f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC18F6FCF53AC48F,
        GROUP_NAME,
        "count_rust_d_x_d_scaled_dc18f6fcf53ac48f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc18f6fcf53ac48f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc18f6fcf53ac48f)]
    fn rust_dc18f6fcf53ac48f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc18f6fcf53ac48f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc18f6fcf53ac48f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC18F6FCF53AC48F,
        GROUP_NAME,
        "count_rust_d_x_d_scaled_dc18f6fcf53ac48f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc18f6fcf53ac48f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc18f6fcf53ac48f)]
    fn reference_dc18f6fcf53ac48f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc18f6fcf53ac48f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0f542fe8e82577d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0F542FE8E82577D,
        GROUP_NAME,
        "count_pcre_0_2_htccn_chs_e0f542fe8e82577d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0f542fe8e82577d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0f542fe8e82577d)]
    fn native_e0f542fe8e82577d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0f542fe8e82577d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0f542fe8e82577d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0F542FE8E82577D,
        GROUP_NAME,
        "count_rust_0_2_htccn_chs_e0f542fe8e82577d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0f542fe8e82577d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0f542fe8e82577d)]
    fn rust_e0f542fe8e82577d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0f542fe8e82577d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0f542fe8e82577d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0F542FE8E82577D,
        GROUP_NAME,
        "count_rust_0_2_htccn_chs_e0f542fe8e82577d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0f542fe8e82577d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0f542fe8e82577d)]
    fn reference_e0f542fe8e82577d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0f542fe8e82577d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fe613d61c66a716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FE613D61C66A716,
        GROUP_NAME,
        "count_pcre_taps_w_homebrew_w_6fe613d61c66a716"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fe613d61c66a716)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fe613d61c66a716)]
    fn native_6fe613d61c66a716(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fe613d61c66a716"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fe613d61c66a716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FE613D61C66A716,
        GROUP_NAME,
        "count_rust_taps_w_homebrew_w_6fe613d61c66a716"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fe613d61c66a716)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fe613d61c66a716)]
    fn rust_6fe613d61c66a716(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fe613d61c66a716"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fe613d61c66a716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FE613D61C66A716,
        GROUP_NAME,
        "count_rust_taps_w_homebrew_w_6fe613d61c66a716"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fe613d61c66a716)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fe613d61c66a716)]
    fn reference_6fe613d61c66a716(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fe613d61c66a716"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9857d5da4361777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9857D5DA4361777,
        GROUP_NAME,
        "count_pcre_0_2_gt_biinps_f9857d5da4361777"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9857d5da4361777)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9857d5da4361777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9857d5da4361777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9857d5da4361777)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9857d5da4361777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9857d5da4361777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9857d5da4361777)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9857d5da4361777)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9857d5da4361777)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9857d5da4361777)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9857d5da4361777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9857d5da4361777)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9857d5da4361777)]
    fn native_f9857d5da4361777(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9857d5da4361777"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9857d5da4361777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9857D5DA4361777,
        GROUP_NAME,
        "count_rust_0_2_gt_biinps_f9857d5da4361777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9857d5da4361777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9857d5da4361777)]
    fn rust_f9857d5da4361777(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9857d5da4361777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9857d5da4361777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9857D5DA4361777,
        GROUP_NAME,
        "count_rust_0_2_gt_biinps_f9857d5da4361777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9857d5da4361777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9857d5da4361777)]
    fn reference_f9857d5da4361777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9857d5da4361777"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b306fc952804fb1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B306FC952804FB1C,
        GROUP_NAME,
        "count_pcre_v_d_4_d_b306fc952804fb1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b306fc952804fb1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b306fc952804fb1c)]
    fn native_b306fc952804fb1c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b306fc952804fb1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b306fc952804fb1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B306FC952804FB1C,
        GROUP_NAME,
        "count_rust_v_d_4_d_b306fc952804fb1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b306fc952804fb1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b306fc952804fb1c)]
    fn rust_b306fc952804fb1c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b306fc952804fb1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b306fc952804fb1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B306FC952804FB1C,
        GROUP_NAME,
        "count_rust_v_d_4_d_b306fc952804fb1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b306fc952804fb1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b306fc952804fb1c)]
    fn reference_b306fc952804fb1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b306fc952804fb1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61190d7cb30bdf9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61190D7CB30BDF9F, GROUP_NAME, "count_rust_w_61190d7cb30bdf9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61190d7cb30bdf9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61190d7cb30bdf9f)]
    fn rust_61190d7cb30bdf9f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61190d7cb30bdf9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61190d7cb30bdf9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61190D7CB30BDF9F,
        GROUP_NAME,
        "count_rust_w_61190d7cb30bdf9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61190d7cb30bdf9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61190d7cb30bdf9f)]
    fn reference_61190d7cb30bdf9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61190d7cb30bdf9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_791460dbd4157072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_791460DBD4157072, GROUP_NAME, "count_rust_s_net_791460dbd4157072")]
    #[bench::empty(args = (0usize), setup = setup_rust_791460dbd4157072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_791460dbd4157072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_791460dbd4157072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_791460dbd4157072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_791460dbd4157072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_791460dbd4157072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_791460dbd4157072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_791460dbd4157072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_791460dbd4157072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_791460dbd4157072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_791460dbd4157072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_791460dbd4157072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_791460dbd4157072)]
    fn rust_791460dbd4157072(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_791460dbd4157072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_791460dbd4157072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_791460DBD4157072,
        GROUP_NAME,
        "count_rust_s_net_791460dbd4157072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_791460dbd4157072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_791460dbd4157072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_791460dbd4157072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_791460dbd4157072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_791460dbd4157072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_791460dbd4157072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_791460dbd4157072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_791460dbd4157072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_791460dbd4157072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_791460dbd4157072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_791460dbd4157072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_791460dbd4157072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_791460dbd4157072)]
    fn reference_791460dbd4157072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_791460dbd4157072"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1936d6b2ba49ef69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1936D6B2BA49EF69,
        GROUP_NAME,
        "count_pcre_s_welcome_s_1936d6b2ba49ef69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::space_run(args = (8usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::alternating(args = (10usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1936d6b2ba49ef69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1936d6b2ba49ef69)]
    fn native_1936d6b2ba49ef69(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1936d6b2ba49ef69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1936d6b2ba49ef69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1936D6B2BA49EF69,
        GROUP_NAME,
        "count_rust_s_welcome_s_1936d6b2ba49ef69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1936d6b2ba49ef69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1936d6b2ba49ef69)]
    fn rust_1936d6b2ba49ef69(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1936d6b2ba49ef69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1936d6b2ba49ef69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1936D6B2BA49EF69,
        GROUP_NAME,
        "count_rust_s_welcome_s_1936d6b2ba49ef69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1936d6b2ba49ef69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1936d6b2ba49ef69)]
    fn reference_1936d6b2ba49ef69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1936d6b2ba49ef69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ed08467a2da0afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ED08467A2DA0AFA,
        GROUP_NAME,
        "count_pcre_samsung_a_za_z0_8ed08467a2da0afa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ed08467a2da0afa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ed08467a2da0afa)]
    fn native_8ed08467a2da0afa(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ed08467a2da0afa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ed08467a2da0afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ED08467A2DA0AFA,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_8ed08467a2da0afa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ed08467a2da0afa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ed08467a2da0afa)]
    fn rust_8ed08467a2da0afa(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ed08467a2da0afa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ed08467a2da0afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ED08467A2DA0AFA,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_8ed08467a2da0afa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ed08467a2da0afa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ed08467a2da0afa)]
    fn reference_8ed08467a2da0afa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ed08467a2da0afa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_900a6f1d1fd83f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_900A6F1D1FD83F75,
        GROUP_NAME,
        "count_pcre_archos_archos_0_200_900a6f1d1fd83f75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::space_run(args = (8usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::alternating(args = (10usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_900a6f1d1fd83f75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_900a6f1d1fd83f75)]
    fn native_900a6f1d1fd83f75(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_900a6f1d1fd83f75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_900a6f1d1fd83f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_900A6F1D1FD83F75,
        GROUP_NAME,
        "count_rust_archos_archos_0_200_900a6f1d1fd83f75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_900a6f1d1fd83f75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_900a6f1d1fd83f75)]
    fn rust_900a6f1d1fd83f75(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_900a6f1d1fd83f75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_900a6f1d1fd83f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_900A6F1D1FD83F75,
        GROUP_NAME,
        "count_rust_archos_archos_0_200_900a6f1d1fd83f75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_900a6f1d1fd83f75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_900a6f1d1fd83f75)]
    fn reference_900a6f1d1fd83f75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_900a6f1d1fd83f75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72fd69679a143817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72FD69679A143817,
        GROUP_NAME,
        "count_rust_msie_xbmc_0_200_72fd69679a143817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72fd69679a143817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72fd69679a143817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72fd69679a143817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72fd69679a143817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72fd69679a143817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72fd69679a143817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72fd69679a143817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72fd69679a143817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72fd69679a143817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72fd69679a143817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72fd69679a143817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72fd69679a143817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72fd69679a143817)]
    fn rust_72fd69679a143817(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72fd69679a143817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72fd69679a143817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72FD69679A143817,
        GROUP_NAME,
        "count_rust_msie_xbmc_0_200_72fd69679a143817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72fd69679a143817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72fd69679a143817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72fd69679a143817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72fd69679a143817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72fd69679a143817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72fd69679a143817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72fd69679a143817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72fd69679a143817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72fd69679a143817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72fd69679a143817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72fd69679a143817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72fd69679a143817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72fd69679a143817)]
    fn reference_72fd69679a143817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72fd69679a143817"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12f5df6a46a05c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12F5DF6A46A05C02,
        GROUP_NAME,
        "count_pcre_sourceforge_net_sf_net_12f5df6a46a05c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::space_run(args = (8usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::alternating(args = (10usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12f5df6a46a05c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12f5df6a46a05c02)]
    fn native_12f5df6a46a05c02(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12f5df6a46a05c02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12f5df6a46a05c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12F5DF6A46A05C02,
        GROUP_NAME,
        "count_rust_sourceforge_net_sf_net_12f5df6a46a05c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12f5df6a46a05c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12f5df6a46a05c02)]
    fn rust_12f5df6a46a05c02(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12f5df6a46a05c02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12f5df6a46a05c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12F5DF6A46A05C02,
        GROUP_NAME,
        "count_rust_sourceforge_net_sf_net_12f5df6a46a05c02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12f5df6a46a05c02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12f5df6a46a05c02)]
    fn reference_12f5df6a46a05c02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12f5df6a46a05c02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d227dfadd351576(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1D227DFADD351576, GROUP_NAME, "count_pcre_s_s_1d227dfadd351576")]
    #[bench::empty(args = (0usize), setup = setup_native_1d227dfadd351576)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d227dfadd351576)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d227dfadd351576)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d227dfadd351576)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d227dfadd351576)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d227dfadd351576)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d227dfadd351576)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d227dfadd351576)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d227dfadd351576)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d227dfadd351576)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d227dfadd351576)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d227dfadd351576)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d227dfadd351576)]
    fn native_1d227dfadd351576(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d227dfadd351576"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d227dfadd351576(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D227DFADD351576, GROUP_NAME, "count_rust_s_s_1d227dfadd351576")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d227dfadd351576)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d227dfadd351576)]
    fn rust_1d227dfadd351576(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d227dfadd351576"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d227dfadd351576(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D227DFADD351576,
        GROUP_NAME,
        "count_rust_s_s_1d227dfadd351576"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d227dfadd351576)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d227dfadd351576)]
    fn reference_1d227dfadd351576(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d227dfadd351576"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dceae5fc0121906d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCEAE5FC0121906D,
        GROUP_NAME,
        "count_rust_predicted_genes_gene_s_dceae5fc0121906d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dceae5fc0121906d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dceae5fc0121906d)]
    fn rust_dceae5fc0121906d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dceae5fc0121906d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dceae5fc0121906d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCEAE5FC0121906D,
        GROUP_NAME,
        "count_rust_predicted_genes_gene_s_dceae5fc0121906d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dceae5fc0121906d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dceae5fc0121906d)]
    fn reference_dceae5fc0121906d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dceae5fc0121906d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf41acae291d1745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF41ACAE291D1745,
        GROUP_NAME,
        "count_pcre_pz_p_cc_p_cf41acae291d1745"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf41acae291d1745)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf41acae291d1745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf41acae291d1745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf41acae291d1745)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf41acae291d1745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf41acae291d1745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf41acae291d1745)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf41acae291d1745)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf41acae291d1745)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf41acae291d1745)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf41acae291d1745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf41acae291d1745)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf41acae291d1745)]
    fn native_cf41acae291d1745(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf41acae291d1745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf41acae291d1745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF41ACAE291D1745,
        GROUP_NAME,
        "count_rust_pz_p_cc_p_cf41acae291d1745"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf41acae291d1745)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf41acae291d1745)]
    fn rust_cf41acae291d1745(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf41acae291d1745"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf41acae291d1745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF41ACAE291D1745,
        GROUP_NAME,
        "count_rust_pz_p_cc_p_cf41acae291d1745"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf41acae291d1745)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf41acae291d1745)]
    fn reference_cf41acae291d1745(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf41acae291d1745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dbd3f03814ef6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DBD3F03814EF6F8,
        GROUP_NAME,
        "count_rust_pattern_3dbd3f03814ef6f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dbd3f03814ef6f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dbd3f03814ef6f8)]
    fn rust_3dbd3f03814ef6f8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dbd3f03814ef6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dbd3f03814ef6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DBD3F03814EF6F8,
        GROUP_NAME,
        "count_rust_pattern_3dbd3f03814ef6f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dbd3f03814ef6f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dbd3f03814ef6f8)]
    fn reference_3dbd3f03814ef6f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dbd3f03814ef6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c94f6c6e87a0d261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C94F6C6E87A0D261,
        GROUP_NAME,
        "count_pcre_null_s_s_s_c94f6c6e87a0d261"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::space_run(args = (8usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::alternating(args = (10usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c94f6c6e87a0d261)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c94f6c6e87a0d261)]
    fn native_c94f6c6e87a0d261(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c94f6c6e87a0d261"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c94f6c6e87a0d261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C94F6C6E87A0D261,
        GROUP_NAME,
        "count_rust_null_s_s_s_c94f6c6e87a0d261"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c94f6c6e87a0d261)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c94f6c6e87a0d261)]
    fn rust_c94f6c6e87a0d261(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c94f6c6e87a0d261"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c94f6c6e87a0d261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C94F6C6E87A0D261,
        GROUP_NAME,
        "count_rust_null_s_s_s_c94f6c6e87a0d261"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c94f6c6e87a0d261)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c94f6c6e87a0d261)]
    fn reference_c94f6c6e87a0d261(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c94f6c6e87a0d261"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1d609088ea12f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D1D609088EA12F82, GROUP_NAME, "count_rust_a_q_z_d1d609088ea12f82")]
    #[bench::empty(args = (0usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1d609088ea12f82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1d609088ea12f82)]
    fn rust_d1d609088ea12f82(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1d609088ea12f82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1d609088ea12f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1D609088EA12F82,
        GROUP_NAME,
        "count_rust_a_q_z_d1d609088ea12f82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1d609088ea12f82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1d609088ea12f82)]
    fn reference_d1d609088ea12f82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1d609088ea12f82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95985bf82c529bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95985BF82C529BB3,
        GROUP_NAME,
        "count_rust_a_json_s_s_95985bf82c529bb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95985bf82c529bb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95985bf82c529bb3)]
    fn rust_95985bf82c529bb3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95985bf82c529bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95985bf82c529bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95985BF82C529BB3,
        GROUP_NAME,
        "count_rust_a_json_s_s_95985bf82c529bb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95985bf82c529bb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95985bf82c529bb3)]
    fn reference_95985bf82c529bb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95985bf82c529bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf9dcb6833b041cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF9DCB6833B041CB,
        GROUP_NAME,
        "count_rust_bid_b_id_w_cf9dcb6833b041cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf9dcb6833b041cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf9dcb6833b041cb)]
    fn rust_cf9dcb6833b041cb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf9dcb6833b041cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf9dcb6833b041cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF9DCB6833B041CB,
        GROUP_NAME,
        "count_rust_bid_b_id_w_cf9dcb6833b041cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf9dcb6833b041cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf9dcb6833b041cb)]
    fn reference_cf9dcb6833b041cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf9dcb6833b041cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a57858ff042a35e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A57858FF042A35E,
        GROUP_NAME,
        "count_rust_s_a_p_zs_7a57858ff042a35e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a57858ff042a35e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a57858ff042a35e)]
    fn rust_7a57858ff042a35e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a57858ff042a35e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a57858ff042a35e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A57858FF042A35E,
        GROUP_NAME,
        "count_rust_s_a_p_zs_7a57858ff042a35e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a57858ff042a35e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a57858ff042a35e)]
    fn reference_7a57858ff042a35e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a57858ff042a35e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e8f71dfec4fb20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7E8F71DFEC4FB20A, GROUP_NAME, "count_pcre_z_7e8f71dfec4fb20a")]
    #[bench::empty(args = (0usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e8f71dfec4fb20a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e8f71dfec4fb20a)]
    fn native_7e8f71dfec4fb20a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e8f71dfec4fb20a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e8f71dfec4fb20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7E8F71DFEC4FB20A, GROUP_NAME, "count_rust_z_7e8f71dfec4fb20a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e8f71dfec4fb20a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e8f71dfec4fb20a)]
    fn rust_7e8f71dfec4fb20a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e8f71dfec4fb20a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e8f71dfec4fb20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E8F71DFEC4FB20A,
        GROUP_NAME,
        "count_rust_z_7e8f71dfec4fb20a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e8f71dfec4fb20a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e8f71dfec4fb20a)]
    fn reference_7e8f71dfec4fb20a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e8f71dfec4fb20a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_403365eaef7b6b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_403365EAEF7B6B9E,
        GROUP_NAME,
        "count_rust_use_s_version_b_403365eaef7b6b9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_403365eaef7b6b9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_403365eaef7b6b9e)]
    fn rust_403365eaef7b6b9e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_403365eaef7b6b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_403365eaef7b6b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_403365EAEF7B6B9E,
        GROUP_NAME,
        "count_rust_use_s_version_b_403365eaef7b6b9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_403365eaef7b6b9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_403365eaef7b6b9e)]
    fn reference_403365eaef7b6b9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_403365eaef7b6b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6230bcf0c811a4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6230BCF0C811A4EB,
        GROUP_NAME,
        "count_pcre_d_s_i_inf_6230bcf0c811a4eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6230bcf0c811a4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6230bcf0c811a4eb)]
    fn native_6230bcf0c811a4eb(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6230bcf0c811a4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6230bcf0c811a4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6230BCF0C811A4EB,
        GROUP_NAME,
        "count_rust_d_s_i_inf_6230bcf0c811a4eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6230bcf0c811a4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6230bcf0c811a4eb)]
    fn rust_6230bcf0c811a4eb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6230bcf0c811a4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6230bcf0c811a4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6230BCF0C811A4EB,
        GROUP_NAME,
        "count_rust_d_s_i_inf_6230bcf0c811a4eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6230bcf0c811a4eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6230bcf0c811a4eb)]
    fn reference_6230bcf0c811a4eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6230bcf0c811a4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea8a7df1de7478b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EA8A7DF1DE7478B9, GROUP_NAME, "count_pcre_x_s_ea8a7df1de7478b9")]
    #[bench::empty(args = (0usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea8a7df1de7478b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea8a7df1de7478b9)]
    fn native_ea8a7df1de7478b9(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea8a7df1de7478b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea8a7df1de7478b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA8A7DF1DE7478B9, GROUP_NAME, "count_rust_x_s_ea8a7df1de7478b9")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea8a7df1de7478b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea8a7df1de7478b9)]
    fn rust_ea8a7df1de7478b9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea8a7df1de7478b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea8a7df1de7478b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA8A7DF1DE7478B9,
        GROUP_NAME,
        "count_rust_x_s_ea8a7df1de7478b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea8a7df1de7478b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea8a7df1de7478b9)]
    fn reference_ea8a7df1de7478b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea8a7df1de7478b9"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_062F99D1E5F97B99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_062f99d1e5f97b99(regime);
                    bencher.iter(|| native_062f99d1e5f97b99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_062F99D1E5F97B99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_062f99d1e5f97b99(regime);
                    bencher.iter(|| rust_062f99d1e5f97b99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_062F99D1E5F97B99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_062f99d1e5f97b99(regime);
                    bencher.iter(|| reference_062f99d1e5f97b99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6F2693EC00F76C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6f2693ec00f76c5(regime);
                    bencher.iter(|| native_e6f2693ec00f76c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F2693EC00F76C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f2693ec00f76c5(regime);
                    bencher.iter(|| rust_e6f2693ec00f76c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F2693EC00F76C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f2693ec00f76c5(regime);
                    bencher.iter(|| reference_e6f2693ec00f76c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B73F9DD2AAD17640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b73f9dd2aad17640(regime);
                    bencher.iter(|| native_b73f9dd2aad17640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B73F9DD2AAD17640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b73f9dd2aad17640(regime);
                    bencher.iter(|| rust_b73f9dd2aad17640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B73F9DD2AAD17640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b73f9dd2aad17640(regime);
                    bencher.iter(|| reference_b73f9dd2aad17640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D27A98193CEADDBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d27a98193ceaddba(regime);
                    bencher.iter(|| native_d27a98193ceaddba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D27A98193CEADDBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d27a98193ceaddba(regime);
                    bencher.iter(|| rust_d27a98193ceaddba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D27A98193CEADDBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d27a98193ceaddba(regime);
                    bencher.iter(|| reference_d27a98193ceaddba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F9F53CFC22F1075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f9f53cfc22f1075(regime);
                    bencher.iter(|| native_2f9f53cfc22f1075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F9F53CFC22F1075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f9f53cfc22f1075(regime);
                    bencher.iter(|| rust_2f9f53cfc22f1075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F9F53CFC22F1075.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f9f53cfc22f1075(regime);
                    bencher.iter(|| reference_2f9f53cfc22f1075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31D2407EFC08D9F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31d2407efc08d9f6(regime);
                    bencher.iter(|| native_31d2407efc08d9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31D2407EFC08D9F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31d2407efc08d9f6(regime);
                    bencher.iter(|| rust_31d2407efc08d9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31D2407EFC08D9F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31d2407efc08d9f6(regime);
                    bencher.iter(|| reference_31d2407efc08d9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08F6FB2E0E70F5C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08f6fb2e0e70f5c8(regime);
                    bencher.iter(|| rust_08f6fb2e0e70f5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08F6FB2E0E70F5C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08f6fb2e0e70f5c8(regime);
                    bencher.iter(|| reference_08f6fb2e0e70f5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC18F6FCF53AC48F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc18f6fcf53ac48f(regime);
                    bencher.iter(|| native_dc18f6fcf53ac48f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC18F6FCF53AC48F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc18f6fcf53ac48f(regime);
                    bencher.iter(|| rust_dc18f6fcf53ac48f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC18F6FCF53AC48F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc18f6fcf53ac48f(regime);
                    bencher.iter(|| reference_dc18f6fcf53ac48f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0F542FE8E82577D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0f542fe8e82577d(regime);
                    bencher.iter(|| native_e0f542fe8e82577d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0F542FE8E82577D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0f542fe8e82577d(regime);
                    bencher.iter(|| rust_e0f542fe8e82577d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0F542FE8E82577D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0f542fe8e82577d(regime);
                    bencher.iter(|| reference_e0f542fe8e82577d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FE613D61C66A716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fe613d61c66a716(regime);
                    bencher.iter(|| native_6fe613d61c66a716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FE613D61C66A716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fe613d61c66a716(regime);
                    bencher.iter(|| rust_6fe613d61c66a716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FE613D61C66A716.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fe613d61c66a716(regime);
                    bencher.iter(|| reference_6fe613d61c66a716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9857D5DA4361777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9857d5da4361777(regime);
                    bencher.iter(|| native_f9857d5da4361777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9857D5DA4361777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9857d5da4361777(regime);
                    bencher.iter(|| rust_f9857d5da4361777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9857D5DA4361777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9857d5da4361777(regime);
                    bencher.iter(|| reference_f9857d5da4361777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B306FC952804FB1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b306fc952804fb1c(regime);
                    bencher.iter(|| native_b306fc952804fb1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B306FC952804FB1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b306fc952804fb1c(regime);
                    bencher.iter(|| rust_b306fc952804fb1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B306FC952804FB1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b306fc952804fb1c(regime);
                    bencher.iter(|| reference_b306fc952804fb1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61190D7CB30BDF9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61190d7cb30bdf9f(regime);
                    bencher.iter(|| rust_61190d7cb30bdf9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61190D7CB30BDF9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61190d7cb30bdf9f(regime);
                    bencher.iter(|| reference_61190d7cb30bdf9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_791460DBD4157072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_791460dbd4157072(regime);
                    bencher.iter(|| rust_791460dbd4157072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_791460DBD4157072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_791460dbd4157072(regime);
                    bencher.iter(|| reference_791460dbd4157072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1936D6B2BA49EF69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1936d6b2ba49ef69(regime);
                    bencher.iter(|| native_1936d6b2ba49ef69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1936D6B2BA49EF69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1936d6b2ba49ef69(regime);
                    bencher.iter(|| rust_1936d6b2ba49ef69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1936D6B2BA49EF69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1936d6b2ba49ef69(regime);
                    bencher.iter(|| reference_1936d6b2ba49ef69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ED08467A2DA0AFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ed08467a2da0afa(regime);
                    bencher.iter(|| native_8ed08467a2da0afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ED08467A2DA0AFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ed08467a2da0afa(regime);
                    bencher.iter(|| rust_8ed08467a2da0afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ED08467A2DA0AFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ed08467a2da0afa(regime);
                    bencher.iter(|| reference_8ed08467a2da0afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_900A6F1D1FD83F75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_900a6f1d1fd83f75(regime);
                    bencher.iter(|| native_900a6f1d1fd83f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_900A6F1D1FD83F75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_900a6f1d1fd83f75(regime);
                    bencher.iter(|| rust_900a6f1d1fd83f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_900A6F1D1FD83F75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_900a6f1d1fd83f75(regime);
                    bencher.iter(|| reference_900a6f1d1fd83f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72FD69679A143817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72fd69679a143817(regime);
                    bencher.iter(|| rust_72fd69679a143817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72FD69679A143817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72fd69679a143817(regime);
                    bencher.iter(|| reference_72fd69679a143817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12F5DF6A46A05C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12f5df6a46a05c02(regime);
                    bencher.iter(|| native_12f5df6a46a05c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12F5DF6A46A05C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12f5df6a46a05c02(regime);
                    bencher.iter(|| rust_12f5df6a46a05c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12F5DF6A46A05C02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12f5df6a46a05c02(regime);
                    bencher.iter(|| reference_12f5df6a46a05c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D227DFADD351576.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d227dfadd351576(regime);
                    bencher.iter(|| native_1d227dfadd351576(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D227DFADD351576.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d227dfadd351576(regime);
                    bencher.iter(|| rust_1d227dfadd351576(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D227DFADD351576.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d227dfadd351576(regime);
                    bencher.iter(|| reference_1d227dfadd351576(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCEAE5FC0121906D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dceae5fc0121906d(regime);
                    bencher.iter(|| rust_dceae5fc0121906d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCEAE5FC0121906D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dceae5fc0121906d(regime);
                    bencher.iter(|| reference_dceae5fc0121906d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF41ACAE291D1745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf41acae291d1745(regime);
                    bencher.iter(|| native_cf41acae291d1745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF41ACAE291D1745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf41acae291d1745(regime);
                    bencher.iter(|| rust_cf41acae291d1745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF41ACAE291D1745.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf41acae291d1745(regime);
                    bencher.iter(|| reference_cf41acae291d1745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DBD3F03814EF6F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dbd3f03814ef6f8(regime);
                    bencher.iter(|| rust_3dbd3f03814ef6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DBD3F03814EF6F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dbd3f03814ef6f8(regime);
                    bencher.iter(|| reference_3dbd3f03814ef6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C94F6C6E87A0D261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c94f6c6e87a0d261(regime);
                    bencher.iter(|| native_c94f6c6e87a0d261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C94F6C6E87A0D261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c94f6c6e87a0d261(regime);
                    bencher.iter(|| rust_c94f6c6e87a0d261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C94F6C6E87A0D261.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c94f6c6e87a0d261(regime);
                    bencher.iter(|| reference_c94f6c6e87a0d261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1D609088EA12F82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1d609088ea12f82(regime);
                    bencher.iter(|| rust_d1d609088ea12f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1D609088EA12F82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1d609088ea12f82(regime);
                    bencher.iter(|| reference_d1d609088ea12f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95985BF82C529BB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95985bf82c529bb3(regime);
                    bencher.iter(|| rust_95985bf82c529bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95985BF82C529BB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95985bf82c529bb3(regime);
                    bencher.iter(|| reference_95985bf82c529bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF9DCB6833B041CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf9dcb6833b041cb(regime);
                    bencher.iter(|| rust_cf9dcb6833b041cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF9DCB6833B041CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf9dcb6833b041cb(regime);
                    bencher.iter(|| reference_cf9dcb6833b041cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A57858FF042A35E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a57858ff042a35e(regime);
                    bencher.iter(|| rust_7a57858ff042a35e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A57858FF042A35E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a57858ff042a35e(regime);
                    bencher.iter(|| reference_7a57858ff042a35e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E8F71DFEC4FB20A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e8f71dfec4fb20a(regime);
                    bencher.iter(|| native_7e8f71dfec4fb20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E8F71DFEC4FB20A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e8f71dfec4fb20a(regime);
                    bencher.iter(|| rust_7e8f71dfec4fb20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E8F71DFEC4FB20A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e8f71dfec4fb20a(regime);
                    bencher.iter(|| reference_7e8f71dfec4fb20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_403365EAEF7B6B9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_403365eaef7b6b9e(regime);
                    bencher.iter(|| rust_403365eaef7b6b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_403365EAEF7B6B9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_403365eaef7b6b9e(regime);
                    bencher.iter(|| reference_403365eaef7b6b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6230BCF0C811A4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6230bcf0c811a4eb(regime);
                    bencher.iter(|| native_6230bcf0c811a4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6230BCF0C811A4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6230bcf0c811a4eb(regime);
                    bencher.iter(|| rust_6230bcf0c811a4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6230BCF0C811A4EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6230bcf0c811a4eb(regime);
                    bencher.iter(|| reference_6230bcf0c811a4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA8A7DF1DE7478B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea8a7df1de7478b9(regime);
                    bencher.iter(|| native_ea8a7df1de7478b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA8A7DF1DE7478B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea8a7df1de7478b9(regime);
                    bencher.iter(|| rust_ea8a7df1de7478b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA8A7DF1DE7478B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea8a7df1de7478b9(regime);
                    bencher.iter(|| reference_ea8a7df1de7478b9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_062F99D1E5F97B99 , RUST_062F99D1E5F97B99 , REFERENCE_062F99D1E5F97B99 , NATIVE_E6F2693EC00F76C5 , RUST_E6F2693EC00F76C5 , REFERENCE_E6F2693EC00F76C5 , NATIVE_B73F9DD2AAD17640 , RUST_B73F9DD2AAD17640 , REFERENCE_B73F9DD2AAD17640 , NATIVE_D27A98193CEADDBA , RUST_D27A98193CEADDBA , REFERENCE_D27A98193CEADDBA , NATIVE_2F9F53CFC22F1075 , RUST_2F9F53CFC22F1075 , REFERENCE_2F9F53CFC22F1075 , NATIVE_31D2407EFC08D9F6 , RUST_31D2407EFC08D9F6 , REFERENCE_31D2407EFC08D9F6 , RUST_08F6FB2E0E70F5C8 , REFERENCE_08F6FB2E0E70F5C8 , NATIVE_DC18F6FCF53AC48F , RUST_DC18F6FCF53AC48F , REFERENCE_DC18F6FCF53AC48F , NATIVE_E0F542FE8E82577D , RUST_E0F542FE8E82577D , REFERENCE_E0F542FE8E82577D , NATIVE_6FE613D61C66A716 , RUST_6FE613D61C66A716 , REFERENCE_6FE613D61C66A716 , NATIVE_F9857D5DA4361777 , RUST_F9857D5DA4361777 , REFERENCE_F9857D5DA4361777 , NATIVE_B306FC952804FB1C , RUST_B306FC952804FB1C , REFERENCE_B306FC952804FB1C , RUST_61190D7CB30BDF9F , REFERENCE_61190D7CB30BDF9F , RUST_791460DBD4157072 , REFERENCE_791460DBD4157072 , NATIVE_1936D6B2BA49EF69 , RUST_1936D6B2BA49EF69 , REFERENCE_1936D6B2BA49EF69 , NATIVE_8ED08467A2DA0AFA , RUST_8ED08467A2DA0AFA , REFERENCE_8ED08467A2DA0AFA , NATIVE_900A6F1D1FD83F75 , RUST_900A6F1D1FD83F75 , REFERENCE_900A6F1D1FD83F75 , RUST_72FD69679A143817 , REFERENCE_72FD69679A143817 , NATIVE_12F5DF6A46A05C02 , RUST_12F5DF6A46A05C02 , REFERENCE_12F5DF6A46A05C02 , NATIVE_1D227DFADD351576 , RUST_1D227DFADD351576 , REFERENCE_1D227DFADD351576 , RUST_DCEAE5FC0121906D , REFERENCE_DCEAE5FC0121906D , NATIVE_CF41ACAE291D1745 , RUST_CF41ACAE291D1745 , REFERENCE_CF41ACAE291D1745 , RUST_3DBD3F03814EF6F8 , REFERENCE_3DBD3F03814EF6F8 , NATIVE_C94F6C6E87A0D261 , RUST_C94F6C6E87A0D261 , REFERENCE_C94F6C6E87A0D261 , RUST_D1D609088EA12F82 , REFERENCE_D1D609088EA12F82 , RUST_95985BF82C529BB3 , REFERENCE_95985BF82C529BB3 , RUST_CF9DCB6833B041CB , REFERENCE_CF9DCB6833B041CB , RUST_7A57858FF042A35E , REFERENCE_7A57858FF042A35E , NATIVE_7E8F71DFEC4FB20A , RUST_7E8F71DFEC4FB20A , REFERENCE_7E8F71DFEC4FB20A , RUST_403365EAEF7B6B9E , REFERENCE_403365EAEF7B6B9E , NATIVE_6230BCF0C811A4EB , RUST_6230BCF0C811A4EB , REFERENCE_6230BCF0C811A4EB , NATIVE_EA8A7DF1DE7478B9 , RUST_EA8A7DF1DE7478B9 , REFERENCE_EA8A7DF1DE7478B9] , } , } ,);
    fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
        let mut config = gungraun::LibraryBenchmarkConfig::default();
        config.tool(
            gungraun::Callgrind::default()
                .soft_limits([(gungraun::EventKind::Ir, 1.0)])
                .fail_fast(false),
        );
        config
    }
    pub(super) fn run() {
        main();
    }
}
fn run_benchmarks() {
    measurements::run();
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
