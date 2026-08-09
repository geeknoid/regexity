//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_005";
regexity::regex!(Native0, "^# (EDITOR|EDITOR_VERSION) (.+)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^# (EDITOR|EDITOR_VERSION) (.+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^/(system|vendor)/(.*)\\.(txt|xml|md|html|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^/(system|vendor)/(.*)\\.(txt|xml|md|html|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^The (enum|constant) \"Drupal\\\\([^\\\\]*)\\\\[^\"]*\" is not defined",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^The (enum|constant) \"Drupal\\\\([^\\\\]*)\\\\[^\"]*\" is not defined",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^use (warnings|strict|lib|Bugzilla)[^\\w:]",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^use (warnings|strict|lib|Bugzilla)[^\\w:]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^LogStash::(Codecs|Inputs|Filters|Outputs)::(\\w+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^LogStash::(Codecs|Inputs|Filters|Outputs)::(\\w+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^ \\d+ (\\. | \\z) ", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^ \\d+ (\\. | \\z) ", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^tests/.+\\.(php|inc|js|css|xml)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^tests/.+\\.(php|inc|js|css|xml)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^RENAME\\s+TABLE\\s+(.*?)\\s+TO\\s+(.*?)($|;|\\s)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^RENAME\\s+TABLE\\s+(.*?)\\s+TO\\s+(.*?)($|;|\\s)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\"[^\"]*\"(\\s+|$)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\"[^\"]*\"(\\s+|$)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^'[^']*'(\\s+|$)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^'[^']*'(\\s+|$)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^https://github\\.com/.*archive/(main|master)\\.(tar\\.gz|zip)$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^https://github\\.com/.*archive/(main|master)\\.(tar\\.gz|zip)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^UCWEB.{0,200}; (Adr) (\\d+)\\.(\\d+)(?:[.\\-]([a-z0-9]{1,100})|);",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^UCWEB.{0,200}; (Adr) (\\d+)\\.(\\d+)(?:[.\\-]([a-z0-9]{1,100})|);",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^UCWEB.{0,200}; (wds) (\\d+)\\.(\\d+)(?:\\.(\\d+)|);",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^UCWEB.{0,200}; (wds) (\\d+)\\.(\\d+)(?:\\.(\\d+)|);",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^Box.{0,200};(Darwin)/(10)\\.(1\\d)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^Box.{0,200};(Darwin)/(10)\\.(1\\d)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^UCWEB.{0,200}; (iPad|iPh|iPd) OS (\\d+)_(\\d+)(?:_(\\d+)|);",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^UCWEB.{0,200}; (iPad|iPh|iPd) OS (\\d+)_(\\d+)(?:_(\\d+)|);",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^I have an? (.*) (layout|theme) that contains \"(.*)\"$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^I have an? (.*) (layout|theme) that contains \"(.*)\"$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\Ahttps?:\\/\\/bsky\\.app\\/profile\\/(?<did>(?:did:plc:[a-z0-9]+|[^\\/]+))\\/post\\/(?<post_id>[a-z0-9]+)\\/?\\z",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\Ahttps?:\\/\\/bsky\\.app\\/profile\\/(?<did>(?:did:plc:[a-z0-9]+|[^\\/]+))\\/post\\/(?<post_id>[a-z0-9]+)\\/?\\z",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^https?://[^/]+($|/.*)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^https?://[^/]+($|/.*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^https?://.*\\b(sourceforge|sf)\\.(com|net)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^https?://.*\\b(sourceforge|sf)\\.(com|net)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\A(?:#.*\\b(?:en)?coding:\\s*\\S+|#\\s*frozen_string_literal:\\s*(?:true|false)).*\\n",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\A(?:#.*\\b(?:en)?coding:\\s*\\S+|#\\s*frozen_string_literal:\\s*(?:true|false)).*\\n",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^@phpstan-type(?:\\s|$)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^@phpstan-type(?:\\s|$)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\Acategor(?:y|ies):(.+)\\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\Acategor(?:y|ies):(.+)\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\Ahttps://(?:api|www)\\.nuget\\.org/(?:v3-flatcontainer|api/v2/package)/([^/]+)/([^/]+)(?:/|\\z)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\Ahttps://(?:api|www)\\.nuget\\.org/(?:v3-flatcontainer|api/v2/package)/([^/]+)/([^/]+)(?:/|\\z)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\s*(true)$|^(false)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*(true)$|^(false)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:https?|ftp)://ftp\\.gnu\\.org/(.*)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:https?|ftp)://ftp\\.gnu\\.org/(.*)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(?:https?|ftp|wss?):(/[^/]|///)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?:https?|ftp|wss?):(/[^/]|///)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:https?://|git(?:@|://))github\\.com[:/](.+)/(.+?)(?:\\.git)?$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?:https?://|git(?:@|://))github\\.com[:/](.+)/(.+?)(?:\\.git)?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:</[^a-zA-Z][^>]*>|<![a-z][^>]*>)$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?:</[^a-zA-Z][^>]*>|<![a-z][^>]*>)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?: {16,}|\\t{4,})[-*+ \\d.]* .*$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?: {16,}|\\t{4,})[-*+ \\d.]* .*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:\\*|[a-zA-Z_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}][a-zA-Z0-9_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}]*)$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?:\\*|[a-zA-Z_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}][a-zA-Z0-9_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}]*)$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:AMOI|Amoi)[ _]([^;/]{1,100}?) Linux",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?:AMOI|Amoi)[ _]([^;/]{1,100}?) Linux",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:SHOW|DESCRIBE|DESC|EXPLAIN|CREATE)\\s",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(?:SHOW|DESCRIBE|DESC|EXPLAIN|CREATE)\\s",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8635usize,
        id: "8f48ff3d12cc2dfc",
        pattern: "^# (EDITOR|EDITOR_VERSION) (.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10433usize,
        id: "2ec77cb342bcea16",
        pattern: "^/(system|vendor)/(.*)\\.(txt|xml|md|html|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/router.php",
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
        index: 10865usize,
        id: "3154b347699265e9",
        pattern: "^The (enum|constant) \"Drupal\\\\([^\\\\]*)\\\\[^\"]*\" is not defined",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Recipe/Recipe.php",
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
        index: 12896usize,
        id: "925646cffe980075",
        pattern: "^use (warnings|strict|lib|Bugzilla)[^\\w:]",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/extension-convert.pl",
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
        index: 10796usize,
        id: "ae5c65058154c253",
        pattern: "^LogStash::(Codecs|Inputs|Filters|Outputs)::(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 8600usize,
        id: "efbd746273551195",
        pattern: "^ \\d+ (\\. | \\z) ",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 12873usize,
        id: "36786f99edfe667a",
        pattern: "^tests/.+\\.(php|inc|js|css|xml)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/scripts/ValidatePEAR/ValidatePEARPackageXML.php",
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
        index: 10836usize,
        id: "bca8916efaa30cb9",
        pattern: "^RENAME\\s+TABLE\\s+(.*?)\\s+TO\\s+(.*?)($|;|\\s)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Controllers/Import/ImportController.php",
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
        index: 8628usize,
        id: "05849005ff70a25e",
        pattern: "^\"[^\"]*\"(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 8726usize,
        id: "3c6c040fb1736051",
        pattern: "^'[^']*'(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 12606usize,
        id: "0d9981d8f4bc14b6",
        pattern: "^https://github\\.com/.*archive/(main|master)\\.(tar\\.gz|zip)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10869usize,
        id: "7075861fb0a37625",
        pattern: "^UCWEB.{0,200}; (Adr) (\\d+)\\.(\\d+)(?:[.\\-]([a-z0-9]{1,100})|);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10871usize,
        id: "9d726016401e9ffa",
        pattern: "^UCWEB.{0,200}; (wds) (\\d+)\\.(\\d+)(?:\\.(\\d+)|);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10681usize,
        id: "cdf97c5d9d7c0502",
        pattern: "^Box.{0,200};(Darwin)/(10)\\.(1\\d)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10870usize,
        id: "eaa0f510251f91b6",
        pattern: "^UCWEB.{0,200}; (iPad|iPh|iPd) OS (\\d+)_(\\d+)(?:_(\\d+)|);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10754usize,
        id: "2d11783870088650",
        pattern: "^I have an? (.*) (layout|theme) that contains \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 7249usize,
        id: "ef7d6e8d3d1fa910",
        pattern: "\\Ahttps?:\\/\\/bsky\\.app\\/profile\\/(?<did>(?:did:plc:[a-z0-9]+|[^\\/]+))\\/post\\/(?<post_id>[a-z0-9]+)\\/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bluesky_tag.rb",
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
        index: 12642usize,
        id: "73b850b992a88a5f",
        pattern: "^https?://[^/]+($|/.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Url.php",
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
        index: 12639usize,
        id: "7a99e69b4e0fa93e",
        pattern: "^https?://.*\\b(sourceforge|sf)\\.(com|net)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 6987usize,
        id: "89ba74e75b954ebc",
        pattern: "\\A(?:#.*\\b(?:en)?coding:\\s*\\S+|#\\s*frozen_string_literal:\\s*(?:true|false)).*\\n",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/migration.rb",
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
        index: 10663usize,
        id: "97591abb7666a93f",
        pattern: "^@phpstan-type(?:\\s|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
        index: 7208usize,
        id: "c4746559d4230eaf",
        pattern: "\\Acategor(?:y|ies):(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7217usize,
        id: "6eaa6b4dda8bfbc7",
        pattern: "\\Ahttps://(?:api|www)\\.nuget\\.org/(?:v3-flatcontainer|api/v2/package)/([^/]+)/([^/]+)(?:/|\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 12119usize,
        id: "ecd8a275490bed8b",
        pattern: "^\\s*(true)$|^(false)$",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L498",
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
        index: 9281usize,
        id: "b461b48c7d6a67a1",
        pattern: "^(?:https?|ftp)://ftp\\.gnu\\.org/(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 9282usize,
        id: "27fc5bf7e42b4f19",
        pattern: "^(?:https?|ftp|wss?):(/[^/]|///)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HtmlSanitizer/TextSanitizer/UrlSanitizer.php",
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
        index: 9280usize,
        id: "fb486e4ce49034e5",
        pattern: "^(?:https?://|git(?:@|://))github\\.com[:/](.+)/(.+?)(?:\\.git)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cmd/info.rb",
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
        index: 9076usize,
        id: "e02c1960ab6386a3",
        pattern: "^(?:</[^a-zA-Z][^>]*>|<![a-z][^>]*>)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 9008usize,
        id: "92037a65d8d63c32",
        pattern: "^(?: {16,}|\\t{4,})[-*+ \\d.]* .*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
        index: 9170usize,
        id: "9ad73ed6a8a8bdaf",
        pattern: "^(?:\\*|[a-zA-Z_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}][a-zA-Z0-9_\\x{0080}-\\x{D7FF}\\x{E000}-\\x{10FFFF}]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 9088usize,
        id: "0f347bd8a2d386e8",
        pattern: "^(?:AMOI|Amoi)[ _]([^;/]{1,100}?) Linux",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9121usize,
        id: "78cb927f01adec4c",
        pattern: "^(?:SHOW|DESCRIBE|DESC|EXPLAIN|CREATE)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
    fn setup_native_8f48ff3d12cc2dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F48FF3D12CC2DFC,
        GROUP_NAME,
        "count_pcre_editor_editor_version_8f48ff3d12cc2dfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f48ff3d12cc2dfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f48ff3d12cc2dfc)]
    fn native_8f48ff3d12cc2dfc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f48ff3d12cc2dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f48ff3d12cc2dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F48FF3D12CC2DFC,
        GROUP_NAME,
        "count_rust_editor_editor_version_8f48ff3d12cc2dfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f48ff3d12cc2dfc)]
    fn rust_8f48ff3d12cc2dfc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f48ff3d12cc2dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f48ff3d12cc2dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F48FF3D12CC2DFC,
        GROUP_NAME,
        "count_rust_editor_editor_version_8f48ff3d12cc2dfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f48ff3d12cc2dfc)]
    fn reference_8f48ff3d12cc2dfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f48ff3d12cc2dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ec77cb342bcea16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EC77CB342BCEA16,
        GROUP_NAME,
        "count_pcre_system_vendor_txt_xml_2ec77cb342bcea16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ec77cb342bcea16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ec77cb342bcea16)]
    fn native_2ec77cb342bcea16(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ec77cb342bcea16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ec77cb342bcea16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EC77CB342BCEA16,
        GROUP_NAME,
        "count_rust_system_vendor_txt_xml_2ec77cb342bcea16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ec77cb342bcea16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ec77cb342bcea16)]
    fn rust_2ec77cb342bcea16(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ec77cb342bcea16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ec77cb342bcea16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EC77CB342BCEA16,
        GROUP_NAME,
        "count_rust_system_vendor_txt_xml_2ec77cb342bcea16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ec77cb342bcea16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ec77cb342bcea16)]
    fn reference_2ec77cb342bcea16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ec77cb342bcea16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3154b347699265e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3154B347699265E9,
        GROUP_NAME,
        "count_rust_the_enum_constant_drupal_3154b347699265e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3154b347699265e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3154b347699265e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3154b347699265e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3154b347699265e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3154b347699265e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3154b347699265e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3154b347699265e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3154b347699265e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3154b347699265e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3154b347699265e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3154b347699265e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3154b347699265e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3154b347699265e9)]
    fn rust_3154b347699265e9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3154b347699265e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3154b347699265e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3154B347699265E9,
        GROUP_NAME,
        "count_rust_the_enum_constant_drupal_3154b347699265e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3154b347699265e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3154b347699265e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3154b347699265e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3154b347699265e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3154b347699265e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3154b347699265e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3154b347699265e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3154b347699265e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3154b347699265e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3154b347699265e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3154b347699265e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3154b347699265e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3154b347699265e9)]
    fn reference_3154b347699265e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3154b347699265e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_925646cffe980075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_925646CFFE980075,
        GROUP_NAME,
        "count_pcre_use_warnings_strict_lib_925646cffe980075"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_925646cffe980075)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_925646cffe980075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_925646cffe980075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_925646cffe980075)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_925646cffe980075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_925646cffe980075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_925646cffe980075)]
    #[bench::zero_run(args = (7usize), setup = setup_native_925646cffe980075)]
    #[bench::space_run(args = (8usize), setup = setup_native_925646cffe980075)]
    #[bench::newline_run(args = (9usize), setup = setup_native_925646cffe980075)]
    #[bench::alternating(args = (10usize), setup = setup_native_925646cffe980075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_925646cffe980075)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_925646cffe980075)]
    fn native_925646cffe980075(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_925646cffe980075"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_925646cffe980075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_925646CFFE980075,
        GROUP_NAME,
        "count_rust_use_warnings_strict_lib_925646cffe980075"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_925646cffe980075)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_925646cffe980075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_925646cffe980075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_925646cffe980075)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_925646cffe980075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_925646cffe980075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_925646cffe980075)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_925646cffe980075)]
    #[bench::space_run(args = (8usize), setup = setup_rust_925646cffe980075)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_925646cffe980075)]
    #[bench::alternating(args = (10usize), setup = setup_rust_925646cffe980075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_925646cffe980075)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_925646cffe980075)]
    fn rust_925646cffe980075(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_925646cffe980075"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_925646cffe980075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_925646CFFE980075,
        GROUP_NAME,
        "count_rust_use_warnings_strict_lib_925646cffe980075"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_925646cffe980075)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_925646cffe980075)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_925646cffe980075)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_925646cffe980075)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_925646cffe980075)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_925646cffe980075)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_925646cffe980075)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_925646cffe980075)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_925646cffe980075)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_925646cffe980075)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_925646cffe980075)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_925646cffe980075)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_925646cffe980075)]
    fn reference_925646cffe980075(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_925646cffe980075"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae5c65058154c253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE5C65058154C253,
        GROUP_NAME,
        "count_pcre_logstash_codecs_inputs_filte_ae5c65058154c253"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae5c65058154c253)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae5c65058154c253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae5c65058154c253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae5c65058154c253)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae5c65058154c253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae5c65058154c253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae5c65058154c253)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae5c65058154c253)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae5c65058154c253)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae5c65058154c253)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae5c65058154c253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae5c65058154c253)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae5c65058154c253)]
    fn native_ae5c65058154c253(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae5c65058154c253"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae5c65058154c253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE5C65058154C253,
        GROUP_NAME,
        "count_rust_logstash_codecs_inputs_filte_ae5c65058154c253"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae5c65058154c253)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae5c65058154c253)]
    fn rust_ae5c65058154c253(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae5c65058154c253"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae5c65058154c253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE5C65058154C253,
        GROUP_NAME,
        "count_rust_logstash_codecs_inputs_filte_ae5c65058154c253"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae5c65058154c253)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae5c65058154c253)]
    fn reference_ae5c65058154c253(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae5c65058154c253"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efbd746273551195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EFBD746273551195, GROUP_NAME, "count_pcre_d_z_efbd746273551195")]
    #[bench::empty(args = (0usize), setup = setup_native_efbd746273551195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efbd746273551195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efbd746273551195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efbd746273551195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efbd746273551195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efbd746273551195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efbd746273551195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efbd746273551195)]
    #[bench::space_run(args = (8usize), setup = setup_native_efbd746273551195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efbd746273551195)]
    #[bench::alternating(args = (10usize), setup = setup_native_efbd746273551195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efbd746273551195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efbd746273551195)]
    fn native_efbd746273551195(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efbd746273551195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efbd746273551195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EFBD746273551195, GROUP_NAME, "count_rust_d_z_efbd746273551195")]
    #[bench::empty(args = (0usize), setup = setup_rust_efbd746273551195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efbd746273551195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efbd746273551195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efbd746273551195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efbd746273551195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efbd746273551195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efbd746273551195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efbd746273551195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efbd746273551195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efbd746273551195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efbd746273551195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efbd746273551195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efbd746273551195)]
    fn rust_efbd746273551195(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efbd746273551195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efbd746273551195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFBD746273551195,
        GROUP_NAME,
        "count_rust_d_z_efbd746273551195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efbd746273551195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efbd746273551195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efbd746273551195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efbd746273551195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efbd746273551195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efbd746273551195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efbd746273551195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efbd746273551195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efbd746273551195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efbd746273551195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efbd746273551195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efbd746273551195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efbd746273551195)]
    fn reference_efbd746273551195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efbd746273551195"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36786f99edfe667a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36786F99EDFE667A,
        GROUP_NAME,
        "count_pcre_tests_php_inc_js_36786f99edfe667a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36786f99edfe667a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36786f99edfe667a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36786f99edfe667a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36786f99edfe667a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36786f99edfe667a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36786f99edfe667a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36786f99edfe667a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36786f99edfe667a)]
    #[bench::space_run(args = (8usize), setup = setup_native_36786f99edfe667a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36786f99edfe667a)]
    #[bench::alternating(args = (10usize), setup = setup_native_36786f99edfe667a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36786f99edfe667a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36786f99edfe667a)]
    fn native_36786f99edfe667a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36786f99edfe667a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36786f99edfe667a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36786F99EDFE667A,
        GROUP_NAME,
        "count_rust_tests_php_inc_js_36786f99edfe667a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36786f99edfe667a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36786f99edfe667a)]
    fn rust_36786f99edfe667a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36786f99edfe667a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36786f99edfe667a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36786F99EDFE667A,
        GROUP_NAME,
        "count_rust_tests_php_inc_js_36786f99edfe667a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36786f99edfe667a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36786f99edfe667a)]
    fn reference_36786f99edfe667a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36786f99edfe667a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bca8916efaa30cb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCA8916EFAA30CB9,
        GROUP_NAME,
        "count_pcre_rename_s_table_s_bca8916efaa30cb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bca8916efaa30cb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bca8916efaa30cb9)]
    fn native_bca8916efaa30cb9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bca8916efaa30cb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bca8916efaa30cb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCA8916EFAA30CB9,
        GROUP_NAME,
        "count_rust_rename_s_table_s_bca8916efaa30cb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bca8916efaa30cb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bca8916efaa30cb9)]
    fn rust_bca8916efaa30cb9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bca8916efaa30cb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bca8916efaa30cb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCA8916EFAA30CB9,
        GROUP_NAME,
        "count_rust_rename_s_table_s_bca8916efaa30cb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bca8916efaa30cb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bca8916efaa30cb9)]
    fn reference_bca8916efaa30cb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bca8916efaa30cb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05849005ff70a25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_05849005FF70A25E, GROUP_NAME, "count_pcre_s_05849005ff70a25e")]
    #[bench::empty(args = (0usize), setup = setup_native_05849005ff70a25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05849005ff70a25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05849005ff70a25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05849005ff70a25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05849005ff70a25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05849005ff70a25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05849005ff70a25e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05849005ff70a25e)]
    #[bench::space_run(args = (8usize), setup = setup_native_05849005ff70a25e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05849005ff70a25e)]
    #[bench::alternating(args = (10usize), setup = setup_native_05849005ff70a25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05849005ff70a25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05849005ff70a25e)]
    fn native_05849005ff70a25e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05849005ff70a25e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05849005ff70a25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05849005FF70A25E, GROUP_NAME, "count_rust_s_05849005ff70a25e")]
    #[bench::empty(args = (0usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05849005ff70a25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05849005ff70a25e)]
    fn rust_05849005ff70a25e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05849005ff70a25e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05849005ff70a25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05849005FF70A25E,
        GROUP_NAME,
        "count_rust_s_05849005ff70a25e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05849005ff70a25e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05849005ff70a25e)]
    fn reference_05849005ff70a25e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05849005ff70a25e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c6c040fb1736051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3C6C040FB1736051, GROUP_NAME, "count_pcre_s_3c6c040fb1736051")]
    #[bench::empty(args = (0usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c6c040fb1736051)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c6c040fb1736051)]
    fn native_3c6c040fb1736051(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c6c040fb1736051"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c6c040fb1736051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C6C040FB1736051, GROUP_NAME, "count_rust_s_3c6c040fb1736051")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c6c040fb1736051)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c6c040fb1736051)]
    fn rust_3c6c040fb1736051(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c6c040fb1736051"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c6c040fb1736051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C6C040FB1736051,
        GROUP_NAME,
        "count_rust_s_3c6c040fb1736051"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c6c040fb1736051)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c6c040fb1736051)]
    fn reference_3c6c040fb1736051(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c6c040fb1736051"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d9981d8f4bc14b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D9981D8F4BC14B6,
        GROUP_NAME,
        "count_pcre_https_github_com_archive_0d9981d8f4bc14b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d9981d8f4bc14b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d9981d8f4bc14b6)]
    fn native_0d9981d8f4bc14b6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d9981d8f4bc14b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d9981d8f4bc14b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D9981D8F4BC14B6,
        GROUP_NAME,
        "count_rust_https_github_com_archive_0d9981d8f4bc14b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d9981d8f4bc14b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d9981d8f4bc14b6)]
    fn rust_0d9981d8f4bc14b6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d9981d8f4bc14b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d9981d8f4bc14b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D9981D8F4BC14B6,
        GROUP_NAME,
        "count_rust_https_github_com_archive_0d9981d8f4bc14b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d9981d8f4bc14b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d9981d8f4bc14b6)]
    fn reference_0d9981d8f4bc14b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d9981d8f4bc14b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7075861fb0a37625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7075861FB0A37625,
        GROUP_NAME,
        "count_pcre_ucweb_0_200_adr_7075861fb0a37625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7075861fb0a37625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7075861fb0a37625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7075861fb0a37625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7075861fb0a37625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7075861fb0a37625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7075861fb0a37625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7075861fb0a37625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7075861fb0a37625)]
    #[bench::space_run(args = (8usize), setup = setup_native_7075861fb0a37625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7075861fb0a37625)]
    #[bench::alternating(args = (10usize), setup = setup_native_7075861fb0a37625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7075861fb0a37625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7075861fb0a37625)]
    fn native_7075861fb0a37625(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7075861fb0a37625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7075861fb0a37625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7075861FB0A37625,
        GROUP_NAME,
        "count_rust_ucweb_0_200_adr_7075861fb0a37625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7075861fb0a37625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7075861fb0a37625)]
    fn rust_7075861fb0a37625(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7075861fb0a37625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7075861fb0a37625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7075861FB0A37625,
        GROUP_NAME,
        "count_rust_ucweb_0_200_adr_7075861fb0a37625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7075861fb0a37625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7075861fb0a37625)]
    fn reference_7075861fb0a37625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7075861fb0a37625"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d726016401e9ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D726016401E9FFA,
        GROUP_NAME,
        "count_pcre_ucweb_0_200_wds_9d726016401e9ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d726016401e9ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d726016401e9ffa)]
    fn native_9d726016401e9ffa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d726016401e9ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d726016401e9ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D726016401E9FFA,
        GROUP_NAME,
        "count_rust_ucweb_0_200_wds_9d726016401e9ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d726016401e9ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d726016401e9ffa)]
    fn rust_9d726016401e9ffa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d726016401e9ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d726016401e9ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D726016401E9FFA,
        GROUP_NAME,
        "count_rust_ucweb_0_200_wds_9d726016401e9ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d726016401e9ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d726016401e9ffa)]
    fn reference_9d726016401e9ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d726016401e9ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdf97c5d9d7c0502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDF97C5D9D7C0502,
        GROUP_NAME,
        "count_pcre_box_0_200_darwin_cdf97c5d9d7c0502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdf97c5d9d7c0502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdf97c5d9d7c0502)]
    fn native_cdf97c5d9d7c0502(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdf97c5d9d7c0502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdf97c5d9d7c0502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDF97C5D9D7C0502,
        GROUP_NAME,
        "count_rust_box_0_200_darwin_cdf97c5d9d7c0502"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdf97c5d9d7c0502)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdf97c5d9d7c0502)]
    fn rust_cdf97c5d9d7c0502(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdf97c5d9d7c0502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdf97c5d9d7c0502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDF97C5D9D7C0502,
        GROUP_NAME,
        "count_rust_box_0_200_darwin_cdf97c5d9d7c0502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdf97c5d9d7c0502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdf97c5d9d7c0502)]
    fn reference_cdf97c5d9d7c0502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdf97c5d9d7c0502"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaa0f510251f91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAA0F510251F91B6,
        GROUP_NAME,
        "count_pcre_ucweb_0_200_ipad_eaa0f510251f91b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaa0f510251f91b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaa0f510251f91b6)]
    fn native_eaa0f510251f91b6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaa0f510251f91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaa0f510251f91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAA0F510251F91B6,
        GROUP_NAME,
        "count_rust_ucweb_0_200_ipad_eaa0f510251f91b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaa0f510251f91b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaa0f510251f91b6)]
    fn rust_eaa0f510251f91b6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaa0f510251f91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaa0f510251f91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAA0F510251F91B6,
        GROUP_NAME,
        "count_rust_ucweb_0_200_ipad_eaa0f510251f91b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaa0f510251f91b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaa0f510251f91b6)]
    fn reference_eaa0f510251f91b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaa0f510251f91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d11783870088650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D11783870088650,
        GROUP_NAME,
        "count_pcre_i_have_an_layout_2d11783870088650"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d11783870088650)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d11783870088650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d11783870088650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d11783870088650)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d11783870088650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d11783870088650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d11783870088650)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d11783870088650)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d11783870088650)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d11783870088650)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d11783870088650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d11783870088650)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d11783870088650)]
    fn native_2d11783870088650(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d11783870088650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d11783870088650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D11783870088650,
        GROUP_NAME,
        "count_rust_i_have_an_layout_2d11783870088650"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d11783870088650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d11783870088650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d11783870088650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d11783870088650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d11783870088650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d11783870088650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d11783870088650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d11783870088650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d11783870088650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d11783870088650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d11783870088650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d11783870088650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d11783870088650)]
    fn rust_2d11783870088650(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d11783870088650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d11783870088650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D11783870088650,
        GROUP_NAME,
        "count_rust_i_have_an_layout_2d11783870088650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d11783870088650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d11783870088650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d11783870088650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d11783870088650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d11783870088650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d11783870088650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d11783870088650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d11783870088650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d11783870088650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d11783870088650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d11783870088650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d11783870088650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d11783870088650)]
    fn reference_2d11783870088650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d11783870088650"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef7d6e8d3d1fa910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF7D6E8D3D1FA910,
        GROUP_NAME,
        "count_pcre_ahttps_bsky_app_profile_ef7d6e8d3d1fa910"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef7d6e8d3d1fa910)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef7d6e8d3d1fa910)]
    fn native_ef7d6e8d3d1fa910(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef7d6e8d3d1fa910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef7d6e8d3d1fa910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF7D6E8D3D1FA910,
        GROUP_NAME,
        "count_rust_ahttps_bsky_app_profile_ef7d6e8d3d1fa910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef7d6e8d3d1fa910)]
    fn rust_ef7d6e8d3d1fa910(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef7d6e8d3d1fa910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef7d6e8d3d1fa910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF7D6E8D3D1FA910,
        GROUP_NAME,
        "count_rust_ahttps_bsky_app_profile_ef7d6e8d3d1fa910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef7d6e8d3d1fa910)]
    fn reference_ef7d6e8d3d1fa910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef7d6e8d3d1fa910"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73b850b992a88a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73B850B992A88A5F,
        GROUP_NAME,
        "count_pcre_https_73b850b992a88a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73b850b992a88a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73b850b992a88a5f)]
    fn native_73b850b992a88a5f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73b850b992a88a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73b850b992a88a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73B850B992A88A5F, GROUP_NAME, "count_rust_https_73b850b992a88a5f")]
    #[bench::empty(args = (0usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73b850b992a88a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73b850b992a88a5f)]
    fn rust_73b850b992a88a5f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73b850b992a88a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73b850b992a88a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73B850B992A88A5F,
        GROUP_NAME,
        "count_rust_https_73b850b992a88a5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73b850b992a88a5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73b850b992a88a5f)]
    fn reference_73b850b992a88a5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73b850b992a88a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a99e69b4e0fa93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A99E69B4E0FA93E,
        GROUP_NAME,
        "count_rust_https_b_sourceforge_sf_7a99e69b4e0fa93e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a99e69b4e0fa93e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a99e69b4e0fa93e)]
    fn rust_7a99e69b4e0fa93e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a99e69b4e0fa93e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a99e69b4e0fa93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A99E69B4E0FA93E,
        GROUP_NAME,
        "count_rust_https_b_sourceforge_sf_7a99e69b4e0fa93e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a99e69b4e0fa93e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a99e69b4e0fa93e)]
    fn reference_7a99e69b4e0fa93e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a99e69b4e0fa93e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89ba74e75b954ebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89BA74E75B954EBC,
        GROUP_NAME,
        "count_rust_a_b_en_coding_89ba74e75b954ebc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89ba74e75b954ebc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89ba74e75b954ebc)]
    fn rust_89ba74e75b954ebc(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89ba74e75b954ebc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89ba74e75b954ebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89BA74E75B954EBC,
        GROUP_NAME,
        "count_rust_a_b_en_coding_89ba74e75b954ebc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89ba74e75b954ebc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89ba74e75b954ebc)]
    fn reference_89ba74e75b954ebc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89ba74e75b954ebc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97591abb7666a93f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97591ABB7666A93F,
        GROUP_NAME,
        "count_pcre_phpstan_type_s_97591abb7666a93f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97591abb7666a93f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97591abb7666a93f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97591abb7666a93f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97591abb7666a93f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97591abb7666a93f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97591abb7666a93f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97591abb7666a93f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97591abb7666a93f)]
    #[bench::space_run(args = (8usize), setup = setup_native_97591abb7666a93f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97591abb7666a93f)]
    #[bench::alternating(args = (10usize), setup = setup_native_97591abb7666a93f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97591abb7666a93f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97591abb7666a93f)]
    fn native_97591abb7666a93f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97591abb7666a93f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97591abb7666a93f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97591ABB7666A93F,
        GROUP_NAME,
        "count_rust_phpstan_type_s_97591abb7666a93f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97591abb7666a93f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97591abb7666a93f)]
    fn rust_97591abb7666a93f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97591abb7666a93f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97591abb7666a93f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97591ABB7666A93F,
        GROUP_NAME,
        "count_rust_phpstan_type_s_97591abb7666a93f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97591abb7666a93f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97591abb7666a93f)]
    fn reference_97591abb7666a93f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97591abb7666a93f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4746559d4230eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4746559D4230EAF,
        GROUP_NAME,
        "count_rust_acategor_y_ies_z_c4746559d4230eaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4746559d4230eaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4746559d4230eaf)]
    fn rust_c4746559d4230eaf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4746559d4230eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4746559d4230eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4746559D4230EAF,
        GROUP_NAME,
        "count_rust_acategor_y_ies_z_c4746559d4230eaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4746559d4230eaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4746559d4230eaf)]
    fn reference_c4746559d4230eaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4746559d4230eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6eaa6b4dda8bfbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EAA6B4DDA8BFBC7,
        GROUP_NAME,
        "count_rust_ahttps_api_www_nuget_6eaa6b4dda8bfbc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6eaa6b4dda8bfbc7)]
    fn rust_6eaa6b4dda8bfbc7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6eaa6b4dda8bfbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6eaa6b4dda8bfbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EAA6B4DDA8BFBC7,
        GROUP_NAME,
        "count_rust_ahttps_api_www_nuget_6eaa6b4dda8bfbc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6eaa6b4dda8bfbc7)]
    fn reference_6eaa6b4dda8bfbc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6eaa6b4dda8bfbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecd8a275490bed8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECD8A275490BED8B,
        GROUP_NAME,
        "count_pcre_s_true_false_ecd8a275490bed8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecd8a275490bed8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecd8a275490bed8b)]
    fn native_ecd8a275490bed8b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecd8a275490bed8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecd8a275490bed8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECD8A275490BED8B,
        GROUP_NAME,
        "count_rust_s_true_false_ecd8a275490bed8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecd8a275490bed8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecd8a275490bed8b)]
    fn rust_ecd8a275490bed8b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecd8a275490bed8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecd8a275490bed8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECD8A275490BED8B,
        GROUP_NAME,
        "count_rust_s_true_false_ecd8a275490bed8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecd8a275490bed8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecd8a275490bed8b)]
    fn reference_ecd8a275490bed8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecd8a275490bed8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b461b48c7d6a67a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B461B48C7D6A67A1,
        GROUP_NAME,
        "count_pcre_https_ftp_ftp_gnu_b461b48c7d6a67a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b461b48c7d6a67a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b461b48c7d6a67a1)]
    fn native_b461b48c7d6a67a1(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b461b48c7d6a67a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b461b48c7d6a67a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B461B48C7D6A67A1,
        GROUP_NAME,
        "count_rust_https_ftp_ftp_gnu_b461b48c7d6a67a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b461b48c7d6a67a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b461b48c7d6a67a1)]
    fn rust_b461b48c7d6a67a1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b461b48c7d6a67a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b461b48c7d6a67a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B461B48C7D6A67A1,
        GROUP_NAME,
        "count_rust_https_ftp_ftp_gnu_b461b48c7d6a67a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b461b48c7d6a67a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b461b48c7d6a67a1)]
    fn reference_b461b48c7d6a67a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b461b48c7d6a67a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27fc5bf7e42b4f19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27FC5BF7E42B4F19,
        GROUP_NAME,
        "count_pcre_https_ftp_wss_27fc5bf7e42b4f19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::space_run(args = (8usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::alternating(args = (10usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27fc5bf7e42b4f19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27fc5bf7e42b4f19)]
    fn native_27fc5bf7e42b4f19(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27fc5bf7e42b4f19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27fc5bf7e42b4f19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27FC5BF7E42B4F19,
        GROUP_NAME,
        "count_rust_https_ftp_wss_27fc5bf7e42b4f19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27fc5bf7e42b4f19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27fc5bf7e42b4f19)]
    fn rust_27fc5bf7e42b4f19(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27fc5bf7e42b4f19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27fc5bf7e42b4f19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27FC5BF7E42B4F19,
        GROUP_NAME,
        "count_rust_https_ftp_wss_27fc5bf7e42b4f19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27fc5bf7e42b4f19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27fc5bf7e42b4f19)]
    fn reference_27fc5bf7e42b4f19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27fc5bf7e42b4f19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb486e4ce49034e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB486E4CE49034E5,
        GROUP_NAME,
        "count_pcre_https_git_github_com_fb486e4ce49034e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb486e4ce49034e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb486e4ce49034e5)]
    fn native_fb486e4ce49034e5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb486e4ce49034e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb486e4ce49034e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB486E4CE49034E5,
        GROUP_NAME,
        "count_rust_https_git_github_com_fb486e4ce49034e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb486e4ce49034e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb486e4ce49034e5)]
    fn rust_fb486e4ce49034e5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb486e4ce49034e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb486e4ce49034e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB486E4CE49034E5,
        GROUP_NAME,
        "count_rust_https_git_github_com_fb486e4ce49034e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb486e4ce49034e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb486e4ce49034e5)]
    fn reference_fb486e4ce49034e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb486e4ce49034e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e02c1960ab6386a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E02C1960AB6386A3,
        GROUP_NAME,
        "count_pcre_a_za_z_a_e02c1960ab6386a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e02c1960ab6386a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e02c1960ab6386a3)]
    fn native_e02c1960ab6386a3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e02c1960ab6386a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e02c1960ab6386a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E02C1960AB6386A3,
        GROUP_NAME,
        "count_rust_a_za_z_a_e02c1960ab6386a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e02c1960ab6386a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e02c1960ab6386a3)]
    fn rust_e02c1960ab6386a3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e02c1960ab6386a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e02c1960ab6386a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E02C1960AB6386A3,
        GROUP_NAME,
        "count_rust_a_za_z_a_e02c1960ab6386a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e02c1960ab6386a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e02c1960ab6386a3)]
    fn reference_e02c1960ab6386a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e02c1960ab6386a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92037a65d8d63c32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92037A65D8D63C32,
        GROUP_NAME,
        "count_pcre_16_t_4_d_92037a65d8d63c32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::space_run(args = (8usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::alternating(args = (10usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92037a65d8d63c32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92037a65d8d63c32)]
    fn native_92037a65d8d63c32(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92037a65d8d63c32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92037a65d8d63c32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92037A65D8D63C32,
        GROUP_NAME,
        "count_rust_16_t_4_d_92037a65d8d63c32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92037a65d8d63c32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92037a65d8d63c32)]
    fn rust_92037a65d8d63c32(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92037a65d8d63c32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92037a65d8d63c32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92037A65D8D63C32,
        GROUP_NAME,
        "count_rust_16_t_4_d_92037a65d8d63c32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92037a65d8d63c32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92037a65d8d63c32)]
    fn reference_92037a65d8d63c32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92037a65d8d63c32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad73ed6a8a8bdaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD73ED6A8A8BDAF,
        GROUP_NAME,
        "count_pcre_a_za_z_x_9ad73ed6a8a8bdaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad73ed6a8a8bdaf)]
    fn native_9ad73ed6a8a8bdaf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad73ed6a8a8bdaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ad73ed6a8a8bdaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AD73ED6A8A8BDAF,
        GROUP_NAME,
        "count_rust_a_za_z_x_9ad73ed6a8a8bdaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ad73ed6a8a8bdaf)]
    fn rust_9ad73ed6a8a8bdaf(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ad73ed6a8a8bdaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad73ed6a8a8bdaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD73ED6A8A8BDAF,
        GROUP_NAME,
        "count_rust_a_za_z_x_9ad73ed6a8a8bdaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad73ed6a8a8bdaf)]
    fn reference_9ad73ed6a8a8bdaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad73ed6a8a8bdaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f347bd8a2d386e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F347BD8A2D386E8,
        GROUP_NAME,
        "count_pcre_amoi_amoi_1_100_0f347bd8a2d386e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f347bd8a2d386e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f347bd8a2d386e8)]
    fn native_0f347bd8a2d386e8(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f347bd8a2d386e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f347bd8a2d386e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F347BD8A2D386E8,
        GROUP_NAME,
        "count_rust_amoi_amoi_1_100_0f347bd8a2d386e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f347bd8a2d386e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f347bd8a2d386e8)]
    fn rust_0f347bd8a2d386e8(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f347bd8a2d386e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f347bd8a2d386e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F347BD8A2D386E8,
        GROUP_NAME,
        "count_rust_amoi_amoi_1_100_0f347bd8a2d386e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f347bd8a2d386e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f347bd8a2d386e8)]
    fn reference_0f347bd8a2d386e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f347bd8a2d386e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78cb927f01adec4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78CB927F01ADEC4C,
        GROUP_NAME,
        "count_rust_show_describe_desc_explain_78cb927f01adec4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78cb927f01adec4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78cb927f01adec4c)]
    fn rust_78cb927f01adec4c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78cb927f01adec4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78cb927f01adec4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CB927F01ADEC4C,
        GROUP_NAME,
        "count_rust_show_describe_desc_explain_78cb927f01adec4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78cb927f01adec4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78cb927f01adec4c)]
    fn reference_78cb927f01adec4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78cb927f01adec4c"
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
                criterion::BenchmarkId::new(NATIVE_8F48FF3D12CC2DFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f48ff3d12cc2dfc(regime);
                    bencher.iter(|| native_8f48ff3d12cc2dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F48FF3D12CC2DFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f48ff3d12cc2dfc(regime);
                    bencher.iter(|| rust_8f48ff3d12cc2dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F48FF3D12CC2DFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f48ff3d12cc2dfc(regime);
                    bencher.iter(|| reference_8f48ff3d12cc2dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EC77CB342BCEA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ec77cb342bcea16(regime);
                    bencher.iter(|| native_2ec77cb342bcea16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EC77CB342BCEA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ec77cb342bcea16(regime);
                    bencher.iter(|| rust_2ec77cb342bcea16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EC77CB342BCEA16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ec77cb342bcea16(regime);
                    bencher.iter(|| reference_2ec77cb342bcea16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3154B347699265E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3154b347699265e9(regime);
                    bencher.iter(|| rust_3154b347699265e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3154B347699265E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3154b347699265e9(regime);
                    bencher.iter(|| reference_3154b347699265e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_925646CFFE980075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_925646cffe980075(regime);
                    bencher.iter(|| native_925646cffe980075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_925646CFFE980075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_925646cffe980075(regime);
                    bencher.iter(|| rust_925646cffe980075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_925646CFFE980075.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_925646cffe980075(regime);
                    bencher.iter(|| reference_925646cffe980075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE5C65058154C253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae5c65058154c253(regime);
                    bencher.iter(|| native_ae5c65058154c253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE5C65058154C253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae5c65058154c253(regime);
                    bencher.iter(|| rust_ae5c65058154c253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE5C65058154C253.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae5c65058154c253(regime);
                    bencher.iter(|| reference_ae5c65058154c253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFBD746273551195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efbd746273551195(regime);
                    bencher.iter(|| native_efbd746273551195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFBD746273551195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efbd746273551195(regime);
                    bencher.iter(|| rust_efbd746273551195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFBD746273551195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efbd746273551195(regime);
                    bencher.iter(|| reference_efbd746273551195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36786F99EDFE667A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36786f99edfe667a(regime);
                    bencher.iter(|| native_36786f99edfe667a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36786F99EDFE667A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36786f99edfe667a(regime);
                    bencher.iter(|| rust_36786f99edfe667a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36786F99EDFE667A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36786f99edfe667a(regime);
                    bencher.iter(|| reference_36786f99edfe667a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCA8916EFAA30CB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bca8916efaa30cb9(regime);
                    bencher.iter(|| native_bca8916efaa30cb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCA8916EFAA30CB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bca8916efaa30cb9(regime);
                    bencher.iter(|| rust_bca8916efaa30cb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCA8916EFAA30CB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bca8916efaa30cb9(regime);
                    bencher.iter(|| reference_bca8916efaa30cb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05849005FF70A25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05849005ff70a25e(regime);
                    bencher.iter(|| native_05849005ff70a25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05849005FF70A25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05849005ff70a25e(regime);
                    bencher.iter(|| rust_05849005ff70a25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05849005FF70A25E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05849005ff70a25e(regime);
                    bencher.iter(|| reference_05849005ff70a25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C6C040FB1736051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c6c040fb1736051(regime);
                    bencher.iter(|| native_3c6c040fb1736051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C6C040FB1736051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c6c040fb1736051(regime);
                    bencher.iter(|| rust_3c6c040fb1736051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C6C040FB1736051.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c6c040fb1736051(regime);
                    bencher.iter(|| reference_3c6c040fb1736051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D9981D8F4BC14B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d9981d8f4bc14b6(regime);
                    bencher.iter(|| native_0d9981d8f4bc14b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D9981D8F4BC14B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d9981d8f4bc14b6(regime);
                    bencher.iter(|| rust_0d9981d8f4bc14b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D9981D8F4BC14B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d9981d8f4bc14b6(regime);
                    bencher.iter(|| reference_0d9981d8f4bc14b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7075861FB0A37625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7075861fb0a37625(regime);
                    bencher.iter(|| native_7075861fb0a37625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7075861FB0A37625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7075861fb0a37625(regime);
                    bencher.iter(|| rust_7075861fb0a37625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7075861FB0A37625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7075861fb0a37625(regime);
                    bencher.iter(|| reference_7075861fb0a37625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D726016401E9FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d726016401e9ffa(regime);
                    bencher.iter(|| native_9d726016401e9ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D726016401E9FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d726016401e9ffa(regime);
                    bencher.iter(|| rust_9d726016401e9ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D726016401E9FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d726016401e9ffa(regime);
                    bencher.iter(|| reference_9d726016401e9ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDF97C5D9D7C0502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdf97c5d9d7c0502(regime);
                    bencher.iter(|| native_cdf97c5d9d7c0502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDF97C5D9D7C0502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdf97c5d9d7c0502(regime);
                    bencher.iter(|| rust_cdf97c5d9d7c0502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDF97C5D9D7C0502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdf97c5d9d7c0502(regime);
                    bencher.iter(|| reference_cdf97c5d9d7c0502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAA0F510251F91B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaa0f510251f91b6(regime);
                    bencher.iter(|| native_eaa0f510251f91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAA0F510251F91B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaa0f510251f91b6(regime);
                    bencher.iter(|| rust_eaa0f510251f91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAA0F510251F91B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaa0f510251f91b6(regime);
                    bencher.iter(|| reference_eaa0f510251f91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D11783870088650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d11783870088650(regime);
                    bencher.iter(|| native_2d11783870088650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D11783870088650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d11783870088650(regime);
                    bencher.iter(|| rust_2d11783870088650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D11783870088650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d11783870088650(regime);
                    bencher.iter(|| reference_2d11783870088650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF7D6E8D3D1FA910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef7d6e8d3d1fa910(regime);
                    bencher.iter(|| native_ef7d6e8d3d1fa910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF7D6E8D3D1FA910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef7d6e8d3d1fa910(regime);
                    bencher.iter(|| rust_ef7d6e8d3d1fa910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF7D6E8D3D1FA910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef7d6e8d3d1fa910(regime);
                    bencher.iter(|| reference_ef7d6e8d3d1fa910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73B850B992A88A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73b850b992a88a5f(regime);
                    bencher.iter(|| native_73b850b992a88a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73B850B992A88A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73b850b992a88a5f(regime);
                    bencher.iter(|| rust_73b850b992a88a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73B850B992A88A5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73b850b992a88a5f(regime);
                    bencher.iter(|| reference_73b850b992a88a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A99E69B4E0FA93E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a99e69b4e0fa93e(regime);
                    bencher.iter(|| rust_7a99e69b4e0fa93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A99E69B4E0FA93E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a99e69b4e0fa93e(regime);
                    bencher.iter(|| reference_7a99e69b4e0fa93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89BA74E75B954EBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89ba74e75b954ebc(regime);
                    bencher.iter(|| rust_89ba74e75b954ebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89BA74E75B954EBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89ba74e75b954ebc(regime);
                    bencher.iter(|| reference_89ba74e75b954ebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97591ABB7666A93F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97591abb7666a93f(regime);
                    bencher.iter(|| native_97591abb7666a93f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97591ABB7666A93F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97591abb7666a93f(regime);
                    bencher.iter(|| rust_97591abb7666a93f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97591ABB7666A93F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97591abb7666a93f(regime);
                    bencher.iter(|| reference_97591abb7666a93f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4746559D4230EAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4746559d4230eaf(regime);
                    bencher.iter(|| rust_c4746559d4230eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4746559D4230EAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4746559d4230eaf(regime);
                    bencher.iter(|| reference_c4746559d4230eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EAA6B4DDA8BFBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6eaa6b4dda8bfbc7(regime);
                    bencher.iter(|| rust_6eaa6b4dda8bfbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EAA6B4DDA8BFBC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6eaa6b4dda8bfbc7(regime);
                    bencher.iter(|| reference_6eaa6b4dda8bfbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECD8A275490BED8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecd8a275490bed8b(regime);
                    bencher.iter(|| native_ecd8a275490bed8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECD8A275490BED8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecd8a275490bed8b(regime);
                    bencher.iter(|| rust_ecd8a275490bed8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECD8A275490BED8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecd8a275490bed8b(regime);
                    bencher.iter(|| reference_ecd8a275490bed8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B461B48C7D6A67A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b461b48c7d6a67a1(regime);
                    bencher.iter(|| native_b461b48c7d6a67a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B461B48C7D6A67A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b461b48c7d6a67a1(regime);
                    bencher.iter(|| rust_b461b48c7d6a67a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B461B48C7D6A67A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b461b48c7d6a67a1(regime);
                    bencher.iter(|| reference_b461b48c7d6a67a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27FC5BF7E42B4F19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27fc5bf7e42b4f19(regime);
                    bencher.iter(|| native_27fc5bf7e42b4f19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27FC5BF7E42B4F19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27fc5bf7e42b4f19(regime);
                    bencher.iter(|| rust_27fc5bf7e42b4f19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27FC5BF7E42B4F19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27fc5bf7e42b4f19(regime);
                    bencher.iter(|| reference_27fc5bf7e42b4f19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB486E4CE49034E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb486e4ce49034e5(regime);
                    bencher.iter(|| native_fb486e4ce49034e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB486E4CE49034E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb486e4ce49034e5(regime);
                    bencher.iter(|| rust_fb486e4ce49034e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB486E4CE49034E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb486e4ce49034e5(regime);
                    bencher.iter(|| reference_fb486e4ce49034e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E02C1960AB6386A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e02c1960ab6386a3(regime);
                    bencher.iter(|| native_e02c1960ab6386a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E02C1960AB6386A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e02c1960ab6386a3(regime);
                    bencher.iter(|| rust_e02c1960ab6386a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E02C1960AB6386A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e02c1960ab6386a3(regime);
                    bencher.iter(|| reference_e02c1960ab6386a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92037A65D8D63C32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92037a65d8d63c32(regime);
                    bencher.iter(|| native_92037a65d8d63c32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92037A65D8D63C32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92037a65d8d63c32(regime);
                    bencher.iter(|| rust_92037a65d8d63c32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92037A65D8D63C32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92037a65d8d63c32(regime);
                    bencher.iter(|| reference_92037a65d8d63c32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD73ED6A8A8BDAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad73ed6a8a8bdaf(regime);
                    bencher.iter(|| native_9ad73ed6a8a8bdaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AD73ED6A8A8BDAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ad73ed6a8a8bdaf(regime);
                    bencher.iter(|| rust_9ad73ed6a8a8bdaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD73ED6A8A8BDAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad73ed6a8a8bdaf(regime);
                    bencher.iter(|| reference_9ad73ed6a8a8bdaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F347BD8A2D386E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f347bd8a2d386e8(regime);
                    bencher.iter(|| native_0f347bd8a2d386e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F347BD8A2D386E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f347bd8a2d386e8(regime);
                    bencher.iter(|| rust_0f347bd8a2d386e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F347BD8A2D386E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f347bd8a2d386e8(regime);
                    bencher.iter(|| reference_0f347bd8a2d386e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CB927F01ADEC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78cb927f01adec4c(regime);
                    bencher.iter(|| rust_78cb927f01adec4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CB927F01ADEC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78cb927f01adec4c(regime);
                    bencher.iter(|| reference_78cb927f01adec4c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8F48FF3D12CC2DFC , RUST_8F48FF3D12CC2DFC , REFERENCE_8F48FF3D12CC2DFC , NATIVE_2EC77CB342BCEA16 , RUST_2EC77CB342BCEA16 , REFERENCE_2EC77CB342BCEA16 , RUST_3154B347699265E9 , REFERENCE_3154B347699265E9 , NATIVE_925646CFFE980075 , RUST_925646CFFE980075 , REFERENCE_925646CFFE980075 , NATIVE_AE5C65058154C253 , RUST_AE5C65058154C253 , REFERENCE_AE5C65058154C253 , NATIVE_EFBD746273551195 , RUST_EFBD746273551195 , REFERENCE_EFBD746273551195 , NATIVE_36786F99EDFE667A , RUST_36786F99EDFE667A , REFERENCE_36786F99EDFE667A , NATIVE_BCA8916EFAA30CB9 , RUST_BCA8916EFAA30CB9 , REFERENCE_BCA8916EFAA30CB9 , NATIVE_05849005FF70A25E , RUST_05849005FF70A25E , REFERENCE_05849005FF70A25E , NATIVE_3C6C040FB1736051 , RUST_3C6C040FB1736051 , REFERENCE_3C6C040FB1736051 , NATIVE_0D9981D8F4BC14B6 , RUST_0D9981D8F4BC14B6 , REFERENCE_0D9981D8F4BC14B6 , NATIVE_7075861FB0A37625 , RUST_7075861FB0A37625 , REFERENCE_7075861FB0A37625 , NATIVE_9D726016401E9FFA , RUST_9D726016401E9FFA , REFERENCE_9D726016401E9FFA , NATIVE_CDF97C5D9D7C0502 , RUST_CDF97C5D9D7C0502 , REFERENCE_CDF97C5D9D7C0502 , NATIVE_EAA0F510251F91B6 , RUST_EAA0F510251F91B6 , REFERENCE_EAA0F510251F91B6 , NATIVE_2D11783870088650 , RUST_2D11783870088650 , REFERENCE_2D11783870088650 , NATIVE_EF7D6E8D3D1FA910 , RUST_EF7D6E8D3D1FA910 , REFERENCE_EF7D6E8D3D1FA910 , NATIVE_73B850B992A88A5F , RUST_73B850B992A88A5F , REFERENCE_73B850B992A88A5F , RUST_7A99E69B4E0FA93E , REFERENCE_7A99E69B4E0FA93E , RUST_89BA74E75B954EBC , REFERENCE_89BA74E75B954EBC , NATIVE_97591ABB7666A93F , RUST_97591ABB7666A93F , REFERENCE_97591ABB7666A93F , RUST_C4746559D4230EAF , REFERENCE_C4746559D4230EAF , RUST_6EAA6B4DDA8BFBC7 , REFERENCE_6EAA6B4DDA8BFBC7 , NATIVE_ECD8A275490BED8B , RUST_ECD8A275490BED8B , REFERENCE_ECD8A275490BED8B , NATIVE_B461B48C7D6A67A1 , RUST_B461B48C7D6A67A1 , REFERENCE_B461B48C7D6A67A1 , NATIVE_27FC5BF7E42B4F19 , RUST_27FC5BF7E42B4F19 , REFERENCE_27FC5BF7E42B4F19 , NATIVE_FB486E4CE49034E5 , RUST_FB486E4CE49034E5 , REFERENCE_FB486E4CE49034E5 , NATIVE_E02C1960AB6386A3 , RUST_E02C1960AB6386A3 , REFERENCE_E02C1960AB6386A3 , NATIVE_92037A65D8D63C32 , RUST_92037A65D8D63C32 , REFERENCE_92037A65D8D63C32 , NATIVE_9AD73ED6A8A8BDAF , RUST_9AD73ED6A8A8BDAF , REFERENCE_9AD73ED6A8A8BDAF , NATIVE_0F347BD8A2D386E8 , RUST_0F347BD8A2D386E8 , REFERENCE_0F347BD8A2D386E8 , RUST_78CB927F01ADEC4C , REFERENCE_78CB927F01ADEC4C] , } , } ,);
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
