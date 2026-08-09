//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_036";
regexity::regex!(
    Native0,
    "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}.hta\"",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}.hta\"",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}mshta.exe\"",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}mshta.exe\"",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}Build/.{0,200} (TOLINO_BROWSER)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}Build/.{0,200} (TOLINO_BROWSER)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "https?://(?:app\\.)?(?:blogcast\\.host/embed/)(?<video_id>\\d{1,9})",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "https?://(?:app\\.)?(?:blogcast\\.host/embed/)(?<video_id>\\d{1,9})",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "https?://github.com/(.+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "https?://github.com/(.+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "<a\\s([^>]*target\\s*=[^>]*)>", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "<a\\s([^>]*target\\s*=[^>]*)>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "eloquent.([a-zA-Z]+)\\: ", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "eloquent.([a-zA-Z]+)\\: ", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Revision:\\s(\\d+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Revision:\\s(\\d+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ";.(\\d+).rows;.(\\d+).columns", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ";.(\\d+).rows;.(\\d+).columns", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "rows.(\\d+);.columns.(\\d+);", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "rows.(\\d+);.columns.(\\d+);", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\]\\s([a-z\\:\\s]*)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\]\\s([a-z\\:\\s]*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\/\\*\\*PATH\\s(.*)\\sENDPATH", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\/\\*\\*PATH\\s(.*)\\sENDPATH", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\#usda\\W[0-9]+.[0-9]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\#usda\\W[0-9]+.[0-9]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Mac OS X\\s.{1,50}\\s(\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Mac OS X\\s.{1,50}\\s(\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "String\\[\\]\\s\\w{1,10}=\\{\\\"\\/bin\\/sh\\\",\\\"-c\\\",\\w{1,10}\\+\\\"\\s2>&1\\\"\\};",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "String\\[\\]\\s\\w{1,10}=\\{\\\"\\/bin\\/sh\\\",\\\"-c\\\",\\w{1,10}\\+\\\"\\s2>&1\\\"\\};",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "for\\s\\d{1,2}♨\\s[a-z]", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "for\\s\\d{1,2}♨\\s[a-z]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "<blockquote\\s[^>]*?wp-embedded-content",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "<blockquote\\s[^>]*?wp-embedded-content",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(str",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(str",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(base64_decode",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(base64_decode",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\"\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\"\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(@",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(@",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\('",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\('",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\"",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\"",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "SymbianOS/9\\.\\d.{0,200} Samsung[/\\-]([A-Za-z0-9 \\-]+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "SymbianOS/9\\.\\d.{0,200} Samsung[/\\-]([A-Za-z0-9 \\-]+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "';\\n\\$\\w\\s?=\\s?'", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "';\\n\\$\\w\\s?=\\s?'", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "';\\x0d\\n\\$\\w\\s?=\\s?'", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "';\\x0d\\n\\$\\w\\s?=\\s?'", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "twitter.com/([a-zA-Z0-9]+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "twitter.com/([a-zA-Z0-9]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "sourceforge.net/(\\S+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "sourceforge.net/(\\S+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "github.com/([^/]+)/([^/]+)/tree/([^/]+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "github.com/([^/]+)/([^/]+)/tree/([^/]+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "github.com/(?<user>[\\w-]+)/(?<repo>[\\w-]+)/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "github.com/(?<user>[\\w-]+)/(?<repo>[\\w-]+)/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4459usize,
        id: "cf183d2b3e43efb2",
        pattern: "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}.hta\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_CVE_2017_8759.yar",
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
        index: 4460usize,
        id: "e5ee4330847f7928",
        pattern: "<soap:address location=\"http[s]?:\\/\\/[^\"]{8,140}mshta.exe\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_CVE_2017_8759.yar",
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
        index: 4157usize,
        id: "c431e08c8dd260ca",
        pattern: "; {0,2}Build/.{0,200} (TOLINO_BROWSER)",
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
        index: 13413usize,
        id: "f4aadb002751d8a0",
        pattern: "https?://(?:app\\.)?(?:blogcast\\.host/embed/)(?<video_id>\\d{1,9})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/blogcast_tag.rb",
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
        index: 13432usize,
        id: "02c926482a5eaa88",
        pattern: "https?://github.com/(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/plugins/discourse-github/app/models/github_repo.rb",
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
        index: 4360usize,
        id: "94a06a0732587949",
        pattern: "<a\\s([^>]*target\\s*=[^>]*)>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 13227usize,
        id: "bce308126374fa00",
        pattern: "eloquent.([a-zA-Z]+)\\: ",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Eloquent/ModelInspector.php",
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
        index: 5122usize,
        id: "9a4ac714920063c9",
        pattern: "Revision:\\s(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 4190usize,
        id: "96848db87846bca7",
        pattern: ";.(\\d+).rows;.(\\d+).columns",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Terminal.php",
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
        index: 13708usize,
        id: "ba36ca6b1bc32d75",
        pattern: "rows.(\\d+);.columns.(\\d+);",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Terminal.php",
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
        index: 7561usize,
        id: "500a31ac7bf0ae21",
        pattern: "\\]\\s([a-z\\:\\s]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Console/Command/StatisticsShell.php",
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
        index: 6859usize,
        id: "56f09f2c67f9d9a6",
        pattern: "\\/\\*\\*PATH\\s(.*)\\sENDPATH",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Concerns/ResolvesDumpSource.php",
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
        index: 6241usize,
        id: "29df5559a162ab89",
        pattern: "\\#usda\\W[0-9]+.[0-9]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 4962usize,
        id: "27dcb8954ddd7096",
        pattern: "Mac OS X\\s.{1,50}\\s(\\d+).(\\d+).(\\d+)",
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
        index: 5175usize,
        id: "178608bd386ff778",
        pattern: "String\\[\\]\\s\\w{1,10}=\\{\\\"\\/bin\\/sh\\\",\\\"-c\\\",\\w{1,10}\\+\\\"\\s2>&1\\\"\\};",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cn_brickstorm_sep25.yar",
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
        index: 13296usize,
        id: "639428e95f9580be",
        pattern: "for\\s\\d{1,2}♨\\s[a-z]",
        engine: "Oniguruma",
        url: "https://github.com/simnalamburt/rust-pragmatic-segmenter/blob/2cb44568026a143895c3c8fca2aabfb46ee8c64c/src/list_item_replacer.rs#L98",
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
        index: 4372usize,
        id: "014be53c0bd211fa",
        pattern: "<blockquote\\s[^>]*?wp-embedded-content",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/embed.php",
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
        index: 6282usize,
        id: "06e58f0b83c0e306",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(str",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6280usize,
        id: "2726c0ccd31d7910",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6279usize,
        id: "2726cdccd31d8f27",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6281usize,
        id: "3b01100ac7f4770f",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(base64_decode",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 285usize,
        id: "602974332634f6e7",
        pattern: "\"\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6278usize,
        id: "6b331dcddbffaa2d",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(@",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6277usize,
        id: "6b3376cddc004168",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\('",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6276usize,
        id: "6b337bcddc0049e7",
        pattern: "\\$[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff\\[\\]'\"]{0,20}\\s{0,20}\\(\"",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5181usize,
        id: "5b5de18b357e2c7b",
        pattern: "SymbianOS/9\\.\\d.{0,200} Samsung[/\\-]([A-Za-z0-9 \\-]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 477usize,
        id: "9295221342ad0836",
        pattern: "';\\n\\$\\w\\s?=\\s?'",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 478usize,
        id: "d4f67f10ffbe8aee",
        pattern: "';\\x0d\\n\\$\\w\\s?=\\s?'",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13828usize,
        id: "42eec328914ef3e0",
        pattern: "twitter.com/([a-zA-Z0-9]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/tasks/typepad.thor",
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
        index: 13748usize,
        id: "f4d30aab7006bcfc",
        pattern: "sourceforge.net/(\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 13330usize,
        id: "ab8ee4cc7f70d4a8",
        pattern: "github.com/([^/]+)/([^/]+)/tree/([^/]+)",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/request.rs#L39",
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
        index: 13329usize,
        id: "44d9ce0e906df0b7",
        pattern: "github.com/(?<user>[\\w-]+)/(?<repo>[\\w-]+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formulary.rb",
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
    fn setup_rust_cf183d2b3e43efb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF183D2B3E43EFB2,
        GROUP_NAME,
        "count_rust_soap_address_location_http_cf183d2b3e43efb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf183d2b3e43efb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf183d2b3e43efb2)]
    fn rust_cf183d2b3e43efb2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf183d2b3e43efb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf183d2b3e43efb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF183D2B3E43EFB2,
        GROUP_NAME,
        "count_rust_soap_address_location_http_cf183d2b3e43efb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf183d2b3e43efb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf183d2b3e43efb2)]
    fn reference_cf183d2b3e43efb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf183d2b3e43efb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5ee4330847f7928(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5EE4330847F7928,
        GROUP_NAME,
        "count_rust_soap_address_location_http_e5ee4330847f7928"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5ee4330847f7928)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5ee4330847f7928)]
    fn rust_e5ee4330847f7928(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5ee4330847f7928"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5ee4330847f7928(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5EE4330847F7928,
        GROUP_NAME,
        "count_rust_soap_address_location_http_e5ee4330847f7928"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5ee4330847f7928)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5ee4330847f7928)]
    fn reference_e5ee4330847f7928(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5ee4330847f7928"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c431e08c8dd260ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C431E08C8DD260CA,
        GROUP_NAME,
        "count_rust_0_2_build_0_c431e08c8dd260ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c431e08c8dd260ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c431e08c8dd260ca)]
    fn rust_c431e08c8dd260ca(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c431e08c8dd260ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c431e08c8dd260ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C431E08C8DD260CA,
        GROUP_NAME,
        "count_rust_0_2_build_0_c431e08c8dd260ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c431e08c8dd260ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c431e08c8dd260ca)]
    fn reference_c431e08c8dd260ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c431e08c8dd260ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4aadb002751d8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4AADB002751D8A0,
        GROUP_NAME,
        "count_pcre_https_app_blogcast_host_f4aadb002751d8a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4aadb002751d8a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4aadb002751d8a0)]
    fn native_f4aadb002751d8a0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4aadb002751d8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4aadb002751d8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4AADB002751D8A0,
        GROUP_NAME,
        "count_rust_https_app_blogcast_host_f4aadb002751d8a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4aadb002751d8a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4aadb002751d8a0)]
    fn rust_f4aadb002751d8a0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4aadb002751d8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4aadb002751d8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4AADB002751D8A0,
        GROUP_NAME,
        "count_rust_https_app_blogcast_host_f4aadb002751d8a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4aadb002751d8a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4aadb002751d8a0)]
    fn reference_f4aadb002751d8a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4aadb002751d8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c926482a5eaa88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C926482A5EAA88,
        GROUP_NAME,
        "count_rust_https_github_com_02c926482a5eaa88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c926482a5eaa88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c926482a5eaa88)]
    fn rust_02c926482a5eaa88(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c926482a5eaa88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c926482a5eaa88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C926482A5EAA88,
        GROUP_NAME,
        "count_rust_https_github_com_02c926482a5eaa88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c926482a5eaa88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c926482a5eaa88)]
    fn reference_02c926482a5eaa88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c926482a5eaa88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94a06a0732587949(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94A06A0732587949,
        GROUP_NAME,
        "count_rust_a_s_target_s_94a06a0732587949"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94a06a0732587949)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94a06a0732587949)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94a06a0732587949)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94a06a0732587949)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94a06a0732587949)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94a06a0732587949)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94a06a0732587949)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94a06a0732587949)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94a06a0732587949)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94a06a0732587949)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94a06a0732587949)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94a06a0732587949)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94a06a0732587949)]
    fn rust_94a06a0732587949(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94a06a0732587949"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94a06a0732587949(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94A06A0732587949,
        GROUP_NAME,
        "count_rust_a_s_target_s_94a06a0732587949"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94a06a0732587949)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94a06a0732587949)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94a06a0732587949)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94a06a0732587949)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94a06a0732587949)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94a06a0732587949)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94a06a0732587949)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94a06a0732587949)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94a06a0732587949)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94a06a0732587949)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94a06a0732587949)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94a06a0732587949)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94a06a0732587949)]
    fn reference_94a06a0732587949(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94a06a0732587949"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bce308126374fa00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCE308126374FA00,
        GROUP_NAME,
        "count_rust_eloquent_a_za_z_bce308126374fa00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bce308126374fa00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bce308126374fa00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bce308126374fa00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bce308126374fa00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bce308126374fa00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bce308126374fa00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bce308126374fa00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bce308126374fa00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bce308126374fa00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bce308126374fa00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bce308126374fa00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bce308126374fa00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bce308126374fa00)]
    fn rust_bce308126374fa00(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bce308126374fa00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bce308126374fa00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCE308126374FA00,
        GROUP_NAME,
        "count_rust_eloquent_a_za_z_bce308126374fa00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bce308126374fa00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bce308126374fa00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bce308126374fa00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bce308126374fa00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bce308126374fa00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bce308126374fa00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bce308126374fa00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bce308126374fa00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bce308126374fa00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bce308126374fa00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bce308126374fa00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bce308126374fa00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bce308126374fa00)]
    fn reference_bce308126374fa00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bce308126374fa00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a4ac714920063c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A4AC714920063C9,
        GROUP_NAME,
        "count_pcre_revision_s_d_9a4ac714920063c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a4ac714920063c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a4ac714920063c9)]
    fn native_9a4ac714920063c9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a4ac714920063c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a4ac714920063c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A4AC714920063C9,
        GROUP_NAME,
        "count_rust_revision_s_d_9a4ac714920063c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a4ac714920063c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a4ac714920063c9)]
    fn rust_9a4ac714920063c9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a4ac714920063c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a4ac714920063c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A4AC714920063C9,
        GROUP_NAME,
        "count_rust_revision_s_d_9a4ac714920063c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a4ac714920063c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a4ac714920063c9)]
    fn reference_9a4ac714920063c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a4ac714920063c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96848db87846bca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96848DB87846BCA7,
        GROUP_NAME,
        "count_pcre_d_rows_d_columns_96848db87846bca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96848db87846bca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96848db87846bca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96848db87846bca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96848db87846bca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96848db87846bca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96848db87846bca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96848db87846bca7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96848db87846bca7)]
    #[bench::space_run(args = (8usize), setup = setup_native_96848db87846bca7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96848db87846bca7)]
    #[bench::alternating(args = (10usize), setup = setup_native_96848db87846bca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96848db87846bca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96848db87846bca7)]
    fn native_96848db87846bca7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96848db87846bca7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96848db87846bca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96848DB87846BCA7,
        GROUP_NAME,
        "count_rust_d_rows_d_columns_96848db87846bca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96848db87846bca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96848db87846bca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96848db87846bca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96848db87846bca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96848db87846bca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96848db87846bca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96848db87846bca7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96848db87846bca7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96848db87846bca7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96848db87846bca7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96848db87846bca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96848db87846bca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96848db87846bca7)]
    fn rust_96848db87846bca7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96848db87846bca7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96848db87846bca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96848DB87846BCA7,
        GROUP_NAME,
        "count_rust_d_rows_d_columns_96848db87846bca7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96848db87846bca7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96848db87846bca7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96848db87846bca7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96848db87846bca7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96848db87846bca7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96848db87846bca7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96848db87846bca7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96848db87846bca7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96848db87846bca7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96848db87846bca7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96848db87846bca7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96848db87846bca7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96848db87846bca7)]
    fn reference_96848db87846bca7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96848db87846bca7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba36ca6b1bc32d75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA36CA6B1BC32D75,
        GROUP_NAME,
        "count_pcre_rows_d_columns_d_ba36ca6b1bc32d75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba36ca6b1bc32d75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba36ca6b1bc32d75)]
    fn native_ba36ca6b1bc32d75(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba36ca6b1bc32d75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba36ca6b1bc32d75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA36CA6B1BC32D75,
        GROUP_NAME,
        "count_rust_rows_d_columns_d_ba36ca6b1bc32d75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba36ca6b1bc32d75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba36ca6b1bc32d75)]
    fn rust_ba36ca6b1bc32d75(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba36ca6b1bc32d75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba36ca6b1bc32d75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA36CA6B1BC32D75,
        GROUP_NAME,
        "count_rust_rows_d_columns_d_ba36ca6b1bc32d75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba36ca6b1bc32d75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba36ca6b1bc32d75)]
    fn reference_ba36ca6b1bc32d75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba36ca6b1bc32d75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_500a31ac7bf0ae21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_500A31AC7BF0AE21,
        GROUP_NAME,
        "count_pcre_s_a_z_s_500a31ac7bf0ae21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::space_run(args = (8usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::alternating(args = (10usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_500a31ac7bf0ae21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_500a31ac7bf0ae21)]
    fn native_500a31ac7bf0ae21(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_500a31ac7bf0ae21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_500a31ac7bf0ae21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_500A31AC7BF0AE21,
        GROUP_NAME,
        "count_rust_s_a_z_s_500a31ac7bf0ae21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_500a31ac7bf0ae21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_500a31ac7bf0ae21)]
    fn rust_500a31ac7bf0ae21(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_500a31ac7bf0ae21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_500a31ac7bf0ae21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_500A31AC7BF0AE21,
        GROUP_NAME,
        "count_rust_s_a_z_s_500a31ac7bf0ae21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_500a31ac7bf0ae21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_500a31ac7bf0ae21)]
    fn reference_500a31ac7bf0ae21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_500a31ac7bf0ae21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56f09f2c67f9d9a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56F09F2C67F9D9A6,
        GROUP_NAME,
        "count_rust_path_s_sendpath_56f09f2c67f9d9a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56f09f2c67f9d9a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56f09f2c67f9d9a6)]
    fn rust_56f09f2c67f9d9a6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56f09f2c67f9d9a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56f09f2c67f9d9a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56F09F2C67F9D9A6,
        GROUP_NAME,
        "count_rust_path_s_sendpath_56f09f2c67f9d9a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56f09f2c67f9d9a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56f09f2c67f9d9a6)]
    fn reference_56f09f2c67f9d9a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56f09f2c67f9d9a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29df5559a162ab89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29DF5559A162AB89,
        GROUP_NAME,
        "count_rust_usda_w_0_9_29df5559a162ab89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29df5559a162ab89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29df5559a162ab89)]
    fn rust_29df5559a162ab89(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29df5559a162ab89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29df5559a162ab89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29DF5559A162AB89,
        GROUP_NAME,
        "count_rust_usda_w_0_9_29df5559a162ab89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29df5559a162ab89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29df5559a162ab89)]
    fn reference_29df5559a162ab89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29df5559a162ab89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27dcb8954ddd7096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27DCB8954DDD7096,
        GROUP_NAME,
        "count_pcre_mac_os_x_s_27dcb8954ddd7096"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::space_run(args = (8usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::alternating(args = (10usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27dcb8954ddd7096)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27dcb8954ddd7096)]
    fn native_27dcb8954ddd7096(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27dcb8954ddd7096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27dcb8954ddd7096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27DCB8954DDD7096,
        GROUP_NAME,
        "count_rust_mac_os_x_s_27dcb8954ddd7096"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27dcb8954ddd7096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27dcb8954ddd7096)]
    fn rust_27dcb8954ddd7096(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27dcb8954ddd7096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27dcb8954ddd7096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27DCB8954DDD7096,
        GROUP_NAME,
        "count_rust_mac_os_x_s_27dcb8954ddd7096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27dcb8954ddd7096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27dcb8954ddd7096)]
    fn reference_27dcb8954ddd7096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27dcb8954ddd7096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_178608bd386ff778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_178608BD386FF778,
        GROUP_NAME,
        "count_rust_string_s_w_1_178608bd386ff778"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_178608bd386ff778)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_178608bd386ff778)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_178608bd386ff778)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_178608bd386ff778)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_178608bd386ff778)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_178608bd386ff778)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_178608bd386ff778)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_178608bd386ff778)]
    #[bench::space_run(args = (8usize), setup = setup_rust_178608bd386ff778)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_178608bd386ff778)]
    #[bench::alternating(args = (10usize), setup = setup_rust_178608bd386ff778)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_178608bd386ff778)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_178608bd386ff778)]
    fn rust_178608bd386ff778(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_178608bd386ff778"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_178608bd386ff778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_178608BD386FF778,
        GROUP_NAME,
        "count_rust_string_s_w_1_178608bd386ff778"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_178608bd386ff778)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_178608bd386ff778)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_178608bd386ff778)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_178608bd386ff778)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_178608bd386ff778)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_178608bd386ff778)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_178608bd386ff778)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_178608bd386ff778)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_178608bd386ff778)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_178608bd386ff778)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_178608bd386ff778)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_178608bd386ff778)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_178608bd386ff778)]
    fn reference_178608bd386ff778(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_178608bd386ff778"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_639428e95f9580be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_639428E95F9580BE,
        GROUP_NAME,
        "count_rust_for_s_d_1_639428e95f9580be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_639428e95f9580be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_639428e95f9580be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_639428e95f9580be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_639428e95f9580be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_639428e95f9580be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_639428e95f9580be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_639428e95f9580be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_639428e95f9580be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_639428e95f9580be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_639428e95f9580be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_639428e95f9580be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_639428e95f9580be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_639428e95f9580be)]
    fn rust_639428e95f9580be(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_639428e95f9580be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_639428e95f9580be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_639428E95F9580BE,
        GROUP_NAME,
        "count_rust_for_s_d_1_639428e95f9580be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_639428e95f9580be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_639428e95f9580be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_639428e95f9580be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_639428e95f9580be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_639428e95f9580be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_639428e95f9580be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_639428e95f9580be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_639428e95f9580be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_639428e95f9580be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_639428e95f9580be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_639428e95f9580be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_639428e95f9580be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_639428e95f9580be)]
    fn reference_639428e95f9580be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_639428e95f9580be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_014be53c0bd211fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_014BE53C0BD211FA,
        GROUP_NAME,
        "count_rust_blockquote_s_wp_embedded_014be53c0bd211fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_014be53c0bd211fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_014be53c0bd211fa)]
    fn rust_014be53c0bd211fa(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_014be53c0bd211fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_014be53c0bd211fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_014BE53C0BD211FA,
        GROUP_NAME,
        "count_rust_blockquote_s_wp_embedded_014be53c0bd211fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_014be53c0bd211fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_014be53c0bd211fa)]
    fn reference_014be53c0bd211fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_014be53c0bd211fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06e58f0b83c0e306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06E58F0B83C0E306,
        GROUP_NAME,
        "count_rust_a_za_z_x80_06e58f0b83c0e306"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06e58f0b83c0e306)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06e58f0b83c0e306)]
    fn rust_06e58f0b83c0e306(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06e58f0b83c0e306"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06e58f0b83c0e306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06E58F0B83C0E306,
        GROUP_NAME,
        "count_rust_a_za_z_x80_06e58f0b83c0e306"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06e58f0b83c0e306)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06e58f0b83c0e306)]
    fn reference_06e58f0b83c0e306(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06e58f0b83c0e306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2726c0ccd31d7910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2726C0CCD31D7910,
        GROUP_NAME,
        "count_rust_a_za_z_x80_2726c0ccd31d7910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2726c0ccd31d7910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2726c0ccd31d7910)]
    fn rust_2726c0ccd31d7910(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2726c0ccd31d7910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2726c0ccd31d7910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2726C0CCD31D7910,
        GROUP_NAME,
        "count_rust_a_za_z_x80_2726c0ccd31d7910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2726c0ccd31d7910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2726c0ccd31d7910)]
    fn reference_2726c0ccd31d7910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2726c0ccd31d7910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2726cdccd31d8f27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2726CDCCD31D8F27,
        GROUP_NAME,
        "count_rust_a_za_z_x80_2726cdccd31d8f27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2726cdccd31d8f27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2726cdccd31d8f27)]
    fn rust_2726cdccd31d8f27(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2726cdccd31d8f27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2726cdccd31d8f27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2726CDCCD31D8F27,
        GROUP_NAME,
        "count_rust_a_za_z_x80_2726cdccd31d8f27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2726cdccd31d8f27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2726cdccd31d8f27)]
    fn reference_2726cdccd31d8f27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2726cdccd31d8f27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b01100ac7f4770f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B01100AC7F4770F,
        GROUP_NAME,
        "count_rust_a_za_z_x80_3b01100ac7f4770f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b01100ac7f4770f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b01100ac7f4770f)]
    fn rust_3b01100ac7f4770f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b01100ac7f4770f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b01100ac7f4770f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B01100AC7F4770F,
        GROUP_NAME,
        "count_rust_a_za_z_x80_3b01100ac7f4770f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b01100ac7f4770f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b01100ac7f4770f)]
    fn reference_3b01100ac7f4770f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b01100ac7f4770f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_602974332634f6e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_602974332634F6E7,
        GROUP_NAME,
        "count_rust_a_za_z_x80_602974332634f6e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_602974332634f6e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_602974332634f6e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_602974332634f6e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_602974332634f6e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_602974332634f6e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_602974332634f6e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_602974332634f6e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_602974332634f6e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_602974332634f6e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_602974332634f6e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_602974332634f6e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_602974332634f6e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_602974332634f6e7)]
    fn rust_602974332634f6e7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_602974332634f6e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_602974332634f6e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_602974332634F6E7,
        GROUP_NAME,
        "count_rust_a_za_z_x80_602974332634f6e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_602974332634f6e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_602974332634f6e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_602974332634f6e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_602974332634f6e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_602974332634f6e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_602974332634f6e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_602974332634f6e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_602974332634f6e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_602974332634f6e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_602974332634f6e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_602974332634f6e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_602974332634f6e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_602974332634f6e7)]
    fn reference_602974332634f6e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_602974332634f6e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b331dcddbffaa2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B331DCDDBFFAA2D,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b331dcddbffaa2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b331dcddbffaa2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b331dcddbffaa2d)]
    fn rust_6b331dcddbffaa2d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b331dcddbffaa2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b331dcddbffaa2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B331DCDDBFFAA2D,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b331dcddbffaa2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b331dcddbffaa2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b331dcddbffaa2d)]
    fn reference_6b331dcddbffaa2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b331dcddbffaa2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b3376cddc004168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B3376CDDC004168,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b3376cddc004168"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b3376cddc004168)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b3376cddc004168)]
    fn rust_6b3376cddc004168(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b3376cddc004168"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b3376cddc004168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B3376CDDC004168,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b3376cddc004168"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b3376cddc004168)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b3376cddc004168)]
    fn reference_6b3376cddc004168(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b3376cddc004168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b337bcddc0049e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B337BCDDC0049E7,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b337bcddc0049e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b337bcddc0049e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b337bcddc0049e7)]
    fn rust_6b337bcddc0049e7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b337bcddc0049e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b337bcddc0049e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B337BCDDC0049E7,
        GROUP_NAME,
        "count_rust_a_za_z_x80_6b337bcddc0049e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b337bcddc0049e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b337bcddc0049e7)]
    fn reference_6b337bcddc0049e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b337bcddc0049e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b5de18b357e2c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B5DE18B357E2C7B,
        GROUP_NAME,
        "count_pcre_symbianos_9_d_0_5b5de18b357e2c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b5de18b357e2c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b5de18b357e2c7b)]
    fn native_5b5de18b357e2c7b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b5de18b357e2c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b5de18b357e2c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B5DE18B357E2C7B,
        GROUP_NAME,
        "count_rust_symbianos_9_d_0_5b5de18b357e2c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b5de18b357e2c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b5de18b357e2c7b)]
    fn rust_5b5de18b357e2c7b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b5de18b357e2c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b5de18b357e2c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B5DE18B357E2C7B,
        GROUP_NAME,
        "count_rust_symbianos_9_d_0_5b5de18b357e2c7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b5de18b357e2c7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b5de18b357e2c7b)]
    fn reference_5b5de18b357e2c7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b5de18b357e2c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9295221342ad0836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9295221342AD0836,
        GROUP_NAME,
        "count_rust_n_w_s_s_9295221342ad0836"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9295221342ad0836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9295221342ad0836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9295221342ad0836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9295221342ad0836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9295221342ad0836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9295221342ad0836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9295221342ad0836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9295221342ad0836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9295221342ad0836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9295221342ad0836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9295221342ad0836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9295221342ad0836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9295221342ad0836)]
    fn rust_9295221342ad0836(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9295221342ad0836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9295221342ad0836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9295221342AD0836,
        GROUP_NAME,
        "count_rust_n_w_s_s_9295221342ad0836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9295221342ad0836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9295221342ad0836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9295221342ad0836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9295221342ad0836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9295221342ad0836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9295221342ad0836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9295221342ad0836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9295221342ad0836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9295221342ad0836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9295221342ad0836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9295221342ad0836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9295221342ad0836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9295221342ad0836)]
    fn reference_9295221342ad0836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9295221342ad0836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4f67f10ffbe8aee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4F67F10FFBE8AEE,
        GROUP_NAME,
        "count_rust_x0d_n_w_s_d4f67f10ffbe8aee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4f67f10ffbe8aee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4f67f10ffbe8aee)]
    fn rust_d4f67f10ffbe8aee(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4f67f10ffbe8aee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4f67f10ffbe8aee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4F67F10FFBE8AEE,
        GROUP_NAME,
        "count_rust_x0d_n_w_s_d4f67f10ffbe8aee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4f67f10ffbe8aee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4f67f10ffbe8aee)]
    fn reference_d4f67f10ffbe8aee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4f67f10ffbe8aee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42eec328914ef3e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42EEC328914EF3E0,
        GROUP_NAME,
        "count_rust_twitter_com_a_za_42eec328914ef3e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42eec328914ef3e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42eec328914ef3e0)]
    fn rust_42eec328914ef3e0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42eec328914ef3e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42eec328914ef3e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42EEC328914EF3E0,
        GROUP_NAME,
        "count_rust_twitter_com_a_za_42eec328914ef3e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42eec328914ef3e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42eec328914ef3e0)]
    fn reference_42eec328914ef3e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42eec328914ef3e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4d30aab7006bcfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4D30AAB7006BCFC,
        GROUP_NAME,
        "count_rust_sourceforge_net_s_f4d30aab7006bcfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4d30aab7006bcfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4d30aab7006bcfc)]
    fn rust_f4d30aab7006bcfc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4d30aab7006bcfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4d30aab7006bcfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4D30AAB7006BCFC,
        GROUP_NAME,
        "count_rust_sourceforge_net_s_f4d30aab7006bcfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4d30aab7006bcfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4d30aab7006bcfc)]
    fn reference_f4d30aab7006bcfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4d30aab7006bcfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab8ee4cc7f70d4a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB8EE4CC7F70D4A8,
        GROUP_NAME,
        "count_rust_github_com_tree_ab8ee4cc7f70d4a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab8ee4cc7f70d4a8)]
    fn rust_ab8ee4cc7f70d4a8(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab8ee4cc7f70d4a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab8ee4cc7f70d4a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB8EE4CC7F70D4A8,
        GROUP_NAME,
        "count_rust_github_com_tree_ab8ee4cc7f70d4a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab8ee4cc7f70d4a8)]
    fn reference_ab8ee4cc7f70d4a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab8ee4cc7f70d4a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44d9ce0e906df0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44D9CE0E906DF0B7,
        GROUP_NAME,
        "count_pcre_github_com_user_w_44d9ce0e906df0b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44d9ce0e906df0b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44d9ce0e906df0b7)]
    fn native_44d9ce0e906df0b7(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44d9ce0e906df0b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44d9ce0e906df0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44D9CE0E906DF0B7,
        GROUP_NAME,
        "count_rust_github_com_user_w_44d9ce0e906df0b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44d9ce0e906df0b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44d9ce0e906df0b7)]
    fn rust_44d9ce0e906df0b7(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44d9ce0e906df0b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44d9ce0e906df0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44D9CE0E906DF0B7,
        GROUP_NAME,
        "count_rust_github_com_user_w_44d9ce0e906df0b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44d9ce0e906df0b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44d9ce0e906df0b7)]
    fn reference_44d9ce0e906df0b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44d9ce0e906df0b7"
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
                criterion::BenchmarkId::new(RUST_CF183D2B3E43EFB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf183d2b3e43efb2(regime);
                    bencher.iter(|| rust_cf183d2b3e43efb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF183D2B3E43EFB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf183d2b3e43efb2(regime);
                    bencher.iter(|| reference_cf183d2b3e43efb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5EE4330847F7928.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5ee4330847f7928(regime);
                    bencher.iter(|| rust_e5ee4330847f7928(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5EE4330847F7928.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5ee4330847f7928(regime);
                    bencher.iter(|| reference_e5ee4330847f7928(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C431E08C8DD260CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c431e08c8dd260ca(regime);
                    bencher.iter(|| rust_c431e08c8dd260ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C431E08C8DD260CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c431e08c8dd260ca(regime);
                    bencher.iter(|| reference_c431e08c8dd260ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4AADB002751D8A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4aadb002751d8a0(regime);
                    bencher.iter(|| native_f4aadb002751d8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4AADB002751D8A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4aadb002751d8a0(regime);
                    bencher.iter(|| rust_f4aadb002751d8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4AADB002751D8A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4aadb002751d8a0(regime);
                    bencher.iter(|| reference_f4aadb002751d8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C926482A5EAA88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c926482a5eaa88(regime);
                    bencher.iter(|| rust_02c926482a5eaa88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C926482A5EAA88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c926482a5eaa88(regime);
                    bencher.iter(|| reference_02c926482a5eaa88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94A06A0732587949.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94a06a0732587949(regime);
                    bencher.iter(|| rust_94a06a0732587949(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94A06A0732587949.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94a06a0732587949(regime);
                    bencher.iter(|| reference_94a06a0732587949(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCE308126374FA00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bce308126374fa00(regime);
                    bencher.iter(|| rust_bce308126374fa00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCE308126374FA00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bce308126374fa00(regime);
                    bencher.iter(|| reference_bce308126374fa00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A4AC714920063C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a4ac714920063c9(regime);
                    bencher.iter(|| native_9a4ac714920063c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A4AC714920063C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a4ac714920063c9(regime);
                    bencher.iter(|| rust_9a4ac714920063c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A4AC714920063C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a4ac714920063c9(regime);
                    bencher.iter(|| reference_9a4ac714920063c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96848DB87846BCA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96848db87846bca7(regime);
                    bencher.iter(|| native_96848db87846bca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96848DB87846BCA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96848db87846bca7(regime);
                    bencher.iter(|| rust_96848db87846bca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96848DB87846BCA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96848db87846bca7(regime);
                    bencher.iter(|| reference_96848db87846bca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA36CA6B1BC32D75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba36ca6b1bc32d75(regime);
                    bencher.iter(|| native_ba36ca6b1bc32d75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA36CA6B1BC32D75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba36ca6b1bc32d75(regime);
                    bencher.iter(|| rust_ba36ca6b1bc32d75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA36CA6B1BC32D75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba36ca6b1bc32d75(regime);
                    bencher.iter(|| reference_ba36ca6b1bc32d75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_500A31AC7BF0AE21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_500a31ac7bf0ae21(regime);
                    bencher.iter(|| native_500a31ac7bf0ae21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_500A31AC7BF0AE21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_500a31ac7bf0ae21(regime);
                    bencher.iter(|| rust_500a31ac7bf0ae21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_500A31AC7BF0AE21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_500a31ac7bf0ae21(regime);
                    bencher.iter(|| reference_500a31ac7bf0ae21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56F09F2C67F9D9A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56f09f2c67f9d9a6(regime);
                    bencher.iter(|| rust_56f09f2c67f9d9a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56F09F2C67F9D9A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56f09f2c67f9d9a6(regime);
                    bencher.iter(|| reference_56f09f2c67f9d9a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29DF5559A162AB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29df5559a162ab89(regime);
                    bencher.iter(|| rust_29df5559a162ab89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29DF5559A162AB89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29df5559a162ab89(regime);
                    bencher.iter(|| reference_29df5559a162ab89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27DCB8954DDD7096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27dcb8954ddd7096(regime);
                    bencher.iter(|| native_27dcb8954ddd7096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27DCB8954DDD7096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27dcb8954ddd7096(regime);
                    bencher.iter(|| rust_27dcb8954ddd7096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27DCB8954DDD7096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27dcb8954ddd7096(regime);
                    bencher.iter(|| reference_27dcb8954ddd7096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_178608BD386FF778.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_178608bd386ff778(regime);
                    bencher.iter(|| rust_178608bd386ff778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_178608BD386FF778.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_178608bd386ff778(regime);
                    bencher.iter(|| reference_178608bd386ff778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_639428E95F9580BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_639428e95f9580be(regime);
                    bencher.iter(|| rust_639428e95f9580be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_639428E95F9580BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_639428e95f9580be(regime);
                    bencher.iter(|| reference_639428e95f9580be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_014BE53C0BD211FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_014be53c0bd211fa(regime);
                    bencher.iter(|| rust_014be53c0bd211fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_014BE53C0BD211FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_014be53c0bd211fa(regime);
                    bencher.iter(|| reference_014be53c0bd211fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06E58F0B83C0E306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06e58f0b83c0e306(regime);
                    bencher.iter(|| rust_06e58f0b83c0e306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06E58F0B83C0E306.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06e58f0b83c0e306(regime);
                    bencher.iter(|| reference_06e58f0b83c0e306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2726C0CCD31D7910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2726c0ccd31d7910(regime);
                    bencher.iter(|| rust_2726c0ccd31d7910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2726C0CCD31D7910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2726c0ccd31d7910(regime);
                    bencher.iter(|| reference_2726c0ccd31d7910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2726CDCCD31D8F27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2726cdccd31d8f27(regime);
                    bencher.iter(|| rust_2726cdccd31d8f27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2726CDCCD31D8F27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2726cdccd31d8f27(regime);
                    bencher.iter(|| reference_2726cdccd31d8f27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B01100AC7F4770F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b01100ac7f4770f(regime);
                    bencher.iter(|| rust_3b01100ac7f4770f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B01100AC7F4770F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b01100ac7f4770f(regime);
                    bencher.iter(|| reference_3b01100ac7f4770f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_602974332634F6E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_602974332634f6e7(regime);
                    bencher.iter(|| rust_602974332634f6e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_602974332634F6E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_602974332634f6e7(regime);
                    bencher.iter(|| reference_602974332634f6e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B331DCDDBFFAA2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b331dcddbffaa2d(regime);
                    bencher.iter(|| rust_6b331dcddbffaa2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B331DCDDBFFAA2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b331dcddbffaa2d(regime);
                    bencher.iter(|| reference_6b331dcddbffaa2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B3376CDDC004168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b3376cddc004168(regime);
                    bencher.iter(|| rust_6b3376cddc004168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B3376CDDC004168.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b3376cddc004168(regime);
                    bencher.iter(|| reference_6b3376cddc004168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B337BCDDC0049E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b337bcddc0049e7(regime);
                    bencher.iter(|| rust_6b337bcddc0049e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B337BCDDC0049E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b337bcddc0049e7(regime);
                    bencher.iter(|| reference_6b337bcddc0049e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B5DE18B357E2C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b5de18b357e2c7b(regime);
                    bencher.iter(|| native_5b5de18b357e2c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B5DE18B357E2C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b5de18b357e2c7b(regime);
                    bencher.iter(|| rust_5b5de18b357e2c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B5DE18B357E2C7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b5de18b357e2c7b(regime);
                    bencher.iter(|| reference_5b5de18b357e2c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9295221342AD0836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9295221342ad0836(regime);
                    bencher.iter(|| rust_9295221342ad0836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9295221342AD0836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9295221342ad0836(regime);
                    bencher.iter(|| reference_9295221342ad0836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4F67F10FFBE8AEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4f67f10ffbe8aee(regime);
                    bencher.iter(|| rust_d4f67f10ffbe8aee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4F67F10FFBE8AEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4f67f10ffbe8aee(regime);
                    bencher.iter(|| reference_d4f67f10ffbe8aee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42EEC328914EF3E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42eec328914ef3e0(regime);
                    bencher.iter(|| rust_42eec328914ef3e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42EEC328914EF3E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42eec328914ef3e0(regime);
                    bencher.iter(|| reference_42eec328914ef3e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4D30AAB7006BCFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4d30aab7006bcfc(regime);
                    bencher.iter(|| rust_f4d30aab7006bcfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4D30AAB7006BCFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4d30aab7006bcfc(regime);
                    bencher.iter(|| reference_f4d30aab7006bcfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB8EE4CC7F70D4A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab8ee4cc7f70d4a8(regime);
                    bencher.iter(|| rust_ab8ee4cc7f70d4a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB8EE4CC7F70D4A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab8ee4cc7f70d4a8(regime);
                    bencher.iter(|| reference_ab8ee4cc7f70d4a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44D9CE0E906DF0B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44d9ce0e906df0b7(regime);
                    bencher.iter(|| native_44d9ce0e906df0b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44D9CE0E906DF0B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44d9ce0e906df0b7(regime);
                    bencher.iter(|| rust_44d9ce0e906df0b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44D9CE0E906DF0B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44d9ce0e906df0b7(regime);
                    bencher.iter(|| reference_44d9ce0e906df0b7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CF183D2B3E43EFB2 , REFERENCE_CF183D2B3E43EFB2 , RUST_E5EE4330847F7928 , REFERENCE_E5EE4330847F7928 , RUST_C431E08C8DD260CA , REFERENCE_C431E08C8DD260CA , NATIVE_F4AADB002751D8A0 , RUST_F4AADB002751D8A0 , REFERENCE_F4AADB002751D8A0 , RUST_02C926482A5EAA88 , REFERENCE_02C926482A5EAA88 , RUST_94A06A0732587949 , REFERENCE_94A06A0732587949 , RUST_BCE308126374FA00 , REFERENCE_BCE308126374FA00 , NATIVE_9A4AC714920063C9 , RUST_9A4AC714920063C9 , REFERENCE_9A4AC714920063C9 , NATIVE_96848DB87846BCA7 , RUST_96848DB87846BCA7 , REFERENCE_96848DB87846BCA7 , NATIVE_BA36CA6B1BC32D75 , RUST_BA36CA6B1BC32D75 , REFERENCE_BA36CA6B1BC32D75 , NATIVE_500A31AC7BF0AE21 , RUST_500A31AC7BF0AE21 , REFERENCE_500A31AC7BF0AE21 , RUST_56F09F2C67F9D9A6 , REFERENCE_56F09F2C67F9D9A6 , RUST_29DF5559A162AB89 , REFERENCE_29DF5559A162AB89 , NATIVE_27DCB8954DDD7096 , RUST_27DCB8954DDD7096 , REFERENCE_27DCB8954DDD7096 , RUST_178608BD386FF778 , REFERENCE_178608BD386FF778 , RUST_639428E95F9580BE , REFERENCE_639428E95F9580BE , RUST_014BE53C0BD211FA , REFERENCE_014BE53C0BD211FA , RUST_06E58F0B83C0E306 , REFERENCE_06E58F0B83C0E306 , RUST_2726C0CCD31D7910 , REFERENCE_2726C0CCD31D7910 , RUST_2726CDCCD31D8F27 , REFERENCE_2726CDCCD31D8F27 , RUST_3B01100AC7F4770F , REFERENCE_3B01100AC7F4770F , RUST_602974332634F6E7 , REFERENCE_602974332634F6E7 , RUST_6B331DCDDBFFAA2D , REFERENCE_6B331DCDDBFFAA2D , RUST_6B3376CDDC004168 , REFERENCE_6B3376CDDC004168 , RUST_6B337BCDDC0049E7 , REFERENCE_6B337BCDDC0049E7 , NATIVE_5B5DE18B357E2C7B , RUST_5B5DE18B357E2C7B , REFERENCE_5B5DE18B357E2C7B , RUST_9295221342AD0836 , REFERENCE_9295221342AD0836 , RUST_D4F67F10FFBE8AEE , REFERENCE_D4F67F10FFBE8AEE , RUST_42EEC328914EF3E0 , REFERENCE_42EEC328914EF3E0 , RUST_F4D30AAB7006BCFC , REFERENCE_F4D30AAB7006BCFC , RUST_AB8EE4CC7F70D4A8 , REFERENCE_AB8EE4CC7F70D4A8 , NATIVE_44D9CE0E906DF0B7 , RUST_44D9CE0E906DF0B7 , REFERENCE_44D9CE0E906DF0B7] , } , } ,);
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
