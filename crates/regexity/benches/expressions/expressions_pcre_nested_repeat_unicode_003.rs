//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_003";
regexity::regex!(
    Native0,
    "AUTH\\s+\\S+\\s+(?:[a-zA-Z0-9\\+\\/=]{4})*+[a-zA-Z0-9\\+\\/=]{3}\\s",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "AUTH\\s+\\S+\\s+(?:[a-zA-Z0-9\\+\\/=]{4})*+[a-zA-Z0-9\\+\\/=]{3}\\s",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\x1b\\[\\d+(?:;\\d+)*m", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\x1b\\[\\d+(?:;\\d+)*m", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "Location\\:(?:.*?\\s+-F\\S+\\s+){2}",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Location\\:(?:.*?\\s+-F\\S+\\s+){2}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?((issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?)?(\\sno-?readme\\$)?",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?((issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?)?(\\sno-?readme\\$)?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/(issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/(issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\$\\{[^}]{1,20}}(\\[[^\\]]{1,20}\\])?\\(\\$\\{",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\$\\{[^}]{1,20}}(\\[[^\\]]{1,20}\\])?\\(\\$\\{",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "-.*?(\\{% block (.*?) %})+", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "-.*?(\\{% block (.*?) %})+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\+.*?(\\{% block (.*?) %})+", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\+.*?(\\{% block (.*?) %})+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "href=.*?example[._-]v?(\\d+(?:\\.\\d+)*)(?:\\.[a-z]+|/)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "href=.*?example[._-]v?(\\d+(?:\\.\\d+)*)(?:\\.[a-z]+|/)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Duplicate entry '.*?' for key '(?:.*?\\.)?(.+?)'",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Duplicate entry '.*?' for key '(?:.*?\\.)?(.+?)'",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\/Filter.*(\\/ASCIIHexDecode\\W+|\\/LZWDecode\\W+|\\/ASCII85Decode\\W+|\\/FlateDecode\\W+|\\/RunLengthDecode){2}",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\/Filter.*(\\/ASCIIHexDecode\\W+|\\/LZWDecode\\W+|\\/ASCII85Decode\\W+|\\/FlateDecode\\W+|\\/RunLengthDecode){2}",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "'[^'\\\\]*(?:\\\\.[^'\\\\]*)*'", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "'[^'\\\\]*(?:\\\\.[^'\\\\]*)*'", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\"[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*\"",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\"[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "'[^\\\\']*(?:\\\\.[^\\\\']*)*'", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "'[^\\\\']*(?:\\\\.[^\\\\']*)*'", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "/t/.*(/\\d+)?", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "/t/.*(/\\d+)?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\$connection\\s*->\\s*(insert|update|delete)\\s*\\(\\s*['\"]([a-z_]+)['\"](?:\\s*,\\s*(\\[[^\\[\\]]*\\]))?",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\$connection\\s*->\\s*(insert|update|delete)\\s*\\(\\s*['\"]([a-z_]+)['\"](?:\\s*,\\s*(\\[[^\\[\\]]*\\]))?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "if\\s*\\(\\s*mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\)(?:\\s*\\n?\\s*or\\s+mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\))*\\s*\\)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "if\\s*\\(\\s*mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\)(?:\\s*\\n?\\s*or\\s+mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\))*\\s*\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "X-PHP-Originating-Script: ([\\w\\.]+(.*\\.php))?",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "X-PHP-Originating-Script: ([\\w\\.]+(.*\\.php))?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "X-PHP-Script: ([\\w\\.\\/]+\\/(.*\\.php))?",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "X-PHP-Script: ([\\w\\.\\/]+\\/(.*\\.php))?",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\{([^{}]*:)?[a-z0-9_]+?(:[^{}]*)?\\}",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\{([^{}]*:)?[a-z0-9_]+?(:[^{}]*)?\\}",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "X-PHP-Filename: (\\/[\\w]+\\/(.*\\.php))?",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "X-PHP-Filename: (\\/[\\w]+\\/(.*\\.php))?",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "X-Source-Args: (\\/[\\w]+\\/(.*\\.php))?",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "X-Source-Args: (\\/[\\w]+\\/(.*\\.php))?",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "https://app\\.stackery\\.io/editor/design(?<params>\\?.*)?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "https://app\\.stackery\\.io/editor/design(?<params>\\?.*)?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "eval\\(([\\s]+)?(unescape|atob)\\(",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "eval\\(([\\s]+)?(unescape|atob)\\(", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?eval;",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?eval;",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?\\[([\\s]+)?\\\"\\\\x[0-9a-fA-F]+",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?\\[([\\s]+)?\\\"\\\\x[0-9a-fA-F]+",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "<!--more(.*?)?-->", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "<!--more(.*?)?-->", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\$(::)?(\\w+::)*\\w+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\$(::)?(\\w+::)*\\w+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "https://(?:(?<subdomain>\\w+)\\.)?(?:stackexchange\\.com|stackoverflow\\.com)/(?<post_type>q|a|questions)/(?<id>\\d{1,20})",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "https://(?:(?<subdomain>\\w+)\\.)?(?:stackexchange\\.com|stackoverflow\\.com)/(?<post_type>q|a|questions)/(?<id>\\d{1,20})",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "https://(?:(?<subdomain>[\\w-]{1,110})\\.)?glitch(?:\\.me|\\.com)(?:/edit/#!/)?(?<slug>[\\w-]{1,110})?(?<params>\\?.*)?",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "https://(?:\\w+.)?medium\\.com/(?:@\\w+/)?[\\w-]+",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "https://(?:\\w+.)?medium\\.com/(?:@\\w+/)?[\\w-]+",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "https://(?:[\\w-]+\\.)?zoom\\.us/(?:s|j|my)/\\S+",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "https://(?:[\\w-]+\\.)?zoom\\.us/(?:s|j|my)/\\S+",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4596usize,
        id: "7c3822d40e21c68a",
        pattern: "AUTH\\s+\\S+\\s+(?:[a-zA-Z0-9\\+\\/=]{4})*+[a-zA-Z0-9\\+\\/=]{3}\\s",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-6789/cve-2018-6789.rules",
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
        index: 8416usize,
        id: "034ef36bb8d59acf",
        pattern: "\\x1b\\[\\d+(?:;\\d+)*m",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/.gitlab-ci/scripts/component-coverage-metrics.php",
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
        index: 4945usize,
        id: "b274afeec1af3e5a",
        pattern: "Location\\:(?:.*?\\s+-F\\S+\\s+){2}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2016-9565/CVE-2016-9565.rules",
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
        index: 13399usize,
        id: "22d1f0ee131f846f",
        pattern: "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?((issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?)?(\\sno-?readme\\$)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/github_tag.rb",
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
        index: 13397usize,
        id: "a1a22b80dc576b72",
        pattern: "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/(issues|pull)/\\d+((#issuecomment-|#discussion_|#pullrequestreview-)\\w+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/github_tag/github_issue_tag.rb",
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
        index: 6319usize,
        id: "5f3e2cdb6b687200",
        pattern: "\\$\\{[^}]{1,20}}(\\[[^\\]]{1,20}\\])?\\(\\$\\{",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 3346usize,
        id: "9b3a79ecb707cab2",
        pattern: "-.*?(\\{% block (.*?) %})+",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/RemovedTwigBlocks.php",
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
        index: 6573usize,
        id: "e4dd21b865f3a83a",
        pattern: "\\+.*?(\\{% block (.*?) %})+",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/RemovedTwigBlocks.php",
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
        index: 13365usize,
        id: "d1b1e53e22dc40e2",
        pattern: "href=.*?example[._-]v?(\\d+(?:\\.\\d+)*)(?:\\.[a-z]+|/)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/gnu.rb",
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
        index: 4810usize,
        id: "3c688e4c2aa76c80",
        pattern: "Duplicate entry '.*?' for key '(?:.*?\\.)?(.+?)'",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/MySqlConnection.php",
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
        index: 6825usize,
        id: "df1ed4399a32dffa",
        pattern: "\\/Filter.*(\\/ASCIIHexDecode\\W+|\\/LZWDecode\\W+|\\/ASCII85Decode\\W+|\\/FlateDecode\\W+|\\/RunLengthDecode){2}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 480usize,
        id: "3c589d5026ff430d",
        pattern: "'[^'\\\\]*(?:\\\\.[^'\\\\]*)*'",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 281usize,
        id: "950bd48b4c99159d",
        pattern: "\"[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*\"",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 482usize,
        id: "cea84e5f5dfd6b8d",
        pattern: "'[^\\\\']*(?:\\\\.[^\\\\']*)*'",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/RequireExtendedFormatting.pm",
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
        index: 3664usize,
        id: "c8d2b6caf9a0cfc7",
        pattern: "/t/.*(/\\d+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/discourse_topic_onebox.rb",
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
        index: 6329usize,
        id: "431fc3973a5ae707",
        pattern: "\\$connection\\s*->\\s*(insert|update|delete)\\s*\\(\\s*['\"]([a-z_]+)['\"](?:\\s*,\\s*(\\[[^\\[\\]]*\\]))?",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
        index: 13461usize,
        id: "d7909e85ca8bd2d6",
        pattern: "if\\s*\\(\\s*mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\)(?:\\s*\\n?\\s*or\\s+mysql_version_eq\\(\\s*\\d+,\\s*\\d+\\s*\\))*\\s*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/lts_autobump.pl",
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
        index: 5264usize,
        id: "5e867770a749045b",
        pattern: "X-PHP-Originating-Script: ([\\w\\.]+(.*\\.php))?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/email/Email_PHP_Mailer.yar",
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
        index: 5265usize,
        id: "296d081239e9d90f",
        pattern: "X-PHP-Script: ([\\w\\.\\/]+\\/(.*\\.php))?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/email/Email_PHP_Mailer.yar",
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
        index: 8468usize,
        id: "8c8e158908591dd2",
        pattern: "\\{([^{}]*:)?[a-z0-9_]+?(:[^{}]*)?\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 5263usize,
        id: "b9ab9fefd2672019",
        pattern: "X-PHP-Filename: (\\/[\\w]+\\/(.*\\.php))?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/email/Email_PHP_Mailer.yar",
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
        index: 5266usize,
        id: "fc6fcc6de9d8b6d4",
        pattern: "X-Source-Args: (\\/[\\w]+\\/(.*\\.php))?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/email/Email_PHP_Mailer.yar",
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
        index: 13387usize,
        id: "09ebd6784a9f2548",
        pattern: "https://app\\.stackery\\.io/editor/design(?<params>\\?.*)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackery_tag.rb",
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
        index: 13242usize,
        id: "0f9efbaa35ed8c12",
        pattern: "eval\\(([\\s]+)?(unescape|atob)\\(",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
        index: 13879usize,
        id: "1b993d4c2782ba99",
        pattern: "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?eval;",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
        index: 13878usize,
        id: "2a6fca8ed06ed24e",
        pattern: "var([\\s]+)?([a-zA-Z_$])+([a-zA-Z0-9_$]+)?([\\s]+)?=([\\s]+)?\\[([\\s]+)?\\\"\\\\x[0-9a-fA-F]+",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
        index: 4220usize,
        id: "557c6ef2df024b98",
        pattern: "<!--more(.*?)?-->",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 6244usize,
        id: "536228fe064ebf1c",
        pattern: "\\$(::)?(\\w+::)*\\w+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 13371usize,
        id: "256545fbfcd56c8a",
        pattern: "https://(?:(?<subdomain>\\w+)\\.)?(?:stackexchange\\.com|stackoverflow\\.com)/(?<post_type>q|a|questions)/(?<id>\\d{1,20})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackexchange_tag.rb",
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
        index: 13370usize,
        id: "0df5fbffa2ca714b",
        pattern: "https://(?:(?<subdomain>[\\w-]{1,110})\\.)?glitch(?:\\.me|\\.com)(?:/edit/#!/)?(?<slug>[\\w-]{1,110})?(?<params>\\?.*)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/glitch_tag.rb",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("Compiled regex exceeds size limit of 10485760 bytes."),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 13375usize,
        id: "c9d7fcb7c3aa4767",
        pattern: "https://(?:\\w+.)?medium\\.com/(?:@\\w+/)?[\\w-]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/medium_tag.rb",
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
        index: 13372usize,
        id: "1ee0ee0babad2538",
        pattern: "https://(?:[\\w-]+\\.)?zoom\\.us/(?:s|j|my)/\\S+",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/zoom_link_extractor.rb",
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
    fn setup_native_7c3822d40e21c68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C3822D40E21C68A,
        GROUP_NAME,
        "count_pcre_auth_s_s_s_7c3822d40e21c68a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c3822d40e21c68a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c3822d40e21c68a)]
    fn native_7c3822d40e21c68a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c3822d40e21c68a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c3822d40e21c68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C3822D40E21C68A,
        GROUP_NAME,
        "count_rust_auth_s_s_s_7c3822d40e21c68a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c3822d40e21c68a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c3822d40e21c68a)]
    fn rust_7c3822d40e21c68a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c3822d40e21c68a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c3822d40e21c68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C3822D40E21C68A,
        GROUP_NAME,
        "count_rust_auth_s_s_s_7c3822d40e21c68a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c3822d40e21c68a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c3822d40e21c68a)]
    fn reference_7c3822d40e21c68a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c3822d40e21c68a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_034ef36bb8d59acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_034EF36BB8D59ACF,
        GROUP_NAME,
        "count_rust_x1b_d_d_m_034ef36bb8d59acf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_034ef36bb8d59acf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_034ef36bb8d59acf)]
    fn rust_034ef36bb8d59acf(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_034ef36bb8d59acf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_034ef36bb8d59acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_034EF36BB8D59ACF,
        GROUP_NAME,
        "count_rust_x1b_d_d_m_034ef36bb8d59acf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_034ef36bb8d59acf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_034ef36bb8d59acf)]
    fn reference_034ef36bb8d59acf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_034ef36bb8d59acf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b274afeec1af3e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B274AFEEC1AF3E5A,
        GROUP_NAME,
        "count_rust_location_s_f_s_b274afeec1af3e5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b274afeec1af3e5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b274afeec1af3e5a)]
    fn rust_b274afeec1af3e5a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b274afeec1af3e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b274afeec1af3e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B274AFEEC1AF3E5A,
        GROUP_NAME,
        "count_rust_location_s_f_s_b274afeec1af3e5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b274afeec1af3e5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b274afeec1af3e5a)]
    fn reference_b274afeec1af3e5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b274afeec1af3e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22d1f0ee131f846f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22D1F0EE131F846F,
        GROUP_NAME,
        "count_pcre_https_github_com_w_22d1f0ee131f846f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::space_run(args = (8usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::alternating(args = (10usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22d1f0ee131f846f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22d1f0ee131f846f)]
    fn native_22d1f0ee131f846f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22d1f0ee131f846f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22d1f0ee131f846f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22D1F0EE131F846F,
        GROUP_NAME,
        "count_rust_https_github_com_w_22d1f0ee131f846f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22d1f0ee131f846f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22d1f0ee131f846f)]
    fn rust_22d1f0ee131f846f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22d1f0ee131f846f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22d1f0ee131f846f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22D1F0EE131F846F,
        GROUP_NAME,
        "count_rust_https_github_com_w_22d1f0ee131f846f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22d1f0ee131f846f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22d1f0ee131f846f)]
    fn reference_22d1f0ee131f846f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22d1f0ee131f846f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1a22b80dc576b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1A22B80DC576B72,
        GROUP_NAME,
        "count_pcre_https_github_com_w_a1a22b80dc576b72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1a22b80dc576b72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1a22b80dc576b72)]
    fn native_a1a22b80dc576b72(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1a22b80dc576b72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1a22b80dc576b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1A22B80DC576B72,
        GROUP_NAME,
        "count_rust_https_github_com_w_a1a22b80dc576b72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1a22b80dc576b72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1a22b80dc576b72)]
    fn rust_a1a22b80dc576b72(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1a22b80dc576b72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1a22b80dc576b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1A22B80DC576B72,
        GROUP_NAME,
        "count_rust_https_github_com_w_a1a22b80dc576b72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1a22b80dc576b72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1a22b80dc576b72)]
    fn reference_a1a22b80dc576b72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1a22b80dc576b72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f3e2cdb6b687200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F3E2CDB6B687200,
        GROUP_NAME,
        "count_rust_1_20_1_20_5f3e2cdb6b687200"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f3e2cdb6b687200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f3e2cdb6b687200)]
    fn rust_5f3e2cdb6b687200(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f3e2cdb6b687200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f3e2cdb6b687200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F3E2CDB6B687200,
        GROUP_NAME,
        "count_rust_1_20_1_20_5f3e2cdb6b687200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f3e2cdb6b687200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f3e2cdb6b687200)]
    fn reference_5f3e2cdb6b687200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f3e2cdb6b687200"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b3a79ecb707cab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B3A79ECB707CAB2,
        GROUP_NAME,
        "count_pcre_block_9b3a79ecb707cab2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b3a79ecb707cab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b3a79ecb707cab2)]
    fn native_9b3a79ecb707cab2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b3a79ecb707cab2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b3a79ecb707cab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B3A79ECB707CAB2, GROUP_NAME, "count_rust_block_9b3a79ecb707cab2")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b3a79ecb707cab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b3a79ecb707cab2)]
    fn rust_9b3a79ecb707cab2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b3a79ecb707cab2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b3a79ecb707cab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B3A79ECB707CAB2,
        GROUP_NAME,
        "count_rust_block_9b3a79ecb707cab2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b3a79ecb707cab2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b3a79ecb707cab2)]
    fn reference_9b3a79ecb707cab2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b3a79ecb707cab2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4dd21b865f3a83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4DD21B865F3A83A,
        GROUP_NAME,
        "count_pcre_block_e4dd21b865f3a83a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4dd21b865f3a83a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4dd21b865f3a83a)]
    fn native_e4dd21b865f3a83a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4dd21b865f3a83a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4dd21b865f3a83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4DD21B865F3A83A, GROUP_NAME, "count_rust_block_e4dd21b865f3a83a")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4dd21b865f3a83a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4dd21b865f3a83a)]
    fn rust_e4dd21b865f3a83a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4dd21b865f3a83a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4dd21b865f3a83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4DD21B865F3A83A,
        GROUP_NAME,
        "count_rust_block_e4dd21b865f3a83a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4dd21b865f3a83a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4dd21b865f3a83a)]
    fn reference_e4dd21b865f3a83a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4dd21b865f3a83a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1b1e53e22dc40e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1B1E53E22DC40E2,
        GROUP_NAME,
        "count_rust_href_example_v_d_d1b1e53e22dc40e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1b1e53e22dc40e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1b1e53e22dc40e2)]
    fn rust_d1b1e53e22dc40e2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1b1e53e22dc40e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1b1e53e22dc40e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1B1E53E22DC40E2,
        GROUP_NAME,
        "count_rust_href_example_v_d_d1b1e53e22dc40e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1b1e53e22dc40e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1b1e53e22dc40e2)]
    fn reference_d1b1e53e22dc40e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1b1e53e22dc40e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c688e4c2aa76c80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C688E4C2AA76C80,
        GROUP_NAME,
        "count_rust_duplicate_entry_for_key_3c688e4c2aa76c80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c688e4c2aa76c80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c688e4c2aa76c80)]
    fn rust_3c688e4c2aa76c80(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c688e4c2aa76c80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c688e4c2aa76c80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C688E4C2AA76C80,
        GROUP_NAME,
        "count_rust_duplicate_entry_for_key_3c688e4c2aa76c80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c688e4c2aa76c80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c688e4c2aa76c80)]
    fn reference_3c688e4c2aa76c80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c688e4c2aa76c80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df1ed4399a32dffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF1ED4399A32DFFA,
        GROUP_NAME,
        "count_pcre_filter_asciihexdecode_w_lzwd_df1ed4399a32dffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df1ed4399a32dffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df1ed4399a32dffa)]
    fn native_df1ed4399a32dffa(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df1ed4399a32dffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df1ed4399a32dffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF1ED4399A32DFFA,
        GROUP_NAME,
        "count_rust_filter_asciihexdecode_w_lzwd_df1ed4399a32dffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df1ed4399a32dffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df1ed4399a32dffa)]
    fn rust_df1ed4399a32dffa(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df1ed4399a32dffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df1ed4399a32dffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF1ED4399A32DFFA,
        GROUP_NAME,
        "count_rust_filter_asciihexdecode_w_lzwd_df1ed4399a32dffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df1ed4399a32dffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df1ed4399a32dffa)]
    fn reference_df1ed4399a32dffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df1ed4399a32dffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c589d5026ff430d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C589D5026FF430D,
        GROUP_NAME,
        "count_rust_pattern_3c589d5026ff430d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c589d5026ff430d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c589d5026ff430d)]
    fn rust_3c589d5026ff430d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c589d5026ff430d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c589d5026ff430d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C589D5026FF430D,
        GROUP_NAME,
        "count_rust_pattern_3c589d5026ff430d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c589d5026ff430d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c589d5026ff430d)]
    fn reference_3c589d5026ff430d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c589d5026ff430d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_950bd48b4c99159d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_950BD48B4C99159D,
        GROUP_NAME,
        "count_rust_pattern_950bd48b4c99159d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_950bd48b4c99159d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_950bd48b4c99159d)]
    fn rust_950bd48b4c99159d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_950bd48b4c99159d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_950bd48b4c99159d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_950BD48B4C99159D,
        GROUP_NAME,
        "count_rust_pattern_950bd48b4c99159d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_950bd48b4c99159d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_950bd48b4c99159d)]
    fn reference_950bd48b4c99159d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_950bd48b4c99159d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cea84e5f5dfd6b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEA84E5F5DFD6B8D,
        GROUP_NAME,
        "count_rust_pattern_cea84e5f5dfd6b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cea84e5f5dfd6b8d)]
    fn rust_cea84e5f5dfd6b8d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cea84e5f5dfd6b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cea84e5f5dfd6b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEA84E5F5DFD6B8D,
        GROUP_NAME,
        "count_rust_pattern_cea84e5f5dfd6b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cea84e5f5dfd6b8d)]
    fn reference_cea84e5f5dfd6b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cea84e5f5dfd6b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8d2b6caf9a0cfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C8D2B6CAF9A0CFC7, GROUP_NAME, "count_pcre_t_d_c8d2b6caf9a0cfc7")]
    #[bench::empty(args = (0usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8d2b6caf9a0cfc7)]
    fn native_c8d2b6caf9a0cfc7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8d2b6caf9a0cfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8d2b6caf9a0cfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C8D2B6CAF9A0CFC7, GROUP_NAME, "count_rust_t_d_c8d2b6caf9a0cfc7")]
    #[bench::empty(args = (0usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8d2b6caf9a0cfc7)]
    fn rust_c8d2b6caf9a0cfc7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8d2b6caf9a0cfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8d2b6caf9a0cfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8D2B6CAF9A0CFC7,
        GROUP_NAME,
        "count_rust_t_d_c8d2b6caf9a0cfc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8d2b6caf9a0cfc7)]
    fn reference_c8d2b6caf9a0cfc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8d2b6caf9a0cfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_431fc3973a5ae707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_431FC3973A5AE707,
        GROUP_NAME,
        "count_rust_connection_s_s_insert_431fc3973a5ae707"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::space_run(args = (8usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::alternating(args = (10usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_431fc3973a5ae707)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_431fc3973a5ae707)]
    fn rust_431fc3973a5ae707(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_431fc3973a5ae707"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_431fc3973a5ae707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_431FC3973A5AE707,
        GROUP_NAME,
        "count_rust_connection_s_s_insert_431fc3973a5ae707"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_431fc3973a5ae707)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_431fc3973a5ae707)]
    fn reference_431fc3973a5ae707(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_431fc3973a5ae707"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7909e85ca8bd2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7909E85CA8BD2D6,
        GROUP_NAME,
        "count_rust_if_s_s_mysql_d7909e85ca8bd2d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7909e85ca8bd2d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7909e85ca8bd2d6)]
    fn rust_d7909e85ca8bd2d6(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7909e85ca8bd2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7909e85ca8bd2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7909E85CA8BD2D6,
        GROUP_NAME,
        "count_rust_if_s_s_mysql_d7909e85ca8bd2d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7909e85ca8bd2d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7909e85ca8bd2d6)]
    fn reference_d7909e85ca8bd2d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7909e85ca8bd2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e867770a749045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E867770A749045B,
        GROUP_NAME,
        "count_pcre_x_php_originating_script_5e867770a749045b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e867770a749045b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e867770a749045b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e867770a749045b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e867770a749045b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e867770a749045b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e867770a749045b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e867770a749045b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e867770a749045b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e867770a749045b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e867770a749045b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e867770a749045b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e867770a749045b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e867770a749045b)]
    fn native_5e867770a749045b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e867770a749045b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e867770a749045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E867770A749045B,
        GROUP_NAME,
        "count_rust_x_php_originating_script_5e867770a749045b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e867770a749045b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e867770a749045b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e867770a749045b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e867770a749045b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e867770a749045b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e867770a749045b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e867770a749045b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e867770a749045b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e867770a749045b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e867770a749045b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e867770a749045b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e867770a749045b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e867770a749045b)]
    fn rust_5e867770a749045b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e867770a749045b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e867770a749045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E867770A749045B,
        GROUP_NAME,
        "count_rust_x_php_originating_script_5e867770a749045b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e867770a749045b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e867770a749045b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e867770a749045b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e867770a749045b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e867770a749045b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e867770a749045b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e867770a749045b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e867770a749045b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e867770a749045b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e867770a749045b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e867770a749045b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e867770a749045b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e867770a749045b)]
    fn reference_5e867770a749045b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e867770a749045b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_296d081239e9d90f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_296D081239E9D90F,
        GROUP_NAME,
        "count_pcre_x_php_script_w_296d081239e9d90f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_296d081239e9d90f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_296d081239e9d90f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_296d081239e9d90f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_296d081239e9d90f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_296d081239e9d90f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_296d081239e9d90f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_296d081239e9d90f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_296d081239e9d90f)]
    #[bench::space_run(args = (8usize), setup = setup_native_296d081239e9d90f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_296d081239e9d90f)]
    #[bench::alternating(args = (10usize), setup = setup_native_296d081239e9d90f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_296d081239e9d90f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_296d081239e9d90f)]
    fn native_296d081239e9d90f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_296d081239e9d90f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_296d081239e9d90f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_296D081239E9D90F,
        GROUP_NAME,
        "count_rust_x_php_script_w_296d081239e9d90f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_296d081239e9d90f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_296d081239e9d90f)]
    fn rust_296d081239e9d90f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_296d081239e9d90f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_296d081239e9d90f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_296D081239E9D90F,
        GROUP_NAME,
        "count_rust_x_php_script_w_296d081239e9d90f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_296d081239e9d90f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_296d081239e9d90f)]
    fn reference_296d081239e9d90f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_296d081239e9d90f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c8e158908591dd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C8E158908591DD2,
        GROUP_NAME,
        "count_pcre_a_z0_9_8c8e158908591dd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c8e158908591dd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c8e158908591dd2)]
    fn native_8c8e158908591dd2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c8e158908591dd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c8e158908591dd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C8E158908591DD2,
        GROUP_NAME,
        "count_rust_a_z0_9_8c8e158908591dd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c8e158908591dd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c8e158908591dd2)]
    fn rust_8c8e158908591dd2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c8e158908591dd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c8e158908591dd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C8E158908591DD2,
        GROUP_NAME,
        "count_rust_a_z0_9_8c8e158908591dd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c8e158908591dd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c8e158908591dd2)]
    fn reference_8c8e158908591dd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c8e158908591dd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9ab9fefd2672019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9AB9FEFD2672019,
        GROUP_NAME,
        "count_pcre_x_php_filename_w_b9ab9fefd2672019"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9ab9fefd2672019)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9ab9fefd2672019)]
    fn native_b9ab9fefd2672019(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9ab9fefd2672019"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9ab9fefd2672019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9AB9FEFD2672019,
        GROUP_NAME,
        "count_rust_x_php_filename_w_b9ab9fefd2672019"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9ab9fefd2672019)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9ab9fefd2672019)]
    fn rust_b9ab9fefd2672019(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9ab9fefd2672019"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9ab9fefd2672019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9AB9FEFD2672019,
        GROUP_NAME,
        "count_rust_x_php_filename_w_b9ab9fefd2672019"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9ab9fefd2672019)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9ab9fefd2672019)]
    fn reference_b9ab9fefd2672019(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9ab9fefd2672019"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc6fcc6de9d8b6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC6FCC6DE9D8B6D4,
        GROUP_NAME,
        "count_pcre_x_source_args_w_fc6fcc6de9d8b6d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc6fcc6de9d8b6d4)]
    fn native_fc6fcc6de9d8b6d4(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc6fcc6de9d8b6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc6fcc6de9d8b6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC6FCC6DE9D8B6D4,
        GROUP_NAME,
        "count_rust_x_source_args_w_fc6fcc6de9d8b6d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc6fcc6de9d8b6d4)]
    fn rust_fc6fcc6de9d8b6d4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc6fcc6de9d8b6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc6fcc6de9d8b6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC6FCC6DE9D8B6D4,
        GROUP_NAME,
        "count_rust_x_source_args_w_fc6fcc6de9d8b6d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc6fcc6de9d8b6d4)]
    fn reference_fc6fcc6de9d8b6d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc6fcc6de9d8b6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09ebd6784a9f2548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09EBD6784A9F2548,
        GROUP_NAME,
        "count_rust_https_app_stackery_io_09ebd6784a9f2548"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09ebd6784a9f2548)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09ebd6784a9f2548)]
    fn rust_09ebd6784a9f2548(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09ebd6784a9f2548"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09ebd6784a9f2548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09EBD6784A9F2548,
        GROUP_NAME,
        "count_rust_https_app_stackery_io_09ebd6784a9f2548"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09ebd6784a9f2548)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09ebd6784a9f2548)]
    fn reference_09ebd6784a9f2548(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09ebd6784a9f2548"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f9efbaa35ed8c12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F9EFBAA35ED8C12,
        GROUP_NAME,
        "count_rust_eval_s_unescape_atob_0f9efbaa35ed8c12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f9efbaa35ed8c12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f9efbaa35ed8c12)]
    fn rust_0f9efbaa35ed8c12(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f9efbaa35ed8c12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f9efbaa35ed8c12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F9EFBAA35ED8C12,
        GROUP_NAME,
        "count_rust_eval_s_unescape_atob_0f9efbaa35ed8c12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f9efbaa35ed8c12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f9efbaa35ed8c12)]
    fn reference_0f9efbaa35ed8c12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f9efbaa35ed8c12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b993d4c2782ba99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B993D4C2782BA99,
        GROUP_NAME,
        "count_rust_var_s_a_za_1b993d4c2782ba99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b993d4c2782ba99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b993d4c2782ba99)]
    fn rust_1b993d4c2782ba99(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b993d4c2782ba99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b993d4c2782ba99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B993D4C2782BA99,
        GROUP_NAME,
        "count_rust_var_s_a_za_1b993d4c2782ba99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b993d4c2782ba99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b993d4c2782ba99)]
    fn reference_1b993d4c2782ba99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b993d4c2782ba99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a6fca8ed06ed24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A6FCA8ED06ED24E,
        GROUP_NAME,
        "count_pcre_var_s_a_za_2a6fca8ed06ed24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a6fca8ed06ed24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a6fca8ed06ed24e)]
    fn native_2a6fca8ed06ed24e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a6fca8ed06ed24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a6fca8ed06ed24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A6FCA8ED06ED24E,
        GROUP_NAME,
        "count_rust_var_s_a_za_2a6fca8ed06ed24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a6fca8ed06ed24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a6fca8ed06ed24e)]
    fn rust_2a6fca8ed06ed24e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a6fca8ed06ed24e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a6fca8ed06ed24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A6FCA8ED06ED24E,
        GROUP_NAME,
        "count_rust_var_s_a_za_2a6fca8ed06ed24e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a6fca8ed06ed24e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a6fca8ed06ed24e)]
    fn reference_2a6fca8ed06ed24e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a6fca8ed06ed24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_557c6ef2df024b98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_557C6EF2DF024B98, GROUP_NAME, "count_rust_more_557c6ef2df024b98")]
    #[bench::empty(args = (0usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_557c6ef2df024b98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_557c6ef2df024b98)]
    fn rust_557c6ef2df024b98(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_557c6ef2df024b98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_557c6ef2df024b98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_557C6EF2DF024B98,
        GROUP_NAME,
        "count_rust_more_557c6ef2df024b98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_557c6ef2df024b98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_557c6ef2df024b98)]
    fn reference_557c6ef2df024b98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_557c6ef2df024b98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_536228fe064ebf1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_536228FE064EBF1C, GROUP_NAME, "count_pcre_w_w_536228fe064ebf1c")]
    #[bench::empty(args = (0usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_536228fe064ebf1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_536228fe064ebf1c)]
    fn native_536228fe064ebf1c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_536228fe064ebf1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_536228fe064ebf1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_536228FE064EBF1C, GROUP_NAME, "count_rust_w_w_536228fe064ebf1c")]
    #[bench::empty(args = (0usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_536228fe064ebf1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_536228fe064ebf1c)]
    fn rust_536228fe064ebf1c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_536228fe064ebf1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_536228fe064ebf1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_536228FE064EBF1C,
        GROUP_NAME,
        "count_rust_w_w_536228fe064ebf1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_536228fe064ebf1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_536228fe064ebf1c)]
    fn reference_536228fe064ebf1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_536228fe064ebf1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_256545fbfcd56c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_256545FBFCD56C8A,
        GROUP_NAME,
        "count_pcre_https_subdomain_w_stackexcha_256545fbfcd56c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_256545fbfcd56c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_256545fbfcd56c8a)]
    fn native_256545fbfcd56c8a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_256545fbfcd56c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_256545fbfcd56c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_256545FBFCD56C8A,
        GROUP_NAME,
        "count_rust_https_subdomain_w_stackexcha_256545fbfcd56c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_256545fbfcd56c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_256545fbfcd56c8a)]
    fn rust_256545fbfcd56c8a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_256545fbfcd56c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_256545fbfcd56c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_256545FBFCD56C8A,
        GROUP_NAME,
        "count_rust_https_subdomain_w_stackexcha_256545fbfcd56c8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_256545fbfcd56c8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_256545fbfcd56c8a)]
    fn reference_256545fbfcd56c8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_256545fbfcd56c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0df5fbffa2ca714b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DF5FBFFA2CA714B,
        GROUP_NAME,
        "count_pcre_https_subdomain_w_1_0df5fbffa2ca714b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0df5fbffa2ca714b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0df5fbffa2ca714b)]
    fn native_0df5fbffa2ca714b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0df5fbffa2ca714b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9d7fcb7c3aa4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9D7FCB7C3AA4767,
        GROUP_NAME,
        "count_rust_https_w_medium_com_c9d7fcb7c3aa4767"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9d7fcb7c3aa4767)]
    fn rust_c9d7fcb7c3aa4767(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9d7fcb7c3aa4767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9d7fcb7c3aa4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9D7FCB7C3AA4767,
        GROUP_NAME,
        "count_rust_https_w_medium_com_c9d7fcb7c3aa4767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9d7fcb7c3aa4767)]
    fn reference_c9d7fcb7c3aa4767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9d7fcb7c3aa4767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ee0ee0babad2538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EE0EE0BABAD2538,
        GROUP_NAME,
        "count_rust_https_w_zoom_us_1ee0ee0babad2538"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ee0ee0babad2538)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ee0ee0babad2538)]
    fn rust_1ee0ee0babad2538(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ee0ee0babad2538"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ee0ee0babad2538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EE0EE0BABAD2538,
        GROUP_NAME,
        "count_rust_https_w_zoom_us_1ee0ee0babad2538"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ee0ee0babad2538)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ee0ee0babad2538)]
    fn reference_1ee0ee0babad2538(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ee0ee0babad2538"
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
                criterion::BenchmarkId::new(NATIVE_7C3822D40E21C68A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c3822d40e21c68a(regime);
                    bencher.iter(|| native_7c3822d40e21c68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C3822D40E21C68A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c3822d40e21c68a(regime);
                    bencher.iter(|| rust_7c3822d40e21c68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C3822D40E21C68A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c3822d40e21c68a(regime);
                    bencher.iter(|| reference_7c3822d40e21c68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_034EF36BB8D59ACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_034ef36bb8d59acf(regime);
                    bencher.iter(|| rust_034ef36bb8d59acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_034EF36BB8D59ACF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_034ef36bb8d59acf(regime);
                    bencher.iter(|| reference_034ef36bb8d59acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B274AFEEC1AF3E5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b274afeec1af3e5a(regime);
                    bencher.iter(|| rust_b274afeec1af3e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B274AFEEC1AF3E5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b274afeec1af3e5a(regime);
                    bencher.iter(|| reference_b274afeec1af3e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22D1F0EE131F846F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22d1f0ee131f846f(regime);
                    bencher.iter(|| native_22d1f0ee131f846f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22D1F0EE131F846F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22d1f0ee131f846f(regime);
                    bencher.iter(|| rust_22d1f0ee131f846f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22D1F0EE131F846F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22d1f0ee131f846f(regime);
                    bencher.iter(|| reference_22d1f0ee131f846f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1A22B80DC576B72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1a22b80dc576b72(regime);
                    bencher.iter(|| native_a1a22b80dc576b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1A22B80DC576B72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1a22b80dc576b72(regime);
                    bencher.iter(|| rust_a1a22b80dc576b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1A22B80DC576B72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1a22b80dc576b72(regime);
                    bencher.iter(|| reference_a1a22b80dc576b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F3E2CDB6B687200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f3e2cdb6b687200(regime);
                    bencher.iter(|| rust_5f3e2cdb6b687200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F3E2CDB6B687200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f3e2cdb6b687200(regime);
                    bencher.iter(|| reference_5f3e2cdb6b687200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B3A79ECB707CAB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b3a79ecb707cab2(regime);
                    bencher.iter(|| native_9b3a79ecb707cab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B3A79ECB707CAB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b3a79ecb707cab2(regime);
                    bencher.iter(|| rust_9b3a79ecb707cab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B3A79ECB707CAB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b3a79ecb707cab2(regime);
                    bencher.iter(|| reference_9b3a79ecb707cab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4DD21B865F3A83A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4dd21b865f3a83a(regime);
                    bencher.iter(|| native_e4dd21b865f3a83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4DD21B865F3A83A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4dd21b865f3a83a(regime);
                    bencher.iter(|| rust_e4dd21b865f3a83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4DD21B865F3A83A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4dd21b865f3a83a(regime);
                    bencher.iter(|| reference_e4dd21b865f3a83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1B1E53E22DC40E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1b1e53e22dc40e2(regime);
                    bencher.iter(|| rust_d1b1e53e22dc40e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1B1E53E22DC40E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1b1e53e22dc40e2(regime);
                    bencher.iter(|| reference_d1b1e53e22dc40e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C688E4C2AA76C80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c688e4c2aa76c80(regime);
                    bencher.iter(|| rust_3c688e4c2aa76c80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C688E4C2AA76C80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c688e4c2aa76c80(regime);
                    bencher.iter(|| reference_3c688e4c2aa76c80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF1ED4399A32DFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df1ed4399a32dffa(regime);
                    bencher.iter(|| native_df1ed4399a32dffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF1ED4399A32DFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df1ed4399a32dffa(regime);
                    bencher.iter(|| rust_df1ed4399a32dffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF1ED4399A32DFFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df1ed4399a32dffa(regime);
                    bencher.iter(|| reference_df1ed4399a32dffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C589D5026FF430D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c589d5026ff430d(regime);
                    bencher.iter(|| rust_3c589d5026ff430d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C589D5026FF430D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c589d5026ff430d(regime);
                    bencher.iter(|| reference_3c589d5026ff430d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_950BD48B4C99159D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_950bd48b4c99159d(regime);
                    bencher.iter(|| rust_950bd48b4c99159d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_950BD48B4C99159D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_950bd48b4c99159d(regime);
                    bencher.iter(|| reference_950bd48b4c99159d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEA84E5F5DFD6B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cea84e5f5dfd6b8d(regime);
                    bencher.iter(|| rust_cea84e5f5dfd6b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEA84E5F5DFD6B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cea84e5f5dfd6b8d(regime);
                    bencher.iter(|| reference_cea84e5f5dfd6b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8D2B6CAF9A0CFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8d2b6caf9a0cfc7(regime);
                    bencher.iter(|| native_c8d2b6caf9a0cfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8D2B6CAF9A0CFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8d2b6caf9a0cfc7(regime);
                    bencher.iter(|| rust_c8d2b6caf9a0cfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8D2B6CAF9A0CFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8d2b6caf9a0cfc7(regime);
                    bencher.iter(|| reference_c8d2b6caf9a0cfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_431FC3973A5AE707.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_431fc3973a5ae707(regime);
                    bencher.iter(|| rust_431fc3973a5ae707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_431FC3973A5AE707.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_431fc3973a5ae707(regime);
                    bencher.iter(|| reference_431fc3973a5ae707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7909E85CA8BD2D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7909e85ca8bd2d6(regime);
                    bencher.iter(|| rust_d7909e85ca8bd2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7909E85CA8BD2D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7909e85ca8bd2d6(regime);
                    bencher.iter(|| reference_d7909e85ca8bd2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E867770A749045B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e867770a749045b(regime);
                    bencher.iter(|| native_5e867770a749045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E867770A749045B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e867770a749045b(regime);
                    bencher.iter(|| rust_5e867770a749045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E867770A749045B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e867770a749045b(regime);
                    bencher.iter(|| reference_5e867770a749045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_296D081239E9D90F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_296d081239e9d90f(regime);
                    bencher.iter(|| native_296d081239e9d90f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_296D081239E9D90F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_296d081239e9d90f(regime);
                    bencher.iter(|| rust_296d081239e9d90f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_296D081239E9D90F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_296d081239e9d90f(regime);
                    bencher.iter(|| reference_296d081239e9d90f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C8E158908591DD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c8e158908591dd2(regime);
                    bencher.iter(|| native_8c8e158908591dd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C8E158908591DD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c8e158908591dd2(regime);
                    bencher.iter(|| rust_8c8e158908591dd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C8E158908591DD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c8e158908591dd2(regime);
                    bencher.iter(|| reference_8c8e158908591dd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9AB9FEFD2672019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9ab9fefd2672019(regime);
                    bencher.iter(|| native_b9ab9fefd2672019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9AB9FEFD2672019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9ab9fefd2672019(regime);
                    bencher.iter(|| rust_b9ab9fefd2672019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9AB9FEFD2672019.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9ab9fefd2672019(regime);
                    bencher.iter(|| reference_b9ab9fefd2672019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC6FCC6DE9D8B6D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc6fcc6de9d8b6d4(regime);
                    bencher.iter(|| native_fc6fcc6de9d8b6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC6FCC6DE9D8B6D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc6fcc6de9d8b6d4(regime);
                    bencher.iter(|| rust_fc6fcc6de9d8b6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC6FCC6DE9D8B6D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc6fcc6de9d8b6d4(regime);
                    bencher.iter(|| reference_fc6fcc6de9d8b6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09EBD6784A9F2548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09ebd6784a9f2548(regime);
                    bencher.iter(|| rust_09ebd6784a9f2548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09EBD6784A9F2548.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09ebd6784a9f2548(regime);
                    bencher.iter(|| reference_09ebd6784a9f2548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F9EFBAA35ED8C12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f9efbaa35ed8c12(regime);
                    bencher.iter(|| rust_0f9efbaa35ed8c12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F9EFBAA35ED8C12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f9efbaa35ed8c12(regime);
                    bencher.iter(|| reference_0f9efbaa35ed8c12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B993D4C2782BA99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b993d4c2782ba99(regime);
                    bencher.iter(|| rust_1b993d4c2782ba99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B993D4C2782BA99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b993d4c2782ba99(regime);
                    bencher.iter(|| reference_1b993d4c2782ba99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A6FCA8ED06ED24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a6fca8ed06ed24e(regime);
                    bencher.iter(|| native_2a6fca8ed06ed24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A6FCA8ED06ED24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a6fca8ed06ed24e(regime);
                    bencher.iter(|| rust_2a6fca8ed06ed24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A6FCA8ED06ED24E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a6fca8ed06ed24e(regime);
                    bencher.iter(|| reference_2a6fca8ed06ed24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_557C6EF2DF024B98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_557c6ef2df024b98(regime);
                    bencher.iter(|| rust_557c6ef2df024b98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_557C6EF2DF024B98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_557c6ef2df024b98(regime);
                    bencher.iter(|| reference_557c6ef2df024b98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_536228FE064EBF1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_536228fe064ebf1c(regime);
                    bencher.iter(|| native_536228fe064ebf1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_536228FE064EBF1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_536228fe064ebf1c(regime);
                    bencher.iter(|| rust_536228fe064ebf1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_536228FE064EBF1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_536228fe064ebf1c(regime);
                    bencher.iter(|| reference_536228fe064ebf1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_256545FBFCD56C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_256545fbfcd56c8a(regime);
                    bencher.iter(|| native_256545fbfcd56c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_256545FBFCD56C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_256545fbfcd56c8a(regime);
                    bencher.iter(|| rust_256545fbfcd56c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_256545FBFCD56C8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_256545fbfcd56c8a(regime);
                    bencher.iter(|| reference_256545fbfcd56c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DF5FBFFA2CA714B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0df5fbffa2ca714b(regime);
                    bencher.iter(|| native_0df5fbffa2ca714b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9D7FCB7C3AA4767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9d7fcb7c3aa4767(regime);
                    bencher.iter(|| rust_c9d7fcb7c3aa4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9D7FCB7C3AA4767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9d7fcb7c3aa4767(regime);
                    bencher.iter(|| reference_c9d7fcb7c3aa4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EE0EE0BABAD2538.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ee0ee0babad2538(regime);
                    bencher.iter(|| rust_1ee0ee0babad2538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EE0EE0BABAD2538.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ee0ee0babad2538(regime);
                    bencher.iter(|| reference_1ee0ee0babad2538(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7C3822D40E21C68A , RUST_7C3822D40E21C68A , REFERENCE_7C3822D40E21C68A , RUST_034EF36BB8D59ACF , REFERENCE_034EF36BB8D59ACF , RUST_B274AFEEC1AF3E5A , REFERENCE_B274AFEEC1AF3E5A , NATIVE_22D1F0EE131F846F , RUST_22D1F0EE131F846F , REFERENCE_22D1F0EE131F846F , NATIVE_A1A22B80DC576B72 , RUST_A1A22B80DC576B72 , REFERENCE_A1A22B80DC576B72 , RUST_5F3E2CDB6B687200 , REFERENCE_5F3E2CDB6B687200 , NATIVE_9B3A79ECB707CAB2 , RUST_9B3A79ECB707CAB2 , REFERENCE_9B3A79ECB707CAB2 , NATIVE_E4DD21B865F3A83A , RUST_E4DD21B865F3A83A , REFERENCE_E4DD21B865F3A83A , RUST_D1B1E53E22DC40E2 , REFERENCE_D1B1E53E22DC40E2 , RUST_3C688E4C2AA76C80 , REFERENCE_3C688E4C2AA76C80 , NATIVE_DF1ED4399A32DFFA , RUST_DF1ED4399A32DFFA , REFERENCE_DF1ED4399A32DFFA , RUST_3C589D5026FF430D , REFERENCE_3C589D5026FF430D , RUST_950BD48B4C99159D , REFERENCE_950BD48B4C99159D , RUST_CEA84E5F5DFD6B8D , REFERENCE_CEA84E5F5DFD6B8D , NATIVE_C8D2B6CAF9A0CFC7 , RUST_C8D2B6CAF9A0CFC7 , REFERENCE_C8D2B6CAF9A0CFC7 , RUST_431FC3973A5AE707 , REFERENCE_431FC3973A5AE707 , RUST_D7909E85CA8BD2D6 , REFERENCE_D7909E85CA8BD2D6 , NATIVE_5E867770A749045B , RUST_5E867770A749045B , REFERENCE_5E867770A749045B , NATIVE_296D081239E9D90F , RUST_296D081239E9D90F , REFERENCE_296D081239E9D90F , NATIVE_8C8E158908591DD2 , RUST_8C8E158908591DD2 , REFERENCE_8C8E158908591DD2 , NATIVE_B9AB9FEFD2672019 , RUST_B9AB9FEFD2672019 , REFERENCE_B9AB9FEFD2672019 , NATIVE_FC6FCC6DE9D8B6D4 , RUST_FC6FCC6DE9D8B6D4 , REFERENCE_FC6FCC6DE9D8B6D4 , RUST_09EBD6784A9F2548 , REFERENCE_09EBD6784A9F2548 , RUST_0F9EFBAA35ED8C12 , REFERENCE_0F9EFBAA35ED8C12 , RUST_1B993D4C2782BA99 , REFERENCE_1B993D4C2782BA99 , NATIVE_2A6FCA8ED06ED24E , RUST_2A6FCA8ED06ED24E , REFERENCE_2A6FCA8ED06ED24E , RUST_557C6EF2DF024B98 , REFERENCE_557C6EF2DF024B98 , NATIVE_536228FE064EBF1C , RUST_536228FE064EBF1C , REFERENCE_536228FE064EBF1C , NATIVE_256545FBFCD56C8A , RUST_256545FBFCD56C8A , REFERENCE_256545FBFCD56C8A , NATIVE_0DF5FBFFA2CA714B , RUST_C9D7FCB7C3AA4767 , REFERENCE_C9D7FCB7C3AA4767 , RUST_1EE0EE0BABAD2538 , REFERENCE_1EE0EE0BABAD2538] , } , } ,);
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
