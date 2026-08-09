//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_021";
regexity::regex!(Native0, "sub\\s+(\\w+)\\s.", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "sub\\s+(\\w+)\\s.", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<form\\s+([^>]+)>", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<form\\s+([^>]+)>", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "rows\\s+(\\d+);\\s*columns\\s+(\\d+);",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "rows\\s+(\\d+);\\s*columns\\s+(\\d+);",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "<!--\\#include\\s+(.*?)\\s*-->", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<!--\\#include\\s+(.*?)\\s*-->", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "<p class=\"quickie-paragraph\">\\s+",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<p class=\"quickie-paragraph\">\\s+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "candidate_\\d+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "candidate_\\d+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "ON UPDATE \\S+", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "ON UPDATE \\S+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Basic\\s+", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Basic\\s+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "/themes/[^/]+", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "/themes/[^/]+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "CFNetwork/808\\.3 Darwin/16\\.3\\.\\d+",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "CFNetwork/808\\.3 Darwin/16\\.3\\.\\d+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\[[^\\]]+[#:][0-9-]+\\]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[[^\\]]+[#:][0-9-]+\\]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "MOTIF\\s+\\d+\\s+width.+E-value = (\\S+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "MOTIF\\s+\\d+\\s+width.+E-value = (\\S+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "sub\\s+\\w+'(\\w+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "sub\\s+\\w+'(\\w+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "/[^/]+/+\\.\\.", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "/[^/]+/+\\.\\.", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\(.+[0-9]{4}-[0-9]{2}-[0-9]{2}\\s+[0-9]+\\)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\(.+[0-9]{4}-[0-9]{2}-[0-9]{2}\\s+[0-9]+\\)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "DidSet:\\s+.*remote", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "DidSet:\\s+.*remote", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<[\\w]+[^>]*>", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<[\\w]+[^>]*>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "#\\{\\w+\\s*\\+\\s*['\"][^}]+\\}", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "#\\{\\w+\\s*\\+\\s*['\"][^}]+\\}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    " [\\w\\-]+ *::= *OBJECT IDENTIFIER",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, " [\\w\\-]+ *::= *OBJECT IDENTIFIER", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "ack\\s+v(?<version>\\d+[.]\\d+[.]\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "ack\\s+v(?<version>\\d+[.]\\d+[.]\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "<meta[^>]+charset=([a-z0-9-_]+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "<meta[^>]+charset=([a-z0-9-_]+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "config\\s+:(\\w+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "config\\s+:(\\w+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "https://.+/(.+)/(.+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "https://.+/(.+)/(.+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\[[^\\]]+\\]\\(file:\\/\\/\\/MySQLTuner-perl\\/([^\\)]+)\\)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\[[^\\]]+\\]\\(file:\\/\\/\\/MySQLTuner-perl\\/([^\\)]+)\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "<os-version\\s+min=\"(?<version>[^\"]+)\"",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "<os-version\\s+min=\"(?<version>[^\"]+)\"",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "<a\\s+href=\"([^\"]+)\"", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "<a\\s+href=\"([^\"]+)\"", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "SAVEPOINT [^\\s]+ does not exist", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "SAVEPOINT [^\\s]+ does not exist", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "url\\([^)]+\\)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "url\\([^)]+\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "<esi\\:comment[^>]+>", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<esi\\:comment[^>]+>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "plugins/\\w+/", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "plugins/\\w+/", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "warning: parser/current is loading parser/ruby\\d+, which recognizes",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "warning: parser/current is loading parser/ruby\\d+, which recognizes",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13780usize,
        id: "a193040e5850e65f",
        pattern: "sub\\s+(\\w+)\\s.",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/h2pl/mkvars",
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
        index: 4393usize,
        id: "81c1cd2a87142183",
        pattern: "<form\\s+([^>]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 13709usize,
        id: "006889fccbad7bba",
        pattern: "rows\\s+(\\d+);\\s*columns\\s+(\\d+);",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseConsole.php",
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
        index: 4214usize,
        id: "e612b5c78d223bf6",
        pattern: "<!--\\#include\\s+(.*?)\\s*-->",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Ssi.php",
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
        index: 4432usize,
        id: "0dd0d084242b45a6",
        pattern: "<p class=\"quickie-paragraph\">\\s+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/article.rb",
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
        index: 13136usize,
        id: "34d3746206f7b2c4",
        pattern: "candidate_\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 5032usize,
        id: "6f45f60c5cd3a063",
        pattern: "ON UPDATE \\S+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Schema/Oracle.pm",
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
        index: 4658usize,
        id: "bdc492950dec7f11",
        pattern: "Basic\\s+",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-5955/cve-2018-5955.rules",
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
        index: 3667usize,
        id: "e6013728c6c12889",
        pattern: "/themes/[^/]+",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/GPM/Installer.php",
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
        index: 4728usize,
        id: "f66b8b7a35612cc1",
        pattern: "CFNetwork/808\\.3 Darwin/16\\.3\\.\\d+",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7406usize,
        id: "04a699eaf27198f0",
        pattern: "\\[[^\\]]+[#:][0-9-]+\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Action/ExtractSubjectTag.pm",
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
        index: 4954usize,
        id: "54eda71d94d16767",
        pattern: "MOTIF\\s+\\d+\\s+width.+E-value = (\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/meme.pm",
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
        index: 13781usize,
        id: "ee7e2b47a1fb9adb",
        pattern: "sub\\s+\\w+'(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 6543usize,
        id: "698c9d259e19bd68",
        pattern: "\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)\\s*\\(chr\\s+\\d+\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_autocad_lsp_malware.yar",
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
        index: 3595usize,
        id: "a224dc2be673a06a",
        pattern: "/[^/]+/+\\.\\.",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Utils.pm",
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
        index: 6499usize,
        id: "e0b4871d20cceef6",
        pattern: "\\(.+[0-9]{4}-[0-9]{2}-[0-9]{2}\\s+[0-9]+\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Reports/Gitblame.php",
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
        index: 4807usize,
        id: "1df78f2329e567cc",
        pattern: "DidSet:\\s+.*remote",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 4304usize,
        id: "abae7990630d9c2d",
        pattern: "<[\\w]+[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Text.php",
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
        index: 334usize,
        id: "2a75c15a51319ee8",
        pattern: "#\\{\\w+\\s*\\+\\s*['\"][^}]+\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/text.rb",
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
        index: 162usize,
        id: "fe1e09466180b2f5",
        pattern: " [\\w\\-]+ *::= *OBJECT IDENTIFIER",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 13049usize,
        id: "bf580166e10ebdcf",
        pattern: "ack\\s+v(?<version>\\d+[.]\\d+[.]\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/dev/timings.pl",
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
        index: 4425usize,
        id: "42c1a6192d71d02a",
        pattern: "<meta[^>]+charset=([a-z0-9-_]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 13161usize,
        id: "3fed5329398b55a4",
        pattern: "config\\s+:(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 13386usize,
        id: "f26037b4c693a693",
        pattern: "https://.+/(.+)/(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Project.pm",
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
        index: 7410usize,
        id: "0604056651d93e75",
        pattern: "\\[[^\\]]+\\]\\(file:\\/\\/\\/MySQLTuner-perl\\/([^\\)]+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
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
        index: 4430usize,
        id: "7947268769ad9280",
        pattern: "<os-version\\s+min=\"(?<version>[^\"]+)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 4365usize,
        id: "b2889022b6ec6a74",
        pattern: "<a\\s+href=\"([^\"]+)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/spam/handler.rb",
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
        index: 5129usize,
        id: "2fad2ba335e0d541",
        pattern: "SAVEPOINT [^\\s]+ does not exist",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/DataAbstractionLayer/Doctrine/RetryableTransaction.php",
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
        index: 13853usize,
        id: "3416db242a711201",
        pattern: "url\\([^)]+\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 4388usize,
        id: "3dc82cc4d1b94344",
        pattern: "<esi\\:comment[^>]+>",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Esi.php",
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
        index: 13647usize,
        id: "5b0c5c554fc817ff",
        pattern: "plugins/\\w+/",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 13901usize,
        id: "67b6dd3e178bbccf",
        pattern: "warning: parser/current is loading parser/ruby\\d+, which recognizes",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/warnings.rb",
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
    fn setup_native_a193040e5850e65f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A193040E5850E65F,
        GROUP_NAME,
        "count_pcre_sub_s_w_s_a193040e5850e65f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a193040e5850e65f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a193040e5850e65f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a193040e5850e65f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a193040e5850e65f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a193040e5850e65f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a193040e5850e65f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a193040e5850e65f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a193040e5850e65f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a193040e5850e65f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a193040e5850e65f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a193040e5850e65f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a193040e5850e65f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a193040e5850e65f)]
    fn native_a193040e5850e65f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a193040e5850e65f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a193040e5850e65f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A193040E5850E65F,
        GROUP_NAME,
        "count_rust_sub_s_w_s_a193040e5850e65f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a193040e5850e65f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a193040e5850e65f)]
    fn rust_a193040e5850e65f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a193040e5850e65f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a193040e5850e65f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A193040E5850E65F,
        GROUP_NAME,
        "count_rust_sub_s_w_s_a193040e5850e65f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a193040e5850e65f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a193040e5850e65f)]
    fn reference_a193040e5850e65f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a193040e5850e65f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81c1cd2a87142183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81C1CD2A87142183,
        GROUP_NAME,
        "count_rust_form_s_81c1cd2a87142183"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81c1cd2a87142183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81c1cd2a87142183)]
    fn rust_81c1cd2a87142183(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81c1cd2a87142183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81c1cd2a87142183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81C1CD2A87142183,
        GROUP_NAME,
        "count_rust_form_s_81c1cd2a87142183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81c1cd2a87142183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81c1cd2a87142183)]
    fn reference_81c1cd2a87142183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81c1cd2a87142183"
        );
        std::hint::black_box(result)
    }
    fn setup_native_006889fccbad7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_006889FCCBAD7BBA,
        GROUP_NAME,
        "count_pcre_rows_s_d_s_006889fccbad7bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_006889fccbad7bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_006889fccbad7bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_006889fccbad7bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_006889fccbad7bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_006889fccbad7bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_006889fccbad7bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_006889fccbad7bba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_006889fccbad7bba)]
    #[bench::space_run(args = (8usize), setup = setup_native_006889fccbad7bba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_006889fccbad7bba)]
    #[bench::alternating(args = (10usize), setup = setup_native_006889fccbad7bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_006889fccbad7bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_006889fccbad7bba)]
    fn native_006889fccbad7bba(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_006889fccbad7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_006889fccbad7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_006889FCCBAD7BBA,
        GROUP_NAME,
        "count_rust_rows_s_d_s_006889fccbad7bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_006889fccbad7bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_006889fccbad7bba)]
    fn rust_006889fccbad7bba(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_006889fccbad7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_006889fccbad7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_006889FCCBAD7BBA,
        GROUP_NAME,
        "count_rust_rows_s_d_s_006889fccbad7bba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_006889fccbad7bba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_006889fccbad7bba)]
    fn reference_006889fccbad7bba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_006889fccbad7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e612b5c78d223bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E612B5C78D223BF6,
        GROUP_NAME,
        "count_rust_include_s_s_e612b5c78d223bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e612b5c78d223bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e612b5c78d223bf6)]
    fn rust_e612b5c78d223bf6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e612b5c78d223bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e612b5c78d223bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E612B5C78D223BF6,
        GROUP_NAME,
        "count_rust_include_s_s_e612b5c78d223bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e612b5c78d223bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e612b5c78d223bf6)]
    fn reference_e612b5c78d223bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e612b5c78d223bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dd0d084242b45a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DD0D084242B45A6,
        GROUP_NAME,
        "count_rust_p_class_quickie_paragraph_0dd0d084242b45a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dd0d084242b45a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dd0d084242b45a6)]
    fn rust_0dd0d084242b45a6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dd0d084242b45a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dd0d084242b45a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DD0D084242B45A6,
        GROUP_NAME,
        "count_rust_p_class_quickie_paragraph_0dd0d084242b45a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dd0d084242b45a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dd0d084242b45a6)]
    fn reference_0dd0d084242b45a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dd0d084242b45a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34d3746206f7b2c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34D3746206F7B2C4,
        GROUP_NAME,
        "count_rust_candidate_d_34d3746206f7b2c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34d3746206f7b2c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34d3746206f7b2c4)]
    fn rust_34d3746206f7b2c4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34d3746206f7b2c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34d3746206f7b2c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34D3746206F7B2C4,
        GROUP_NAME,
        "count_rust_candidate_d_34d3746206f7b2c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34d3746206f7b2c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34d3746206f7b2c4)]
    fn reference_34d3746206f7b2c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34d3746206f7b2c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f45f60c5cd3a063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F45F60C5CD3A063,
        GROUP_NAME,
        "count_rust_on_update_s_6f45f60c5cd3a063"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f45f60c5cd3a063)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f45f60c5cd3a063)]
    fn rust_6f45f60c5cd3a063(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f45f60c5cd3a063"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f45f60c5cd3a063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F45F60C5CD3A063,
        GROUP_NAME,
        "count_rust_on_update_s_6f45f60c5cd3a063"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f45f60c5cd3a063)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f45f60c5cd3a063)]
    fn reference_6f45f60c5cd3a063(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f45f60c5cd3a063"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc492950dec7f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC492950DEC7F11,
        GROUP_NAME,
        "count_rust_basic_s_bdc492950dec7f11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc492950dec7f11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc492950dec7f11)]
    fn rust_bdc492950dec7f11(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc492950dec7f11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc492950dec7f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC492950DEC7F11,
        GROUP_NAME,
        "count_rust_basic_s_bdc492950dec7f11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc492950dec7f11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc492950dec7f11)]
    fn reference_bdc492950dec7f11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc492950dec7f11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6013728c6c12889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6013728C6C12889,
        GROUP_NAME,
        "count_rust_themes_e6013728c6c12889"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6013728c6c12889)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6013728c6c12889)]
    fn rust_e6013728c6c12889(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6013728c6c12889"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6013728c6c12889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6013728C6C12889,
        GROUP_NAME,
        "count_rust_themes_e6013728c6c12889"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6013728c6c12889)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6013728c6c12889)]
    fn reference_e6013728c6c12889(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6013728c6c12889"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f66b8b7a35612cc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F66B8B7A35612CC1,
        GROUP_NAME,
        "count_rust_cfnetwork_808_3_darwin_f66b8b7a35612cc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f66b8b7a35612cc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f66b8b7a35612cc1)]
    fn rust_f66b8b7a35612cc1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f66b8b7a35612cc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f66b8b7a35612cc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F66B8B7A35612CC1,
        GROUP_NAME,
        "count_rust_cfnetwork_808_3_darwin_f66b8b7a35612cc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f66b8b7a35612cc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f66b8b7a35612cc1)]
    fn reference_f66b8b7a35612cc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f66b8b7a35612cc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04a699eaf27198f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_04A699EAF27198F0, GROUP_NAME, "count_rust_0_9_04a699eaf27198f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04a699eaf27198f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04a699eaf27198f0)]
    fn rust_04a699eaf27198f0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04a699eaf27198f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04a699eaf27198f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04A699EAF27198F0,
        GROUP_NAME,
        "count_rust_0_9_04a699eaf27198f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04a699eaf27198f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04a699eaf27198f0)]
    fn reference_04a699eaf27198f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04a699eaf27198f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54eda71d94d16767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54EDA71D94D16767,
        GROUP_NAME,
        "count_pcre_motif_s_d_s_54eda71d94d16767"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54eda71d94d16767)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54eda71d94d16767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54eda71d94d16767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54eda71d94d16767)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54eda71d94d16767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54eda71d94d16767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54eda71d94d16767)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54eda71d94d16767)]
    #[bench::space_run(args = (8usize), setup = setup_native_54eda71d94d16767)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54eda71d94d16767)]
    #[bench::alternating(args = (10usize), setup = setup_native_54eda71d94d16767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54eda71d94d16767)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54eda71d94d16767)]
    fn native_54eda71d94d16767(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54eda71d94d16767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54eda71d94d16767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54EDA71D94D16767,
        GROUP_NAME,
        "count_rust_motif_s_d_s_54eda71d94d16767"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54eda71d94d16767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54eda71d94d16767)]
    fn rust_54eda71d94d16767(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54eda71d94d16767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54eda71d94d16767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54EDA71D94D16767,
        GROUP_NAME,
        "count_rust_motif_s_d_s_54eda71d94d16767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54eda71d94d16767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54eda71d94d16767)]
    fn reference_54eda71d94d16767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54eda71d94d16767"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee7e2b47a1fb9adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE7E2B47A1FB9ADB,
        GROUP_NAME,
        "count_pcre_sub_s_w_w_ee7e2b47a1fb9adb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee7e2b47a1fb9adb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee7e2b47a1fb9adb)]
    fn native_ee7e2b47a1fb9adb(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee7e2b47a1fb9adb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee7e2b47a1fb9adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE7E2B47A1FB9ADB,
        GROUP_NAME,
        "count_rust_sub_s_w_w_ee7e2b47a1fb9adb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee7e2b47a1fb9adb)]
    fn rust_ee7e2b47a1fb9adb(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee7e2b47a1fb9adb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee7e2b47a1fb9adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE7E2B47A1FB9ADB,
        GROUP_NAME,
        "count_rust_sub_s_w_w_ee7e2b47a1fb9adb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee7e2b47a1fb9adb)]
    fn reference_ee7e2b47a1fb9adb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee7e2b47a1fb9adb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698c9d259e19bd68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698C9D259E19BD68,
        GROUP_NAME,
        "count_rust_chr_s_d_s_698c9d259e19bd68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698c9d259e19bd68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698c9d259e19bd68)]
    fn rust_698c9d259e19bd68(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698c9d259e19bd68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698c9d259e19bd68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698C9D259E19BD68,
        GROUP_NAME,
        "count_rust_chr_s_d_s_698c9d259e19bd68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698c9d259e19bd68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698c9d259e19bd68)]
    fn reference_698c9d259e19bd68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698c9d259e19bd68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a224dc2be673a06a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A224DC2BE673A06A,
        GROUP_NAME,
        "count_rust_pattern_a224dc2be673a06a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a224dc2be673a06a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a224dc2be673a06a)]
    fn rust_a224dc2be673a06a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a224dc2be673a06a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a224dc2be673a06a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A224DC2BE673A06A,
        GROUP_NAME,
        "count_rust_pattern_a224dc2be673a06a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a224dc2be673a06a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a224dc2be673a06a)]
    fn reference_a224dc2be673a06a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a224dc2be673a06a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0b4871d20cceef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0B4871D20CCEEF6,
        GROUP_NAME,
        "count_rust_0_9_4_0_e0b4871d20cceef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0b4871d20cceef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0b4871d20cceef6)]
    fn rust_e0b4871d20cceef6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0b4871d20cceef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0b4871d20cceef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0B4871D20CCEEF6,
        GROUP_NAME,
        "count_rust_0_9_4_0_e0b4871d20cceef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0b4871d20cceef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0b4871d20cceef6)]
    fn reference_e0b4871d20cceef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0b4871d20cceef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1df78f2329e567cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DF78F2329E567CC,
        GROUP_NAME,
        "count_rust_didset_s_remote_1df78f2329e567cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1df78f2329e567cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1df78f2329e567cc)]
    fn rust_1df78f2329e567cc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1df78f2329e567cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1df78f2329e567cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DF78F2329E567CC,
        GROUP_NAME,
        "count_rust_didset_s_remote_1df78f2329e567cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1df78f2329e567cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1df78f2329e567cc)]
    fn reference_1df78f2329e567cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1df78f2329e567cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abae7990630d9c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ABAE7990630D9C2D, GROUP_NAME, "count_rust_w_abae7990630d9c2d")]
    #[bench::empty(args = (0usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abae7990630d9c2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abae7990630d9c2d)]
    fn rust_abae7990630d9c2d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abae7990630d9c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abae7990630d9c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABAE7990630D9C2D,
        GROUP_NAME,
        "count_rust_w_abae7990630d9c2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abae7990630d9c2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abae7990630d9c2d)]
    fn reference_abae7990630d9c2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abae7990630d9c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a75c15a51319ee8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A75C15A51319EE8, GROUP_NAME, "count_rust_w_s_s_2a75c15a51319ee8")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a75c15a51319ee8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a75c15a51319ee8)]
    fn rust_2a75c15a51319ee8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a75c15a51319ee8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a75c15a51319ee8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A75C15A51319EE8,
        GROUP_NAME,
        "count_rust_w_s_s_2a75c15a51319ee8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a75c15a51319ee8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a75c15a51319ee8)]
    fn reference_2a75c15a51319ee8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a75c15a51319ee8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe1e09466180b2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE1E09466180B2F5,
        GROUP_NAME,
        "count_rust_w_object_identifier_fe1e09466180b2f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe1e09466180b2f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe1e09466180b2f5)]
    fn rust_fe1e09466180b2f5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe1e09466180b2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe1e09466180b2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE1E09466180B2F5,
        GROUP_NAME,
        "count_rust_w_object_identifier_fe1e09466180b2f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe1e09466180b2f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe1e09466180b2f5)]
    fn reference_fe1e09466180b2f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe1e09466180b2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf580166e10ebdcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF580166E10EBDCF,
        GROUP_NAME,
        "count_pcre_ack_s_v_version_bf580166e10ebdcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf580166e10ebdcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf580166e10ebdcf)]
    fn native_bf580166e10ebdcf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf580166e10ebdcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf580166e10ebdcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF580166E10EBDCF,
        GROUP_NAME,
        "count_rust_ack_s_v_version_bf580166e10ebdcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf580166e10ebdcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf580166e10ebdcf)]
    fn rust_bf580166e10ebdcf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf580166e10ebdcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf580166e10ebdcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF580166E10EBDCF,
        GROUP_NAME,
        "count_rust_ack_s_v_version_bf580166e10ebdcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf580166e10ebdcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf580166e10ebdcf)]
    fn reference_bf580166e10ebdcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf580166e10ebdcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42c1a6192d71d02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42C1A6192D71D02A,
        GROUP_NAME,
        "count_rust_meta_charset_a_z0_42c1a6192d71d02a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42c1a6192d71d02a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42c1a6192d71d02a)]
    fn rust_42c1a6192d71d02a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42c1a6192d71d02a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42c1a6192d71d02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42C1A6192D71D02A,
        GROUP_NAME,
        "count_rust_meta_charset_a_z0_42c1a6192d71d02a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42c1a6192d71d02a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42c1a6192d71d02a)]
    fn reference_42c1a6192d71d02a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42c1a6192d71d02a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fed5329398b55a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FED5329398B55A4,
        GROUP_NAME,
        "count_pcre_config_s_w_3fed5329398b55a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fed5329398b55a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fed5329398b55a4)]
    fn native_3fed5329398b55a4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fed5329398b55a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fed5329398b55a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FED5329398B55A4,
        GROUP_NAME,
        "count_rust_config_s_w_3fed5329398b55a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fed5329398b55a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fed5329398b55a4)]
    fn rust_3fed5329398b55a4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fed5329398b55a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fed5329398b55a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FED5329398B55A4,
        GROUP_NAME,
        "count_rust_config_s_w_3fed5329398b55a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fed5329398b55a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fed5329398b55a4)]
    fn reference_3fed5329398b55a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fed5329398b55a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f26037b4c693a693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F26037B4C693A693, GROUP_NAME, "count_rust_https_f26037b4c693a693")]
    #[bench::empty(args = (0usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f26037b4c693a693)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f26037b4c693a693)]
    fn rust_f26037b4c693a693(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f26037b4c693a693"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f26037b4c693a693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F26037B4C693A693,
        GROUP_NAME,
        "count_rust_https_f26037b4c693a693"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f26037b4c693a693)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f26037b4c693a693)]
    fn reference_f26037b4c693a693(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f26037b4c693a693"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0604056651d93e75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0604056651D93E75,
        GROUP_NAME,
        "count_pcre_file_mysqltuner_perl_0604056651d93e75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0604056651d93e75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0604056651d93e75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0604056651d93e75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0604056651d93e75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0604056651d93e75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0604056651d93e75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0604056651d93e75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0604056651d93e75)]
    #[bench::space_run(args = (8usize), setup = setup_native_0604056651d93e75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0604056651d93e75)]
    #[bench::alternating(args = (10usize), setup = setup_native_0604056651d93e75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0604056651d93e75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0604056651d93e75)]
    fn native_0604056651d93e75(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0604056651d93e75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0604056651d93e75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0604056651D93E75,
        GROUP_NAME,
        "count_rust_file_mysqltuner_perl_0604056651d93e75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0604056651d93e75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0604056651d93e75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0604056651d93e75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0604056651d93e75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0604056651d93e75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0604056651d93e75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0604056651d93e75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0604056651d93e75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0604056651d93e75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0604056651d93e75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0604056651d93e75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0604056651d93e75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0604056651d93e75)]
    fn rust_0604056651d93e75(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0604056651d93e75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0604056651d93e75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0604056651D93E75,
        GROUP_NAME,
        "count_rust_file_mysqltuner_perl_0604056651d93e75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0604056651d93e75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0604056651d93e75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0604056651d93e75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0604056651d93e75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0604056651d93e75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0604056651d93e75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0604056651d93e75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0604056651d93e75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0604056651d93e75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0604056651d93e75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0604056651d93e75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0604056651d93e75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0604056651d93e75)]
    fn reference_0604056651d93e75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0604056651d93e75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7947268769ad9280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7947268769AD9280,
        GROUP_NAME,
        "count_rust_os_version_s_min_7947268769ad9280"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7947268769ad9280)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7947268769ad9280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7947268769ad9280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7947268769ad9280)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7947268769ad9280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7947268769ad9280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7947268769ad9280)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7947268769ad9280)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7947268769ad9280)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7947268769ad9280)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7947268769ad9280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7947268769ad9280)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7947268769ad9280)]
    fn rust_7947268769ad9280(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7947268769ad9280"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7947268769ad9280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7947268769AD9280,
        GROUP_NAME,
        "count_rust_os_version_s_min_7947268769ad9280"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7947268769ad9280)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7947268769ad9280)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7947268769ad9280)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7947268769ad9280)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7947268769ad9280)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7947268769ad9280)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7947268769ad9280)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7947268769ad9280)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7947268769ad9280)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7947268769ad9280)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7947268769ad9280)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7947268769ad9280)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7947268769ad9280)]
    fn reference_7947268769ad9280(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7947268769ad9280"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2889022b6ec6a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2889022B6EC6A74,
        GROUP_NAME,
        "count_rust_a_s_href_b2889022b6ec6a74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2889022b6ec6a74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2889022b6ec6a74)]
    fn rust_b2889022b6ec6a74(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2889022b6ec6a74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2889022b6ec6a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2889022B6EC6A74,
        GROUP_NAME,
        "count_rust_a_s_href_b2889022b6ec6a74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2889022b6ec6a74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2889022b6ec6a74)]
    fn reference_b2889022b6ec6a74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2889022b6ec6a74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fad2ba335e0d541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FAD2BA335E0D541,
        GROUP_NAME,
        "count_rust_savepoint_s_does_not_2fad2ba335e0d541"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fad2ba335e0d541)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fad2ba335e0d541)]
    fn rust_2fad2ba335e0d541(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fad2ba335e0d541"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fad2ba335e0d541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FAD2BA335E0D541,
        GROUP_NAME,
        "count_rust_savepoint_s_does_not_2fad2ba335e0d541"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fad2ba335e0d541)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fad2ba335e0d541)]
    fn reference_2fad2ba335e0d541(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fad2ba335e0d541"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3416db242a711201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3416DB242A711201, GROUP_NAME, "count_rust_url_3416db242a711201")]
    #[bench::empty(args = (0usize), setup = setup_rust_3416db242a711201)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3416db242a711201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3416db242a711201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3416db242a711201)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3416db242a711201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3416db242a711201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3416db242a711201)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3416db242a711201)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3416db242a711201)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3416db242a711201)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3416db242a711201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3416db242a711201)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3416db242a711201)]
    fn rust_3416db242a711201(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3416db242a711201"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3416db242a711201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3416DB242A711201,
        GROUP_NAME,
        "count_rust_url_3416db242a711201"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3416db242a711201)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3416db242a711201)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3416db242a711201)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3416db242a711201)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3416db242a711201)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3416db242a711201)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3416db242a711201)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3416db242a711201)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3416db242a711201)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3416db242a711201)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3416db242a711201)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3416db242a711201)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3416db242a711201)]
    fn reference_3416db242a711201(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3416db242a711201"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dc82cc4d1b94344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DC82CC4D1B94344,
        GROUP_NAME,
        "count_rust_esi_comment_3dc82cc4d1b94344"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dc82cc4d1b94344)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dc82cc4d1b94344)]
    fn rust_3dc82cc4d1b94344(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dc82cc4d1b94344"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dc82cc4d1b94344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DC82CC4D1B94344,
        GROUP_NAME,
        "count_rust_esi_comment_3dc82cc4d1b94344"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dc82cc4d1b94344)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dc82cc4d1b94344)]
    fn reference_3dc82cc4d1b94344(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dc82cc4d1b94344"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b0c5c554fc817ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B0C5C554FC817FF,
        GROUP_NAME,
        "count_rust_plugins_w_5b0c5c554fc817ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b0c5c554fc817ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b0c5c554fc817ff)]
    fn rust_5b0c5c554fc817ff(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b0c5c554fc817ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b0c5c554fc817ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B0C5C554FC817FF,
        GROUP_NAME,
        "count_rust_plugins_w_5b0c5c554fc817ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b0c5c554fc817ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b0c5c554fc817ff)]
    fn reference_5b0c5c554fc817ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b0c5c554fc817ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67b6dd3e178bbccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67B6DD3E178BBCCF,
        GROUP_NAME,
        "count_rust_warning_parser_current_is_67b6dd3e178bbccf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67b6dd3e178bbccf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67b6dd3e178bbccf)]
    fn rust_67b6dd3e178bbccf(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67b6dd3e178bbccf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67b6dd3e178bbccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67B6DD3E178BBCCF,
        GROUP_NAME,
        "count_rust_warning_parser_current_is_67b6dd3e178bbccf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67b6dd3e178bbccf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67b6dd3e178bbccf)]
    fn reference_67b6dd3e178bbccf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67b6dd3e178bbccf"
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
                criterion::BenchmarkId::new(NATIVE_A193040E5850E65F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a193040e5850e65f(regime);
                    bencher.iter(|| native_a193040e5850e65f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A193040E5850E65F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a193040e5850e65f(regime);
                    bencher.iter(|| rust_a193040e5850e65f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A193040E5850E65F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a193040e5850e65f(regime);
                    bencher.iter(|| reference_a193040e5850e65f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81C1CD2A87142183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81c1cd2a87142183(regime);
                    bencher.iter(|| rust_81c1cd2a87142183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81C1CD2A87142183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81c1cd2a87142183(regime);
                    bencher.iter(|| reference_81c1cd2a87142183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_006889FCCBAD7BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_006889fccbad7bba(regime);
                    bencher.iter(|| native_006889fccbad7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_006889FCCBAD7BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_006889fccbad7bba(regime);
                    bencher.iter(|| rust_006889fccbad7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_006889FCCBAD7BBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_006889fccbad7bba(regime);
                    bencher.iter(|| reference_006889fccbad7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E612B5C78D223BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e612b5c78d223bf6(regime);
                    bencher.iter(|| rust_e612b5c78d223bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E612B5C78D223BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e612b5c78d223bf6(regime);
                    bencher.iter(|| reference_e612b5c78d223bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DD0D084242B45A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dd0d084242b45a6(regime);
                    bencher.iter(|| rust_0dd0d084242b45a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DD0D084242B45A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dd0d084242b45a6(regime);
                    bencher.iter(|| reference_0dd0d084242b45a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34D3746206F7B2C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34d3746206f7b2c4(regime);
                    bencher.iter(|| rust_34d3746206f7b2c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34D3746206F7B2C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34d3746206f7b2c4(regime);
                    bencher.iter(|| reference_34d3746206f7b2c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F45F60C5CD3A063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f45f60c5cd3a063(regime);
                    bencher.iter(|| rust_6f45f60c5cd3a063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F45F60C5CD3A063.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f45f60c5cd3a063(regime);
                    bencher.iter(|| reference_6f45f60c5cd3a063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC492950DEC7F11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc492950dec7f11(regime);
                    bencher.iter(|| rust_bdc492950dec7f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC492950DEC7F11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc492950dec7f11(regime);
                    bencher.iter(|| reference_bdc492950dec7f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6013728C6C12889.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6013728c6c12889(regime);
                    bencher.iter(|| rust_e6013728c6c12889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6013728C6C12889.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6013728c6c12889(regime);
                    bencher.iter(|| reference_e6013728c6c12889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F66B8B7A35612CC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f66b8b7a35612cc1(regime);
                    bencher.iter(|| rust_f66b8b7a35612cc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F66B8B7A35612CC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f66b8b7a35612cc1(regime);
                    bencher.iter(|| reference_f66b8b7a35612cc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04A699EAF27198F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04a699eaf27198f0(regime);
                    bencher.iter(|| rust_04a699eaf27198f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04A699EAF27198F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04a699eaf27198f0(regime);
                    bencher.iter(|| reference_04a699eaf27198f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54EDA71D94D16767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54eda71d94d16767(regime);
                    bencher.iter(|| native_54eda71d94d16767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54EDA71D94D16767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54eda71d94d16767(regime);
                    bencher.iter(|| rust_54eda71d94d16767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54EDA71D94D16767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54eda71d94d16767(regime);
                    bencher.iter(|| reference_54eda71d94d16767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE7E2B47A1FB9ADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee7e2b47a1fb9adb(regime);
                    bencher.iter(|| native_ee7e2b47a1fb9adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE7E2B47A1FB9ADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee7e2b47a1fb9adb(regime);
                    bencher.iter(|| rust_ee7e2b47a1fb9adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE7E2B47A1FB9ADB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee7e2b47a1fb9adb(regime);
                    bencher.iter(|| reference_ee7e2b47a1fb9adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698C9D259E19BD68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698c9d259e19bd68(regime);
                    bencher.iter(|| rust_698c9d259e19bd68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698C9D259E19BD68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698c9d259e19bd68(regime);
                    bencher.iter(|| reference_698c9d259e19bd68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A224DC2BE673A06A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a224dc2be673a06a(regime);
                    bencher.iter(|| rust_a224dc2be673a06a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A224DC2BE673A06A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a224dc2be673a06a(regime);
                    bencher.iter(|| reference_a224dc2be673a06a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0B4871D20CCEEF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0b4871d20cceef6(regime);
                    bencher.iter(|| rust_e0b4871d20cceef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0B4871D20CCEEF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0b4871d20cceef6(regime);
                    bencher.iter(|| reference_e0b4871d20cceef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DF78F2329E567CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1df78f2329e567cc(regime);
                    bencher.iter(|| rust_1df78f2329e567cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DF78F2329E567CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1df78f2329e567cc(regime);
                    bencher.iter(|| reference_1df78f2329e567cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABAE7990630D9C2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abae7990630d9c2d(regime);
                    bencher.iter(|| rust_abae7990630d9c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABAE7990630D9C2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abae7990630d9c2d(regime);
                    bencher.iter(|| reference_abae7990630d9c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A75C15A51319EE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a75c15a51319ee8(regime);
                    bencher.iter(|| rust_2a75c15a51319ee8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A75C15A51319EE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a75c15a51319ee8(regime);
                    bencher.iter(|| reference_2a75c15a51319ee8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE1E09466180B2F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe1e09466180b2f5(regime);
                    bencher.iter(|| rust_fe1e09466180b2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE1E09466180B2F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe1e09466180b2f5(regime);
                    bencher.iter(|| reference_fe1e09466180b2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF580166E10EBDCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf580166e10ebdcf(regime);
                    bencher.iter(|| native_bf580166e10ebdcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF580166E10EBDCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf580166e10ebdcf(regime);
                    bencher.iter(|| rust_bf580166e10ebdcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF580166E10EBDCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf580166e10ebdcf(regime);
                    bencher.iter(|| reference_bf580166e10ebdcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42C1A6192D71D02A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42c1a6192d71d02a(regime);
                    bencher.iter(|| rust_42c1a6192d71d02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42C1A6192D71D02A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42c1a6192d71d02a(regime);
                    bencher.iter(|| reference_42c1a6192d71d02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FED5329398B55A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fed5329398b55a4(regime);
                    bencher.iter(|| native_3fed5329398b55a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FED5329398B55A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fed5329398b55a4(regime);
                    bencher.iter(|| rust_3fed5329398b55a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FED5329398B55A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fed5329398b55a4(regime);
                    bencher.iter(|| reference_3fed5329398b55a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F26037B4C693A693.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f26037b4c693a693(regime);
                    bencher.iter(|| rust_f26037b4c693a693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F26037B4C693A693.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f26037b4c693a693(regime);
                    bencher.iter(|| reference_f26037b4c693a693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0604056651D93E75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0604056651d93e75(regime);
                    bencher.iter(|| native_0604056651d93e75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0604056651D93E75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0604056651d93e75(regime);
                    bencher.iter(|| rust_0604056651d93e75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0604056651D93E75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0604056651d93e75(regime);
                    bencher.iter(|| reference_0604056651d93e75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7947268769AD9280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7947268769ad9280(regime);
                    bencher.iter(|| rust_7947268769ad9280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7947268769AD9280.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7947268769ad9280(regime);
                    bencher.iter(|| reference_7947268769ad9280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2889022B6EC6A74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2889022b6ec6a74(regime);
                    bencher.iter(|| rust_b2889022b6ec6a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2889022B6EC6A74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2889022b6ec6a74(regime);
                    bencher.iter(|| reference_b2889022b6ec6a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FAD2BA335E0D541.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fad2ba335e0d541(regime);
                    bencher.iter(|| rust_2fad2ba335e0d541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FAD2BA335E0D541.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fad2ba335e0d541(regime);
                    bencher.iter(|| reference_2fad2ba335e0d541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3416DB242A711201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3416db242a711201(regime);
                    bencher.iter(|| rust_3416db242a711201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3416DB242A711201.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3416db242a711201(regime);
                    bencher.iter(|| reference_3416db242a711201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DC82CC4D1B94344.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dc82cc4d1b94344(regime);
                    bencher.iter(|| rust_3dc82cc4d1b94344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DC82CC4D1B94344.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dc82cc4d1b94344(regime);
                    bencher.iter(|| reference_3dc82cc4d1b94344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B0C5C554FC817FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b0c5c554fc817ff(regime);
                    bencher.iter(|| rust_5b0c5c554fc817ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B0C5C554FC817FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b0c5c554fc817ff(regime);
                    bencher.iter(|| reference_5b0c5c554fc817ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67B6DD3E178BBCCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67b6dd3e178bbccf(regime);
                    bencher.iter(|| rust_67b6dd3e178bbccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67B6DD3E178BBCCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67b6dd3e178bbccf(regime);
                    bencher.iter(|| reference_67b6dd3e178bbccf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A193040E5850E65F , RUST_A193040E5850E65F , REFERENCE_A193040E5850E65F , RUST_81C1CD2A87142183 , REFERENCE_81C1CD2A87142183 , NATIVE_006889FCCBAD7BBA , RUST_006889FCCBAD7BBA , REFERENCE_006889FCCBAD7BBA , RUST_E612B5C78D223BF6 , REFERENCE_E612B5C78D223BF6 , RUST_0DD0D084242B45A6 , REFERENCE_0DD0D084242B45A6 , RUST_34D3746206F7B2C4 , REFERENCE_34D3746206F7B2C4 , RUST_6F45F60C5CD3A063 , REFERENCE_6F45F60C5CD3A063 , RUST_BDC492950DEC7F11 , REFERENCE_BDC492950DEC7F11 , RUST_E6013728C6C12889 , REFERENCE_E6013728C6C12889 , RUST_F66B8B7A35612CC1 , REFERENCE_F66B8B7A35612CC1 , RUST_04A699EAF27198F0 , REFERENCE_04A699EAF27198F0 , NATIVE_54EDA71D94D16767 , RUST_54EDA71D94D16767 , REFERENCE_54EDA71D94D16767 , NATIVE_EE7E2B47A1FB9ADB , RUST_EE7E2B47A1FB9ADB , REFERENCE_EE7E2B47A1FB9ADB , RUST_698C9D259E19BD68 , REFERENCE_698C9D259E19BD68 , RUST_A224DC2BE673A06A , REFERENCE_A224DC2BE673A06A , RUST_E0B4871D20CCEEF6 , REFERENCE_E0B4871D20CCEEF6 , RUST_1DF78F2329E567CC , REFERENCE_1DF78F2329E567CC , RUST_ABAE7990630D9C2D , REFERENCE_ABAE7990630D9C2D , RUST_2A75C15A51319EE8 , REFERENCE_2A75C15A51319EE8 , RUST_FE1E09466180B2F5 , REFERENCE_FE1E09466180B2F5 , NATIVE_BF580166E10EBDCF , RUST_BF580166E10EBDCF , REFERENCE_BF580166E10EBDCF , RUST_42C1A6192D71D02A , REFERENCE_42C1A6192D71D02A , NATIVE_3FED5329398B55A4 , RUST_3FED5329398B55A4 , REFERENCE_3FED5329398B55A4 , RUST_F26037B4C693A693 , REFERENCE_F26037B4C693A693 , NATIVE_0604056651D93E75 , RUST_0604056651D93E75 , REFERENCE_0604056651D93E75 , RUST_7947268769AD9280 , REFERENCE_7947268769AD9280 , RUST_B2889022B6EC6A74 , REFERENCE_B2889022B6EC6A74 , RUST_2FAD2BA335E0D541 , REFERENCE_2FAD2BA335E0D541 , RUST_3416DB242A711201 , REFERENCE_3416DB242A711201 , RUST_3DC82CC4D1B94344 , REFERENCE_3DC82CC4D1B94344 , RUST_5B0C5C554FC817FF , REFERENCE_5B0C5C554FC817FF , RUST_67B6DD3E178BBCCF , REFERENCE_67B6DD3E178BBCCF] , } , } ,);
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
