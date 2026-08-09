//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_026";
regexity::regex!(Native0, "\\.php\\.php\\s*[\\x22\\']", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.php\\.php\\s*[\\x22\\']", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\(.*[ _]Alpha\\)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\(.*[ _]Alpha\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "define\\(\\s*['\"]GRAV_VERSION['\"]\\s*,\\s*['\"]([^'\"]+)['\"]\\s*\\);",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "define\\(\\s*['\"]GRAV_VERSION['\"]\\s*,\\s*['\"]([^'\"]+)['\"]\\s*\\);",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\(.*[ix0-9]86.*\\)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\(.*[ix0-9]86.*\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(.*[ _]Alpha.\\D", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(.*[ _]Alpha.\\D", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\{\\{<\\s*[^>]+\\s*>\\}\\}(.*?)\\{\\{<\\s*/[^>]+\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\{\\{<\\s*[^>]+\\s*>\\}\\}(.*?)\\{\\{<\\s*/[^>]+\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\{\\{<\\s*[^>]+\\s*>\\}\\}", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\{\\{<\\s*[^>]+\\s*>\\}\\}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\/Root.*\\r?\\n?.*startxref\\r?\\n?.*\\r?\\n?%%EOF",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\/Root.*\\r?\\n?.*startxref\\r?\\n?.*\\r?\\n?%%EOF",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "endstream.*\\r?\\n?endobj.*\\r?\\n?startxref",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "endstream.*\\r?\\n?endobj.*\\r?\\n?startxref",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<br\\s*/?>\\s*<br\\s*/?>", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<br\\s*/?>\\s*<br\\s*/?>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "<br\\s*/?>\\r?\\n?", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "<br\\s*/?>\\r?\\n?", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\(Version\\s*\\S", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\(Version\\s*\\S", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "mysql_version_eq\\(\\s*\\d", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "mysql_version_eq\\(\\s*\\d", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "BDAT\\s*\\D[^\\n\\r]*[\\n\\r][^\\n\\r]{100}",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "BDAT\\s*\\D[^\\n\\r]*[\\n\\r][^\\n\\r]{100}",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "plugin\\s*\\((.+?)\\)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "plugin\\s*\\((.+?)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<%\\s*\\$([a-z_]+)\\s*%>", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<%\\s*\\$([a-z_]+)\\s*%>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "'roundcube-version',\\s*'([0-9]+)'",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "'roundcube-version',\\s*'([0-9]+)'", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "class_alias\\(\\s*'([^']+)',", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "class_alias\\(\\s*'([^']+)',", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<body[^>]*>(.*?)</body>", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<body[^>]*>(.*?)</body>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "CrKey.*DeviceType/([^/]*)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "CrKey.*DeviceType/([^/]*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "<pre[^>]*>(.*)<\\/pre>", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "<pre[^>]*>(.*)<\\/pre>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "acad\\w*\\.lsp\\\"", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "acad\\w*\\.lsp\\\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\(.*changeset\\)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\(.*changeset\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "</tr>\\s*</tr>", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "</tr>\\s*</tr>", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "<figure[^>]*>", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "<figure[^>]*>", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "height=\"[^\"]*\"", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "height=\"[^\"]*\"", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "Fuchsia.*CrKey", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "Fuchsia.*CrKey", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "<p class=\"quickie-paragraph\">\\s*</p>",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "<p class=\"quickie-paragraph\">\\s*</p>",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<a [^>]*href", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<a [^>]*href", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "pages/\\d*/notes", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "pages/\\d*/notes", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "Installer failed with exit code:\\s*1603",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "Installer failed with exit code:\\s*1603",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\(.*import\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\(.*import\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6761usize,
        id: "bd2bb818b9ab3381",
        pattern: "\\.php\\.php\\s*[\\x22\\']",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/wordpress LearnDash plugin arbitrary file upload/wordpress_learnlash_plugin_arbitrary_file_upload.rules",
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
        index: 6489usize,
        id: "36bfb29cd983cba1",
        pattern: "\\(.*[ _]Alpha\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 13205usize,
        id: "e30aa30f4a60892a",
        pattern: "define\\(\\s*['\"]GRAV_VERSION['\"]\\s*,\\s*['\"]([^'\"]+)['\"]\\s*\\);",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Installer/Install.php",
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
        index: 6491usize,
        id: "d73b03e4c80fdc53",
        pattern: "\\(.*[ix0-9]86.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6488usize,
        id: "eeb3418541dc540c",
        pattern: "\\(.*[ _]Alpha.\\D",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 8515usize,
        id: "b4019b22784b952e",
        pattern: "\\{\\{<\\s*[^>]+\\s*>\\}\\}(.*?)\\{\\{<\\s*/[^>]+\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8514usize,
        id: "5d110a3c196ff8c0",
        pattern: "\\{\\{<\\s*[^>]+\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 6836usize,
        id: "e10a84f18209a3fd",
        pattern: "\\/Root.*\\r?\\n?.*startxref\\r?\\n?.*\\r?\\n?%%EOF",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13237usize,
        id: "08a8f8ad4443a119",
        pattern: "endstream.*\\r?\\n?endobj.*\\r?\\n?startxref",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4378usize,
        id: "55ad90b73145fba8",
        pattern: "<br\\s*/?>\\s*<br\\s*/?>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 4377usize,
        id: "ce4ae954eebefdc6",
        pattern: "<br\\s*/?>\\r?\\n?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/concerns/liquid_tag_helpers.rb",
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
        index: 6518usize,
        id: "85bbd8db2d39c845",
        pattern: "\\(Version\\s*\\S",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Glimmer.pm",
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
        index: 13572usize,
        id: "d7a4820fbb2d5ada",
        pattern: "mysql_version_eq\\(\\s*\\d",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/lts_autobump.pl",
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
        index: 4653usize,
        id: "fcb9e306254fc042",
        pattern: "BDAT\\s*\\D[^\\n\\r]*[\\n\\r][^\\n\\r]{100}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2017-16943/cve-2017-16943.rules",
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
        index: 13645usize,
        id: "6a4e530c96820d85",
        pattern: "plugin\\s*\\((.+?)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/mkupdates/listpromotable",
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
        index: 4237usize,
        id: "8d26ad2126552500",
        pattern: "<%\\s*\\$([a-z_]+)\\s*%>",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Profile/Base.pm",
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
        index: 483usize,
        id: "2acef88047624524",
        pattern: "'roundcube-version',\\s*'([0-9]+)'",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_install.php",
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
        index: 13151usize,
        id: "5f59930f7004f0c4",
        pattern: "class_alias\\(\\s*'([^']+)',",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/contrib/validate-deprecation-aliases.php",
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
        index: 4373usize,
        id: "a125f42afd418f5e",
        pattern: "<body[^>]*>(.*?)</body>",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/mail/BaseMailer.php",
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
        index: 4785usize,
        id: "3ba25897d1c7775e",
        pattern: "CrKey.*DeviceType/([^/]*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4444usize,
        id: "38ff6581f59611b1",
        pattern: "<pre[^>]*>(.*)<\\/pre>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 13046usize,
        id: "049a1c843a19489c",
        pattern: "acad\\w*\\.lsp\\\"",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_autocad_lsp_malware.yar",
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
        index: 6494usize,
        id: "06465bab10fd861c",
        pattern: "\\(.*changeset\\)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-archimport.perl",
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
        index: 4286usize,
        id: "182f859e87bdb6f8",
        pattern: "</tr>\\s*</tr>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 4392usize,
        id: "1e81df12913bb70f",
        pattern: "<figure[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/blocks/playlist.php",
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
        index: 13352usize,
        id: "23332b9d0ef82855",
        pattern: "height=\"[^\"]*\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/journey/gtg/transition_table.rb",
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
        index: 4849usize,
        id: "26effa374258978a",
        pattern: "Fuchsia.*CrKey",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4431usize,
        id: "2eeadd824f297efa",
        pattern: "<p class=\"quickie-paragraph\">\\s*</p>",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/article.rb",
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
        index: 4348usize,
        id: "3ce345501881cedd",
        pattern: "<a [^>]*href",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/comment.php",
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
        index: 13626usize,
        id: "68978af232dada30",
        pattern: "pages/\\d*/notes",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/abstract_controller/caching/fragments.rb",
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
        index: 4916usize,
        id: "7e94719e3674da1c",
        pattern: "Installer failed with exit code:\\s*1603",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 6495usize,
        id: "8c66cfbb5762090b",
        pattern: "\\(.*import\\)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-archimport.perl",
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
    fn setup_rust_bd2bb818b9ab3381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD2BB818B9AB3381,
        GROUP_NAME,
        "count_rust_php_php_s_x22_bd2bb818b9ab3381"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd2bb818b9ab3381)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd2bb818b9ab3381)]
    fn rust_bd2bb818b9ab3381(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd2bb818b9ab3381"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd2bb818b9ab3381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD2BB818B9AB3381,
        GROUP_NAME,
        "count_rust_php_php_s_x22_bd2bb818b9ab3381"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd2bb818b9ab3381)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd2bb818b9ab3381)]
    fn reference_bd2bb818b9ab3381(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd2bb818b9ab3381"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36bfb29cd983cba1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_36BFB29CD983CBA1, GROUP_NAME, "count_rust_alpha_36bfb29cd983cba1")]
    #[bench::empty(args = (0usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36bfb29cd983cba1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36bfb29cd983cba1)]
    fn rust_36bfb29cd983cba1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36bfb29cd983cba1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36bfb29cd983cba1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36BFB29CD983CBA1,
        GROUP_NAME,
        "count_rust_alpha_36bfb29cd983cba1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36bfb29cd983cba1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36bfb29cd983cba1)]
    fn reference_36bfb29cd983cba1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36bfb29cd983cba1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e30aa30f4a60892a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E30AA30F4A60892A,
        GROUP_NAME,
        "count_rust_define_s_grav_version_e30aa30f4a60892a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e30aa30f4a60892a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e30aa30f4a60892a)]
    fn rust_e30aa30f4a60892a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e30aa30f4a60892a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e30aa30f4a60892a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E30AA30F4A60892A,
        GROUP_NAME,
        "count_rust_define_s_grav_version_e30aa30f4a60892a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e30aa30f4a60892a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e30aa30f4a60892a)]
    fn reference_e30aa30f4a60892a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e30aa30f4a60892a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d73b03e4c80fdc53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D73B03E4C80FDC53,
        GROUP_NAME,
        "count_rust_ix0_9_86_d73b03e4c80fdc53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d73b03e4c80fdc53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d73b03e4c80fdc53)]
    fn rust_d73b03e4c80fdc53(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d73b03e4c80fdc53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d73b03e4c80fdc53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D73B03E4C80FDC53,
        GROUP_NAME,
        "count_rust_ix0_9_86_d73b03e4c80fdc53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d73b03e4c80fdc53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d73b03e4c80fdc53)]
    fn reference_d73b03e4c80fdc53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d73b03e4c80fdc53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eeb3418541dc540c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEB3418541DC540C,
        GROUP_NAME,
        "count_rust_alpha_d_eeb3418541dc540c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eeb3418541dc540c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eeb3418541dc540c)]
    fn rust_eeb3418541dc540c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eeb3418541dc540c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeb3418541dc540c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEB3418541DC540C,
        GROUP_NAME,
        "count_rust_alpha_d_eeb3418541dc540c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeb3418541dc540c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeb3418541dc540c)]
    fn reference_eeb3418541dc540c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeb3418541dc540c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4019b22784b952e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4019B22784B952E,
        GROUP_NAME,
        "count_pcre_s_s_s_s_b4019b22784b952e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4019b22784b952e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4019b22784b952e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4019b22784b952e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4019b22784b952e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4019b22784b952e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4019b22784b952e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4019b22784b952e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4019b22784b952e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4019b22784b952e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4019b22784b952e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4019b22784b952e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4019b22784b952e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4019b22784b952e)]
    fn native_b4019b22784b952e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4019b22784b952e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4019b22784b952e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4019B22784B952E,
        GROUP_NAME,
        "count_rust_s_s_s_s_b4019b22784b952e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4019b22784b952e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4019b22784b952e)]
    fn rust_b4019b22784b952e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4019b22784b952e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4019b22784b952e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4019B22784B952E,
        GROUP_NAME,
        "count_rust_s_s_s_s_b4019b22784b952e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4019b22784b952e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4019b22784b952e)]
    fn reference_b4019b22784b952e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4019b22784b952e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d110a3c196ff8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5D110A3C196FF8C0, GROUP_NAME, "count_rust_s_s_5d110a3c196ff8c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d110a3c196ff8c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d110a3c196ff8c0)]
    fn rust_5d110a3c196ff8c0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d110a3c196ff8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d110a3c196ff8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D110A3C196FF8C0,
        GROUP_NAME,
        "count_rust_s_s_5d110a3c196ff8c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d110a3c196ff8c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d110a3c196ff8c0)]
    fn reference_5d110a3c196ff8c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d110a3c196ff8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e10a84f18209a3fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E10A84F18209A3FD,
        GROUP_NAME,
        "count_rust_root_r_n_startxref_e10a84f18209a3fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e10a84f18209a3fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e10a84f18209a3fd)]
    fn rust_e10a84f18209a3fd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e10a84f18209a3fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e10a84f18209a3fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E10A84F18209A3FD,
        GROUP_NAME,
        "count_rust_root_r_n_startxref_e10a84f18209a3fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e10a84f18209a3fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e10a84f18209a3fd)]
    fn reference_e10a84f18209a3fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e10a84f18209a3fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08a8f8ad4443a119(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08A8F8AD4443A119,
        GROUP_NAME,
        "count_rust_endstream_r_n_endobj_08a8f8ad4443a119"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08a8f8ad4443a119)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08a8f8ad4443a119)]
    fn rust_08a8f8ad4443a119(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08a8f8ad4443a119"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08a8f8ad4443a119(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08A8F8AD4443A119,
        GROUP_NAME,
        "count_rust_endstream_r_n_endobj_08a8f8ad4443a119"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08a8f8ad4443a119)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08a8f8ad4443a119)]
    fn reference_08a8f8ad4443a119(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08a8f8ad4443a119"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55ad90b73145fba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55AD90B73145FBA8,
        GROUP_NAME,
        "count_rust_br_s_s_br_55ad90b73145fba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55ad90b73145fba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55ad90b73145fba8)]
    fn rust_55ad90b73145fba8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55ad90b73145fba8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55ad90b73145fba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55AD90B73145FBA8,
        GROUP_NAME,
        "count_rust_br_s_s_br_55ad90b73145fba8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55ad90b73145fba8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55ad90b73145fba8)]
    fn reference_55ad90b73145fba8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55ad90b73145fba8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce4ae954eebefdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE4AE954EEBEFDC6,
        GROUP_NAME,
        "count_rust_br_s_r_n_ce4ae954eebefdc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce4ae954eebefdc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce4ae954eebefdc6)]
    fn rust_ce4ae954eebefdc6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce4ae954eebefdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce4ae954eebefdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE4AE954EEBEFDC6,
        GROUP_NAME,
        "count_rust_br_s_r_n_ce4ae954eebefdc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce4ae954eebefdc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce4ae954eebefdc6)]
    fn reference_ce4ae954eebefdc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce4ae954eebefdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85bbd8db2d39c845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85BBD8DB2D39C845,
        GROUP_NAME,
        "count_rust_version_s_s_85bbd8db2d39c845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85bbd8db2d39c845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85bbd8db2d39c845)]
    fn rust_85bbd8db2d39c845(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85bbd8db2d39c845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85bbd8db2d39c845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85BBD8DB2D39C845,
        GROUP_NAME,
        "count_rust_version_s_s_85bbd8db2d39c845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85bbd8db2d39c845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85bbd8db2d39c845)]
    fn reference_85bbd8db2d39c845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85bbd8db2d39c845"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7a4820fbb2d5ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7A4820FBB2D5ADA,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_d7a4820fbb2d5ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7a4820fbb2d5ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7a4820fbb2d5ada)]
    fn rust_d7a4820fbb2d5ada(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7a4820fbb2d5ada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7a4820fbb2d5ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7A4820FBB2D5ADA,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_d7a4820fbb2d5ada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7a4820fbb2d5ada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7a4820fbb2d5ada)]
    fn reference_d7a4820fbb2d5ada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7a4820fbb2d5ada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcb9e306254fc042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCB9E306254FC042,
        GROUP_NAME,
        "count_rust_bdat_s_d_n_fcb9e306254fc042"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcb9e306254fc042)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcb9e306254fc042)]
    fn rust_fcb9e306254fc042(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcb9e306254fc042"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcb9e306254fc042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCB9E306254FC042,
        GROUP_NAME,
        "count_rust_bdat_s_d_n_fcb9e306254fc042"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcb9e306254fc042)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcb9e306254fc042)]
    fn reference_fcb9e306254fc042(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcb9e306254fc042"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a4e530c96820d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A4E530C96820D85,
        GROUP_NAME,
        "count_rust_plugin_s_6a4e530c96820d85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a4e530c96820d85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a4e530c96820d85)]
    fn rust_6a4e530c96820d85(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a4e530c96820d85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a4e530c96820d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A4E530C96820D85,
        GROUP_NAME,
        "count_rust_plugin_s_6a4e530c96820d85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a4e530c96820d85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a4e530c96820d85)]
    fn reference_6a4e530c96820d85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a4e530c96820d85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d26ad2126552500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D26AD2126552500,
        GROUP_NAME,
        "count_rust_s_a_z_s_8d26ad2126552500"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d26ad2126552500)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d26ad2126552500)]
    fn rust_8d26ad2126552500(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d26ad2126552500"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d26ad2126552500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D26AD2126552500,
        GROUP_NAME,
        "count_rust_s_a_z_s_8d26ad2126552500"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d26ad2126552500)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d26ad2126552500)]
    fn reference_8d26ad2126552500(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d26ad2126552500"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2acef88047624524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2ACEF88047624524,
        GROUP_NAME,
        "count_rust_roundcube_version_s_0_2acef88047624524"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2acef88047624524)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2acef88047624524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2acef88047624524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2acef88047624524)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2acef88047624524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2acef88047624524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2acef88047624524)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2acef88047624524)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2acef88047624524)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2acef88047624524)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2acef88047624524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2acef88047624524)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2acef88047624524)]
    fn rust_2acef88047624524(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2acef88047624524"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2acef88047624524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2ACEF88047624524,
        GROUP_NAME,
        "count_rust_roundcube_version_s_0_2acef88047624524"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2acef88047624524)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2acef88047624524)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2acef88047624524)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2acef88047624524)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2acef88047624524)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2acef88047624524)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2acef88047624524)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2acef88047624524)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2acef88047624524)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2acef88047624524)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2acef88047624524)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2acef88047624524)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2acef88047624524)]
    fn reference_2acef88047624524(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2acef88047624524"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f59930f7004f0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F59930F7004F0C4,
        GROUP_NAME,
        "count_rust_class_alias_s_5f59930f7004f0c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f59930f7004f0c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f59930f7004f0c4)]
    fn rust_5f59930f7004f0c4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f59930f7004f0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f59930f7004f0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F59930F7004F0C4,
        GROUP_NAME,
        "count_rust_class_alias_s_5f59930f7004f0c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f59930f7004f0c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f59930f7004f0c4)]
    fn reference_5f59930f7004f0c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f59930f7004f0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a125f42afd418f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A125F42AFD418F5E,
        GROUP_NAME,
        "count_rust_body_body_a125f42afd418f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a125f42afd418f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a125f42afd418f5e)]
    fn rust_a125f42afd418f5e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a125f42afd418f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a125f42afd418f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A125F42AFD418F5E,
        GROUP_NAME,
        "count_rust_body_body_a125f42afd418f5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a125f42afd418f5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a125f42afd418f5e)]
    fn reference_a125f42afd418f5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a125f42afd418f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ba25897d1c7775e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BA25897D1C7775E,
        GROUP_NAME,
        "count_rust_crkey_devicetype_3ba25897d1c7775e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ba25897d1c7775e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ba25897d1c7775e)]
    fn rust_3ba25897d1c7775e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ba25897d1c7775e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ba25897d1c7775e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BA25897D1C7775E,
        GROUP_NAME,
        "count_rust_crkey_devicetype_3ba25897d1c7775e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ba25897d1c7775e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ba25897d1c7775e)]
    fn reference_3ba25897d1c7775e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ba25897d1c7775e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38ff6581f59611b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38FF6581F59611B1,
        GROUP_NAME,
        "count_rust_pre_pre_38ff6581f59611b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38ff6581f59611b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38ff6581f59611b1)]
    fn rust_38ff6581f59611b1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38ff6581f59611b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38ff6581f59611b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38FF6581F59611B1,
        GROUP_NAME,
        "count_rust_pre_pre_38ff6581f59611b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38ff6581f59611b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38ff6581f59611b1)]
    fn reference_38ff6581f59611b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38ff6581f59611b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_049a1c843a19489c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_049A1C843A19489C,
        GROUP_NAME,
        "count_rust_acad_w_lsp_049a1c843a19489c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_049a1c843a19489c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_049a1c843a19489c)]
    fn rust_049a1c843a19489c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_049a1c843a19489c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_049a1c843a19489c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_049A1C843A19489C,
        GROUP_NAME,
        "count_rust_acad_w_lsp_049a1c843a19489c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_049a1c843a19489c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_049a1c843a19489c)]
    fn reference_049a1c843a19489c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_049a1c843a19489c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06465bab10fd861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06465BAB10FD861C,
        GROUP_NAME,
        "count_rust_changeset_06465bab10fd861c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06465bab10fd861c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06465bab10fd861c)]
    fn rust_06465bab10fd861c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06465bab10fd861c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06465bab10fd861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06465BAB10FD861C,
        GROUP_NAME,
        "count_rust_changeset_06465bab10fd861c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06465bab10fd861c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06465bab10fd861c)]
    fn reference_06465bab10fd861c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06465bab10fd861c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_182f859e87bdb6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_182F859E87BDB6F8,
        GROUP_NAME,
        "count_rust_tr_s_tr_182f859e87bdb6f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_182f859e87bdb6f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_182f859e87bdb6f8)]
    fn rust_182f859e87bdb6f8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_182f859e87bdb6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_182f859e87bdb6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_182F859E87BDB6F8,
        GROUP_NAME,
        "count_rust_tr_s_tr_182f859e87bdb6f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_182f859e87bdb6f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_182f859e87bdb6f8)]
    fn reference_182f859e87bdb6f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_182f859e87bdb6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e81df12913bb70f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E81DF12913BB70F,
        GROUP_NAME,
        "count_rust_figure_1e81df12913bb70f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e81df12913bb70f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e81df12913bb70f)]
    fn rust_1e81df12913bb70f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e81df12913bb70f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e81df12913bb70f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E81DF12913BB70F,
        GROUP_NAME,
        "count_rust_figure_1e81df12913bb70f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e81df12913bb70f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e81df12913bb70f)]
    fn reference_1e81df12913bb70f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e81df12913bb70f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23332b9d0ef82855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23332B9D0EF82855,
        GROUP_NAME,
        "count_rust_height_23332b9d0ef82855"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23332b9d0ef82855)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23332b9d0ef82855)]
    fn rust_23332b9d0ef82855(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23332b9d0ef82855"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23332b9d0ef82855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23332B9D0EF82855,
        GROUP_NAME,
        "count_rust_height_23332b9d0ef82855"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23332b9d0ef82855)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23332b9d0ef82855)]
    fn reference_23332b9d0ef82855(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23332b9d0ef82855"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26effa374258978a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26EFFA374258978A,
        GROUP_NAME,
        "count_rust_fuchsia_crkey_26effa374258978a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26effa374258978a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26effa374258978a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26effa374258978a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26effa374258978a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26effa374258978a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26effa374258978a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26effa374258978a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26effa374258978a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26effa374258978a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26effa374258978a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26effa374258978a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26effa374258978a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26effa374258978a)]
    fn rust_26effa374258978a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26effa374258978a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26effa374258978a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26EFFA374258978A,
        GROUP_NAME,
        "count_rust_fuchsia_crkey_26effa374258978a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26effa374258978a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26effa374258978a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26effa374258978a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26effa374258978a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26effa374258978a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26effa374258978a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26effa374258978a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26effa374258978a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26effa374258978a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26effa374258978a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26effa374258978a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26effa374258978a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26effa374258978a)]
    fn reference_26effa374258978a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26effa374258978a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eeadd824f297efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EEADD824F297EFA,
        GROUP_NAME,
        "count_rust_p_class_quickie_paragraph_2eeadd824f297efa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eeadd824f297efa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eeadd824f297efa)]
    fn rust_2eeadd824f297efa(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eeadd824f297efa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eeadd824f297efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EEADD824F297EFA,
        GROUP_NAME,
        "count_rust_p_class_quickie_paragraph_2eeadd824f297efa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eeadd824f297efa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eeadd824f297efa)]
    fn reference_2eeadd824f297efa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eeadd824f297efa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ce345501881cedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CE345501881CEDD,
        GROUP_NAME,
        "count_rust_a_href_3ce345501881cedd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ce345501881cedd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ce345501881cedd)]
    fn rust_3ce345501881cedd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ce345501881cedd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ce345501881cedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CE345501881CEDD,
        GROUP_NAME,
        "count_rust_a_href_3ce345501881cedd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ce345501881cedd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ce345501881cedd)]
    fn reference_3ce345501881cedd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ce345501881cedd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68978af232dada30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68978AF232DADA30,
        GROUP_NAME,
        "count_rust_pages_d_notes_68978af232dada30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68978af232dada30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68978af232dada30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68978af232dada30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68978af232dada30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68978af232dada30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68978af232dada30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68978af232dada30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68978af232dada30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68978af232dada30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68978af232dada30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68978af232dada30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68978af232dada30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68978af232dada30)]
    fn rust_68978af232dada30(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68978af232dada30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68978af232dada30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68978AF232DADA30,
        GROUP_NAME,
        "count_rust_pages_d_notes_68978af232dada30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68978af232dada30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68978af232dada30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68978af232dada30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68978af232dada30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68978af232dada30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68978af232dada30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68978af232dada30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68978af232dada30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68978af232dada30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68978af232dada30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68978af232dada30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68978af232dada30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68978af232dada30)]
    fn reference_68978af232dada30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68978af232dada30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e94719e3674da1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E94719E3674DA1C,
        GROUP_NAME,
        "count_rust_installer_failed_with_exit_7e94719e3674da1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e94719e3674da1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e94719e3674da1c)]
    fn rust_7e94719e3674da1c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e94719e3674da1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e94719e3674da1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E94719E3674DA1C,
        GROUP_NAME,
        "count_rust_installer_failed_with_exit_7e94719e3674da1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e94719e3674da1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e94719e3674da1c)]
    fn reference_7e94719e3674da1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e94719e3674da1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c66cfbb5762090b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C66CFBB5762090B,
        GROUP_NAME,
        "count_rust_import_8c66cfbb5762090b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c66cfbb5762090b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c66cfbb5762090b)]
    fn rust_8c66cfbb5762090b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c66cfbb5762090b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c66cfbb5762090b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C66CFBB5762090B,
        GROUP_NAME,
        "count_rust_import_8c66cfbb5762090b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c66cfbb5762090b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c66cfbb5762090b)]
    fn reference_8c66cfbb5762090b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c66cfbb5762090b"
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
                criterion::BenchmarkId::new(RUST_BD2BB818B9AB3381.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd2bb818b9ab3381(regime);
                    bencher.iter(|| rust_bd2bb818b9ab3381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD2BB818B9AB3381.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd2bb818b9ab3381(regime);
                    bencher.iter(|| reference_bd2bb818b9ab3381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36BFB29CD983CBA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36bfb29cd983cba1(regime);
                    bencher.iter(|| rust_36bfb29cd983cba1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36BFB29CD983CBA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36bfb29cd983cba1(regime);
                    bencher.iter(|| reference_36bfb29cd983cba1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E30AA30F4A60892A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e30aa30f4a60892a(regime);
                    bencher.iter(|| rust_e30aa30f4a60892a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E30AA30F4A60892A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e30aa30f4a60892a(regime);
                    bencher.iter(|| reference_e30aa30f4a60892a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D73B03E4C80FDC53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d73b03e4c80fdc53(regime);
                    bencher.iter(|| rust_d73b03e4c80fdc53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D73B03E4C80FDC53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d73b03e4c80fdc53(regime);
                    bencher.iter(|| reference_d73b03e4c80fdc53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEB3418541DC540C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eeb3418541dc540c(regime);
                    bencher.iter(|| rust_eeb3418541dc540c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEB3418541DC540C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeb3418541dc540c(regime);
                    bencher.iter(|| reference_eeb3418541dc540c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4019B22784B952E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4019b22784b952e(regime);
                    bencher.iter(|| native_b4019b22784b952e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4019B22784B952E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4019b22784b952e(regime);
                    bencher.iter(|| rust_b4019b22784b952e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4019B22784B952E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4019b22784b952e(regime);
                    bencher.iter(|| reference_b4019b22784b952e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D110A3C196FF8C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d110a3c196ff8c0(regime);
                    bencher.iter(|| rust_5d110a3c196ff8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D110A3C196FF8C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d110a3c196ff8c0(regime);
                    bencher.iter(|| reference_5d110a3c196ff8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E10A84F18209A3FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e10a84f18209a3fd(regime);
                    bencher.iter(|| rust_e10a84f18209a3fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E10A84F18209A3FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e10a84f18209a3fd(regime);
                    bencher.iter(|| reference_e10a84f18209a3fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08A8F8AD4443A119.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08a8f8ad4443a119(regime);
                    bencher.iter(|| rust_08a8f8ad4443a119(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08A8F8AD4443A119.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08a8f8ad4443a119(regime);
                    bencher.iter(|| reference_08a8f8ad4443a119(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55AD90B73145FBA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55ad90b73145fba8(regime);
                    bencher.iter(|| rust_55ad90b73145fba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55AD90B73145FBA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55ad90b73145fba8(regime);
                    bencher.iter(|| reference_55ad90b73145fba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE4AE954EEBEFDC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce4ae954eebefdc6(regime);
                    bencher.iter(|| rust_ce4ae954eebefdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE4AE954EEBEFDC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce4ae954eebefdc6(regime);
                    bencher.iter(|| reference_ce4ae954eebefdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85BBD8DB2D39C845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85bbd8db2d39c845(regime);
                    bencher.iter(|| rust_85bbd8db2d39c845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85BBD8DB2D39C845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85bbd8db2d39c845(regime);
                    bencher.iter(|| reference_85bbd8db2d39c845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7A4820FBB2D5ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7a4820fbb2d5ada(regime);
                    bencher.iter(|| rust_d7a4820fbb2d5ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7A4820FBB2D5ADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7a4820fbb2d5ada(regime);
                    bencher.iter(|| reference_d7a4820fbb2d5ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCB9E306254FC042.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcb9e306254fc042(regime);
                    bencher.iter(|| rust_fcb9e306254fc042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCB9E306254FC042.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcb9e306254fc042(regime);
                    bencher.iter(|| reference_fcb9e306254fc042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A4E530C96820D85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a4e530c96820d85(regime);
                    bencher.iter(|| rust_6a4e530c96820d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A4E530C96820D85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a4e530c96820d85(regime);
                    bencher.iter(|| reference_6a4e530c96820d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D26AD2126552500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d26ad2126552500(regime);
                    bencher.iter(|| rust_8d26ad2126552500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D26AD2126552500.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d26ad2126552500(regime);
                    bencher.iter(|| reference_8d26ad2126552500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2ACEF88047624524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2acef88047624524(regime);
                    bencher.iter(|| rust_2acef88047624524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2ACEF88047624524.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2acef88047624524(regime);
                    bencher.iter(|| reference_2acef88047624524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F59930F7004F0C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f59930f7004f0c4(regime);
                    bencher.iter(|| rust_5f59930f7004f0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F59930F7004F0C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f59930f7004f0c4(regime);
                    bencher.iter(|| reference_5f59930f7004f0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A125F42AFD418F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a125f42afd418f5e(regime);
                    bencher.iter(|| rust_a125f42afd418f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A125F42AFD418F5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a125f42afd418f5e(regime);
                    bencher.iter(|| reference_a125f42afd418f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BA25897D1C7775E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ba25897d1c7775e(regime);
                    bencher.iter(|| rust_3ba25897d1c7775e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BA25897D1C7775E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ba25897d1c7775e(regime);
                    bencher.iter(|| reference_3ba25897d1c7775e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38FF6581F59611B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38ff6581f59611b1(regime);
                    bencher.iter(|| rust_38ff6581f59611b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38FF6581F59611B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38ff6581f59611b1(regime);
                    bencher.iter(|| reference_38ff6581f59611b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_049A1C843A19489C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_049a1c843a19489c(regime);
                    bencher.iter(|| rust_049a1c843a19489c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_049A1C843A19489C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_049a1c843a19489c(regime);
                    bencher.iter(|| reference_049a1c843a19489c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06465BAB10FD861C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06465bab10fd861c(regime);
                    bencher.iter(|| rust_06465bab10fd861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06465BAB10FD861C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06465bab10fd861c(regime);
                    bencher.iter(|| reference_06465bab10fd861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_182F859E87BDB6F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_182f859e87bdb6f8(regime);
                    bencher.iter(|| rust_182f859e87bdb6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_182F859E87BDB6F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_182f859e87bdb6f8(regime);
                    bencher.iter(|| reference_182f859e87bdb6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E81DF12913BB70F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e81df12913bb70f(regime);
                    bencher.iter(|| rust_1e81df12913bb70f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E81DF12913BB70F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e81df12913bb70f(regime);
                    bencher.iter(|| reference_1e81df12913bb70f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23332B9D0EF82855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23332b9d0ef82855(regime);
                    bencher.iter(|| rust_23332b9d0ef82855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23332B9D0EF82855.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23332b9d0ef82855(regime);
                    bencher.iter(|| reference_23332b9d0ef82855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26EFFA374258978A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26effa374258978a(regime);
                    bencher.iter(|| rust_26effa374258978a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26EFFA374258978A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26effa374258978a(regime);
                    bencher.iter(|| reference_26effa374258978a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EEADD824F297EFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eeadd824f297efa(regime);
                    bencher.iter(|| rust_2eeadd824f297efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EEADD824F297EFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eeadd824f297efa(regime);
                    bencher.iter(|| reference_2eeadd824f297efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CE345501881CEDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ce345501881cedd(regime);
                    bencher.iter(|| rust_3ce345501881cedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CE345501881CEDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ce345501881cedd(regime);
                    bencher.iter(|| reference_3ce345501881cedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68978AF232DADA30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68978af232dada30(regime);
                    bencher.iter(|| rust_68978af232dada30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68978AF232DADA30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68978af232dada30(regime);
                    bencher.iter(|| reference_68978af232dada30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E94719E3674DA1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e94719e3674da1c(regime);
                    bencher.iter(|| rust_7e94719e3674da1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E94719E3674DA1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e94719e3674da1c(regime);
                    bencher.iter(|| reference_7e94719e3674da1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C66CFBB5762090B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c66cfbb5762090b(regime);
                    bencher.iter(|| rust_8c66cfbb5762090b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C66CFBB5762090B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c66cfbb5762090b(regime);
                    bencher.iter(|| reference_8c66cfbb5762090b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_BD2BB818B9AB3381 , REFERENCE_BD2BB818B9AB3381 , RUST_36BFB29CD983CBA1 , REFERENCE_36BFB29CD983CBA1 , RUST_E30AA30F4A60892A , REFERENCE_E30AA30F4A60892A , RUST_D73B03E4C80FDC53 , REFERENCE_D73B03E4C80FDC53 , RUST_EEB3418541DC540C , REFERENCE_EEB3418541DC540C , NATIVE_B4019B22784B952E , RUST_B4019B22784B952E , REFERENCE_B4019B22784B952E , RUST_5D110A3C196FF8C0 , REFERENCE_5D110A3C196FF8C0 , RUST_E10A84F18209A3FD , REFERENCE_E10A84F18209A3FD , RUST_08A8F8AD4443A119 , REFERENCE_08A8F8AD4443A119 , RUST_55AD90B73145FBA8 , REFERENCE_55AD90B73145FBA8 , RUST_CE4AE954EEBEFDC6 , REFERENCE_CE4AE954EEBEFDC6 , RUST_85BBD8DB2D39C845 , REFERENCE_85BBD8DB2D39C845 , RUST_D7A4820FBB2D5ADA , REFERENCE_D7A4820FBB2D5ADA , RUST_FCB9E306254FC042 , REFERENCE_FCB9E306254FC042 , RUST_6A4E530C96820D85 , REFERENCE_6A4E530C96820D85 , RUST_8D26AD2126552500 , REFERENCE_8D26AD2126552500 , RUST_2ACEF88047624524 , REFERENCE_2ACEF88047624524 , RUST_5F59930F7004F0C4 , REFERENCE_5F59930F7004F0C4 , RUST_A125F42AFD418F5E , REFERENCE_A125F42AFD418F5E , RUST_3BA25897D1C7775E , REFERENCE_3BA25897D1C7775E , RUST_38FF6581F59611B1 , REFERENCE_38FF6581F59611B1 , RUST_049A1C843A19489C , REFERENCE_049A1C843A19489C , RUST_06465BAB10FD861C , REFERENCE_06465BAB10FD861C , RUST_182F859E87BDB6F8 , REFERENCE_182F859E87BDB6F8 , RUST_1E81DF12913BB70F , REFERENCE_1E81DF12913BB70F , RUST_23332B9D0EF82855 , REFERENCE_23332B9D0EF82855 , RUST_26EFFA374258978A , REFERENCE_26EFFA374258978A , RUST_2EEADD824F297EFA , REFERENCE_2EEADD824F297EFA , RUST_3CE345501881CEDD , REFERENCE_3CE345501881CEDD , RUST_68978AF232DADA30 , REFERENCE_68978AF232DADA30 , RUST_7E94719E3674DA1C , REFERENCE_7E94719E3674DA1C , RUST_8C66CFBB5762090B , REFERENCE_8C66CFBB5762090B] , } , } ,);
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
