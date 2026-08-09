//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_012";
regexity::regex!(
    Native0,
    "<?php\\s*\\/\\/\\s*lint\\s*([^\\d\\s]+)\\s*([^\\s]+)\\s*",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "<?php\\s*\\/\\/\\s*lint\\s*([^\\d\\s]+)\\s*([^\\s]+)\\s*",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<?php.\\@eval\\(\\$_POST.", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<?php.\\@eval\\(\\$_POST.", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\W\\w+\\s+\\s\\\".+\\\"", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\W\\w+\\s+\\s\\\".+\\\"", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\x80-\\xFF].*@", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\x80-\\xFF].*@", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s *[,\\s] \\s*", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s *[,\\s] \\s*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\w[\\w.-]{0,127}", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\w[\\w.-]{0,127}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[^\\\\]\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[^\\\\]\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^\\\\]\\{(\\d*),?(\\d*?)\\}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^\\\\]\\{(\\d*),?(\\d*?)\\}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\sGIONEE[-\\s_](\\w*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\sGIONEE[-\\s_](\\w*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "linkgit:((.*?)\\[(\\d)\\])", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "linkgit:((.*?)\\[(\\d)\\])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\$([A-Z][a-z]+):[^\\$]+\\$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\$([A-Z][a-z]+):[^\\$]+\\$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.([a-zA-Z_]\\w*)\\s*\\(", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.([a-zA-Z_]\\w*)\\s*\\(", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\{\\{([A-Za-z_][\\w.]*)\\}\\}", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\{\\{([A-Za-z_][\\w.]*)\\}\\}", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "<([^\\s]+?://[^\\s]+?)>", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "<([^\\s]+?://[^\\s]+?)>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, ":([\\w\\-+]+(?::t\\d)?):", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, ":([\\w\\-+]+(?::t\\d)?):", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.v(\\d+[a-z]?)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.v(\\d+[a-z]?)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "@([^\\s]+\\.[a-z0-9-]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "@([^\\s]+\\.[a-z0-9-]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "/([^/]+/[^/]+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "/([^/]+/[^/]+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "timeout=(\\d+\\.\\d+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "timeout=(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Red Hat Enterprise Linux CoreOS (\\d+\\.\\d+)[-.\\d]*",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Red Hat Enterprise Linux CoreOS (\\d+\\.\\d+)[-.\\d]*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "git version (\\d+\\.\\d+.\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "git version (\\d+\\.\\d+.\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\n## \\[(\\d+\\.\\d+\\.\\d+)]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\n## \\[(\\d+\\.\\d+\\.\\d+)]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "<li>(\\s*(?:<p>)?)\\[([ xX])\\]\\s+",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "<li>(\\s*(?:<p>)?)\\[([ xX])\\]\\s+",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "undefined class/module ([\\w:]*\\w)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "undefined class/module ([\\w:]*\\w)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\)(\\d*\\.\\d+)\\)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\)(\\d*\\.\\d+)\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "/\\*(.*\\[VARIABLE[0-9]*\\].*)\\*/",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "/\\*(.*\\[VARIABLE[0-9]*\\].*)\\*/", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Battery: (-?\\d*)%, ((.*)charging) \\((-?\\d*)% ([^ ]*) ",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Battery: (-?\\d*)%, ((.*)charging) \\((-?\\d*)% ([^ ]*) ",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<p>(<li.+?)</p>", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<p>(<li.+?)</p>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "targetp (v[\\d\\.]+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "targetp (v[\\d\\.]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " Build/(RK\\d+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " Build/(RK\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\\\(V6_\\d+)\\\\", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\\\(V6_\\d+)\\\\", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4290usize,
        id: "ca07d1a7d189cfb8",
        pattern: "<?php\\s*\\/\\/\\s*lint\\s*([^\\d\\s]+)\\s*([^\\s]+)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Testing/TypeInferenceTestCase.php",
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
        index: 4289usize,
        id: "7eaa999f818c3a43",
        pattern: "<?php.\\@eval\\(\\$_POST.",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_webshell_chinachopper.yar",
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
        index: 7311usize,
        id: "654ff9e7528b49c6",
        pattern: "\\W\\w+\\s+\\s\\\".+\\\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_APT19_CVE-2017-0199.yar",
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
        index: 6186usize,
        id: "9567d28508454f75",
        pattern: "[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/ExpressionLanguage/Lexer.php",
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
        index: 5841usize,
        id: "b2e880e66ce56658",
        pattern: "[\\x80-\\xFF].*@",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Address.php",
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
        index: 8148usize,
        id: "3aa4b028b7d8b06a",
        pattern: "\\s *[,\\s] \\s*",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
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
        index: 8396usize,
        id: "3d055c58d903771a",
        pattern: "\\w[\\w.-]{0,127}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 5976usize,
        id: "30bf06f6fcfd9600",
        pattern: "[^\\\\]\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Zend/Sniffs/NamingConventions/ValidVariableNameSniff.php",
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
        index: 5980usize,
        id: "1bb26d3af22dea43",
        pattern: "[^\\\\]\\{(\\d*),?(\\d*?)\\}",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/lint-rules-from-freqs",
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
        index: 8339usize,
        id: "b1468199d5a5bd02",
        pattern: "\\sGIONEE[-\\s_](\\w*)",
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
        index: 13519usize,
        id: "58c0e2d9048a5f55",
        pattern: "linkgit:((.*?)\\[(\\d)\\])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/Documentation/lint-gitlink.perl",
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
        index: 6253usize,
        id: "b66547a3788364fe",
        pattern: "\\$([A-Z][a-z]+):[^\\$]+\\$",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsexportcommit.perl",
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
        index: 6628usize,
        id: "9b75feb3306b9e63",
        pattern: "\\.([a-zA-Z_]\\w*)\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 8506usize,
        id: "e761c7b154826ec8",
        pattern: "\\{\\{([A-Za-z_][\\w.]*)\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/install_steps.rb",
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
        index: 4256usize,
        id: "b7e6042d6ccf755c",
        pattern: "<([^\\s]+?://[^\\s]+?)>",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cli/parser.rb",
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
        index: 3715usize,
        id: "171c8928393ac64d",
        pattern: ":([\\w\\-+]+(?::t\\d)?):",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/models/emoji.rb",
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
        index: 6778usize,
        id: "129d894a06a4693c",
        pattern: "\\.v(\\d+[a-z]?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 4532usize,
        id: "952f243f9f5261ac",
        pattern: "@([^\\s]+\\.[a-z0-9-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
        index: 3577usize,
        id: "9f4ca07fd04252d8",
        pattern: "/([^/]+/[^/]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 13810usize,
        id: "ca6f392812681f34",
        pattern: "timeout=(\\d+\\.\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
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
        index: 5114usize,
        id: "721770eff3c49007",
        pattern: "Red Hat Enterprise Linux CoreOS (\\d+\\.\\d+)[-.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 13324usize,
        id: "fd5728e9278353fb",
        pattern: "git version (\\d+\\.\\d+.\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/git.rb",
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
        index: 8060usize,
        id: "667f082567e81c7f",
        pattern: "\\n## \\[(\\d+\\.\\d+\\.\\d+)]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Controllers/ChangeLogController.php",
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
        index: 4411usize,
        id: "03c7d5f6d2afebac",
        pattern: "<li>(\\s*(?:<p>)?)\\[([ xX])\\]\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
        index: 13836usize,
        id: "32f606ec5214d7e7",
        pattern: "undefined class/module ([\\w:]*\\w)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/middleware/session/abstract_store.rb",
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
        index: 6551usize,
        id: "394da97cea3ef239",
        pattern: "\\)(\\d*\\.\\d+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
        index: 3605usize,
        id: "bff0c5fe1f5bbfce",
        pattern: "/\\*(.*\\[VARIABLE[0-9]*\\].*)\\*/",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Bookmarks/Bookmark.php",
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
        index: 4660usize,
        id: "f65ace1eecfcd67a",
        pattern: "Battery: (-?\\d*)%, ((.*)charging) \\((-?\\d*)% ([^ ]*) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_apm.c",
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
        index: 4433usize,
        id: "9867c31ed802af36",
        pattern: "<p>(<li.+?)</p>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 13799usize,
        id: "e1c07551592602e4",
        pattern: "targetp (v[\\d\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/TargetP.pm",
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
        index: 142usize,
        id: "f075ac27b64eb93d",
        pattern: " Build/(RK\\d+)",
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
        index: 7474usize,
        id: "9e9a519bee386470",
        pattern: "\\\\(V6_\\d+)\\\\",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
    fn setup_native_ca07d1a7d189cfb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA07D1A7D189CFB8,
        GROUP_NAME,
        "count_pcre_php_s_s_lint_ca07d1a7d189cfb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca07d1a7d189cfb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca07d1a7d189cfb8)]
    fn native_ca07d1a7d189cfb8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca07d1a7d189cfb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca07d1a7d189cfb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA07D1A7D189CFB8,
        GROUP_NAME,
        "count_rust_php_s_s_lint_ca07d1a7d189cfb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca07d1a7d189cfb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca07d1a7d189cfb8)]
    fn rust_ca07d1a7d189cfb8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca07d1a7d189cfb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca07d1a7d189cfb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA07D1A7D189CFB8,
        GROUP_NAME,
        "count_rust_php_s_s_lint_ca07d1a7d189cfb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca07d1a7d189cfb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca07d1a7d189cfb8)]
    fn reference_ca07d1a7d189cfb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca07d1a7d189cfb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eaa999f818c3a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EAA999F818C3A43,
        GROUP_NAME,
        "count_rust_php_eval_post_7eaa999f818c3a43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eaa999f818c3a43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eaa999f818c3a43)]
    fn rust_7eaa999f818c3a43(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eaa999f818c3a43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eaa999f818c3a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EAA999F818C3A43,
        GROUP_NAME,
        "count_rust_php_eval_post_7eaa999f818c3a43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eaa999f818c3a43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eaa999f818c3a43)]
    fn reference_7eaa999f818c3a43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eaa999f818c3a43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_654ff9e7528b49c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_654FF9E7528B49C6,
        GROUP_NAME,
        "count_rust_w_w_s_s_654ff9e7528b49c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_654ff9e7528b49c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_654ff9e7528b49c6)]
    fn rust_654ff9e7528b49c6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_654ff9e7528b49c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_654ff9e7528b49c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_654FF9E7528B49C6,
        GROUP_NAME,
        "count_rust_w_w_s_s_654ff9e7528b49c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_654ff9e7528b49c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_654ff9e7528b49c6)]
    fn reference_654ff9e7528b49c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_654ff9e7528b49c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9567d28508454f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9567D28508454F75,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_9567d28508454f75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9567d28508454f75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9567d28508454f75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9567d28508454f75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9567d28508454f75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9567d28508454f75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9567d28508454f75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9567d28508454f75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9567d28508454f75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9567d28508454f75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9567d28508454f75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9567d28508454f75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9567d28508454f75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9567d28508454f75)]
    fn rust_9567d28508454f75(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9567d28508454f75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9567d28508454f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9567D28508454F75,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_9567d28508454f75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9567d28508454f75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9567d28508454f75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9567d28508454f75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9567d28508454f75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9567d28508454f75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9567d28508454f75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9567d28508454f75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9567d28508454f75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9567d28508454f75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9567d28508454f75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9567d28508454f75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9567d28508454f75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9567d28508454f75)]
    fn reference_9567d28508454f75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9567d28508454f75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2e880e66ce56658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2E880E66CE56658,
        GROUP_NAME,
        "count_rust_x80_xff_b2e880e66ce56658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2e880e66ce56658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2e880e66ce56658)]
    fn rust_b2e880e66ce56658(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2e880e66ce56658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2e880e66ce56658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2E880E66CE56658,
        GROUP_NAME,
        "count_rust_x80_xff_b2e880e66ce56658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2e880e66ce56658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2e880e66ce56658)]
    fn reference_b2e880e66ce56658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2e880e66ce56658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3aa4b028b7d8b06a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3AA4B028B7D8B06A, GROUP_NAME, "count_rust_s_s_s_3aa4b028b7d8b06a")]
    #[bench::empty(args = (0usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3aa4b028b7d8b06a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3aa4b028b7d8b06a)]
    fn rust_3aa4b028b7d8b06a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3aa4b028b7d8b06a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aa4b028b7d8b06a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AA4B028B7D8B06A,
        GROUP_NAME,
        "count_rust_s_s_s_3aa4b028b7d8b06a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aa4b028b7d8b06a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aa4b028b7d8b06a)]
    fn reference_3aa4b028b7d8b06a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aa4b028b7d8b06a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d055c58d903771a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D055C58D903771A,
        GROUP_NAME,
        "count_rust_w_w_0_127_3d055c58d903771a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d055c58d903771a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d055c58d903771a)]
    fn rust_3d055c58d903771a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d055c58d903771a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d055c58d903771a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D055C58D903771A,
        GROUP_NAME,
        "count_rust_w_w_0_127_3d055c58d903771a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d055c58d903771a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d055c58d903771a)]
    fn reference_3d055c58d903771a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d055c58d903771a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30bf06f6fcfd9600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30BF06F6FCFD9600,
        GROUP_NAME,
        "count_pcre_a_za_z_x7f_30bf06f6fcfd9600"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::space_run(args = (8usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::alternating(args = (10usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30bf06f6fcfd9600)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30bf06f6fcfd9600)]
    fn native_30bf06f6fcfd9600(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30bf06f6fcfd9600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30bf06f6fcfd9600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30BF06F6FCFD9600,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_30bf06f6fcfd9600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30bf06f6fcfd9600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30bf06f6fcfd9600)]
    fn rust_30bf06f6fcfd9600(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30bf06f6fcfd9600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30bf06f6fcfd9600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30BF06F6FCFD9600,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_30bf06f6fcfd9600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30bf06f6fcfd9600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30bf06f6fcfd9600)]
    fn reference_30bf06f6fcfd9600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30bf06f6fcfd9600"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bb26d3af22dea43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1BB26D3AF22DEA43, GROUP_NAME, "count_pcre_d_d_1bb26d3af22dea43")]
    #[bench::empty(args = (0usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bb26d3af22dea43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bb26d3af22dea43)]
    fn native_1bb26d3af22dea43(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bb26d3af22dea43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bb26d3af22dea43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BB26D3AF22DEA43, GROUP_NAME, "count_rust_d_d_1bb26d3af22dea43")]
    #[bench::empty(args = (0usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bb26d3af22dea43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bb26d3af22dea43)]
    fn rust_1bb26d3af22dea43(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bb26d3af22dea43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bb26d3af22dea43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BB26D3AF22DEA43,
        GROUP_NAME,
        "count_rust_d_d_1bb26d3af22dea43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bb26d3af22dea43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bb26d3af22dea43)]
    fn reference_1bb26d3af22dea43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bb26d3af22dea43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1468199d5a5bd02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1468199D5A5BD02,
        GROUP_NAME,
        "count_pcre_sgionee_s_w_b1468199d5a5bd02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1468199d5a5bd02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1468199d5a5bd02)]
    fn native_b1468199d5a5bd02(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1468199d5a5bd02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1468199d5a5bd02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1468199D5A5BD02,
        GROUP_NAME,
        "count_rust_sgionee_s_w_b1468199d5a5bd02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1468199d5a5bd02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1468199d5a5bd02)]
    fn rust_b1468199d5a5bd02(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1468199d5a5bd02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1468199d5a5bd02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1468199D5A5BD02,
        GROUP_NAME,
        "count_rust_sgionee_s_w_b1468199d5a5bd02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1468199d5a5bd02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1468199d5a5bd02)]
    fn reference_b1468199d5a5bd02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1468199d5a5bd02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58c0e2d9048a5f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58C0E2D9048A5F55,
        GROUP_NAME,
        "count_pcre_linkgit_d_58c0e2d9048a5f55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::space_run(args = (8usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::alternating(args = (10usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58c0e2d9048a5f55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58c0e2d9048a5f55)]
    fn native_58c0e2d9048a5f55(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58c0e2d9048a5f55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58c0e2d9048a5f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58C0E2D9048A5F55,
        GROUP_NAME,
        "count_rust_linkgit_d_58c0e2d9048a5f55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58c0e2d9048a5f55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58c0e2d9048a5f55)]
    fn rust_58c0e2d9048a5f55(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58c0e2d9048a5f55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58c0e2d9048a5f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58C0E2D9048A5F55,
        GROUP_NAME,
        "count_rust_linkgit_d_58c0e2d9048a5f55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58c0e2d9048a5f55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58c0e2d9048a5f55)]
    fn reference_58c0e2d9048a5f55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58c0e2d9048a5f55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b66547a3788364fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B66547A3788364FE,
        GROUP_NAME,
        "count_pcre_a_z_a_z_b66547a3788364fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b66547a3788364fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b66547a3788364fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b66547a3788364fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b66547a3788364fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b66547a3788364fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b66547a3788364fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b66547a3788364fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b66547a3788364fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_b66547a3788364fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b66547a3788364fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_b66547a3788364fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b66547a3788364fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b66547a3788364fe)]
    fn native_b66547a3788364fe(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b66547a3788364fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b66547a3788364fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B66547A3788364FE,
        GROUP_NAME,
        "count_rust_a_z_a_z_b66547a3788364fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b66547a3788364fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b66547a3788364fe)]
    fn rust_b66547a3788364fe(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b66547a3788364fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b66547a3788364fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B66547A3788364FE,
        GROUP_NAME,
        "count_rust_a_z_a_z_b66547a3788364fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b66547a3788364fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b66547a3788364fe)]
    fn reference_b66547a3788364fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b66547a3788364fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b75feb3306b9e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B75FEB3306B9E63,
        GROUP_NAME,
        "count_pcre_a_za_z_w_9b75feb3306b9e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b75feb3306b9e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b75feb3306b9e63)]
    fn native_9b75feb3306b9e63(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b75feb3306b9e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b75feb3306b9e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B75FEB3306B9E63,
        GROUP_NAME,
        "count_rust_a_za_z_w_9b75feb3306b9e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b75feb3306b9e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b75feb3306b9e63)]
    fn rust_9b75feb3306b9e63(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b75feb3306b9e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b75feb3306b9e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B75FEB3306B9E63,
        GROUP_NAME,
        "count_rust_a_za_z_w_9b75feb3306b9e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b75feb3306b9e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b75feb3306b9e63)]
    fn reference_9b75feb3306b9e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b75feb3306b9e63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e761c7b154826ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E761C7B154826EC8,
        GROUP_NAME,
        "count_pcre_a_za_z_w_e761c7b154826ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e761c7b154826ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e761c7b154826ec8)]
    fn native_e761c7b154826ec8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e761c7b154826ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e761c7b154826ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E761C7B154826EC8,
        GROUP_NAME,
        "count_rust_a_za_z_w_e761c7b154826ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e761c7b154826ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e761c7b154826ec8)]
    fn rust_e761c7b154826ec8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e761c7b154826ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e761c7b154826ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E761C7B154826EC8,
        GROUP_NAME,
        "count_rust_a_za_z_w_e761c7b154826ec8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e761c7b154826ec8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e761c7b154826ec8)]
    fn reference_e761c7b154826ec8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e761c7b154826ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7e6042d6ccf755c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B7E6042D6CCF755C, GROUP_NAME, "count_pcre_s_s_b7e6042d6ccf755c")]
    #[bench::empty(args = (0usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7e6042d6ccf755c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7e6042d6ccf755c)]
    fn native_b7e6042d6ccf755c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7e6042d6ccf755c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7e6042d6ccf755c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7E6042D6CCF755C, GROUP_NAME, "count_rust_s_s_b7e6042d6ccf755c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7e6042d6ccf755c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7e6042d6ccf755c)]
    fn rust_b7e6042d6ccf755c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7e6042d6ccf755c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7e6042d6ccf755c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7E6042D6CCF755C,
        GROUP_NAME,
        "count_rust_s_s_b7e6042d6ccf755c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7e6042d6ccf755c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7e6042d6ccf755c)]
    fn reference_b7e6042d6ccf755c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7e6042d6ccf755c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_171c8928393ac64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_171C8928393AC64D,
        GROUP_NAME,
        "count_pcre_w_t_d_171c8928393ac64d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_171c8928393ac64d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_171c8928393ac64d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_171c8928393ac64d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_171c8928393ac64d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_171c8928393ac64d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_171c8928393ac64d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_171c8928393ac64d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_171c8928393ac64d)]
    #[bench::space_run(args = (8usize), setup = setup_native_171c8928393ac64d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_171c8928393ac64d)]
    #[bench::alternating(args = (10usize), setup = setup_native_171c8928393ac64d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_171c8928393ac64d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_171c8928393ac64d)]
    fn native_171c8928393ac64d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_171c8928393ac64d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_171c8928393ac64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_171C8928393AC64D, GROUP_NAME, "count_rust_w_t_d_171c8928393ac64d")]
    #[bench::empty(args = (0usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_171c8928393ac64d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_171c8928393ac64d)]
    fn rust_171c8928393ac64d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_171c8928393ac64d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_171c8928393ac64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_171C8928393AC64D,
        GROUP_NAME,
        "count_rust_w_t_d_171c8928393ac64d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_171c8928393ac64d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_171c8928393ac64d)]
    fn reference_171c8928393ac64d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_171c8928393ac64d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_129d894a06a4693c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_129D894A06A4693C,
        GROUP_NAME,
        "count_pcre_v_d_a_z_129d894a06a4693c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_129d894a06a4693c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_129d894a06a4693c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_129d894a06a4693c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_129d894a06a4693c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_129d894a06a4693c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_129d894a06a4693c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_129d894a06a4693c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_129d894a06a4693c)]
    #[bench::space_run(args = (8usize), setup = setup_native_129d894a06a4693c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_129d894a06a4693c)]
    #[bench::alternating(args = (10usize), setup = setup_native_129d894a06a4693c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_129d894a06a4693c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_129d894a06a4693c)]
    fn native_129d894a06a4693c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_129d894a06a4693c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_129d894a06a4693c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_129D894A06A4693C,
        GROUP_NAME,
        "count_rust_v_d_a_z_129d894a06a4693c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_129d894a06a4693c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_129d894a06a4693c)]
    fn rust_129d894a06a4693c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_129d894a06a4693c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_129d894a06a4693c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_129D894A06A4693C,
        GROUP_NAME,
        "count_rust_v_d_a_z_129d894a06a4693c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_129d894a06a4693c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_129d894a06a4693c)]
    fn reference_129d894a06a4693c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_129d894a06a4693c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_952f243f9f5261ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_952F243F9F5261AC,
        GROUP_NAME,
        "count_pcre_s_a_z0_9_952f243f9f5261ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_952f243f9f5261ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_952f243f9f5261ac)]
    fn native_952f243f9f5261ac(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_952f243f9f5261ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_952f243f9f5261ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_952F243F9F5261AC,
        GROUP_NAME,
        "count_rust_s_a_z0_9_952f243f9f5261ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_952f243f9f5261ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_952f243f9f5261ac)]
    fn rust_952f243f9f5261ac(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_952f243f9f5261ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_952f243f9f5261ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_952F243F9F5261AC,
        GROUP_NAME,
        "count_rust_s_a_z0_9_952f243f9f5261ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_952f243f9f5261ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_952f243f9f5261ac)]
    fn reference_952f243f9f5261ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_952f243f9f5261ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f4ca07fd04252d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F4CA07FD04252D8,
        GROUP_NAME,
        "count_pcre_pattern_9f4ca07fd04252d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f4ca07fd04252d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f4ca07fd04252d8)]
    fn native_9f4ca07fd04252d8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f4ca07fd04252d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f4ca07fd04252d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F4CA07FD04252D8,
        GROUP_NAME,
        "count_rust_pattern_9f4ca07fd04252d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f4ca07fd04252d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f4ca07fd04252d8)]
    fn rust_9f4ca07fd04252d8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f4ca07fd04252d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f4ca07fd04252d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F4CA07FD04252D8,
        GROUP_NAME,
        "count_rust_pattern_9f4ca07fd04252d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f4ca07fd04252d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f4ca07fd04252d8)]
    fn reference_9f4ca07fd04252d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f4ca07fd04252d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca6f392812681f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA6F392812681F34,
        GROUP_NAME,
        "count_pcre_timeout_d_d_ca6f392812681f34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca6f392812681f34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca6f392812681f34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca6f392812681f34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca6f392812681f34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca6f392812681f34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca6f392812681f34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca6f392812681f34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca6f392812681f34)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca6f392812681f34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca6f392812681f34)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca6f392812681f34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca6f392812681f34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca6f392812681f34)]
    fn native_ca6f392812681f34(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca6f392812681f34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca6f392812681f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA6F392812681F34,
        GROUP_NAME,
        "count_rust_timeout_d_d_ca6f392812681f34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca6f392812681f34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca6f392812681f34)]
    fn rust_ca6f392812681f34(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca6f392812681f34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca6f392812681f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA6F392812681F34,
        GROUP_NAME,
        "count_rust_timeout_d_d_ca6f392812681f34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca6f392812681f34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca6f392812681f34)]
    fn reference_ca6f392812681f34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca6f392812681f34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_721770eff3c49007(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_721770EFF3C49007,
        GROUP_NAME,
        "count_pcre_red_hat_enterprise_linux_721770eff3c49007"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_721770eff3c49007)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_721770eff3c49007)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_721770eff3c49007)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_721770eff3c49007)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_721770eff3c49007)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_721770eff3c49007)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_721770eff3c49007)]
    #[bench::zero_run(args = (7usize), setup = setup_native_721770eff3c49007)]
    #[bench::space_run(args = (8usize), setup = setup_native_721770eff3c49007)]
    #[bench::newline_run(args = (9usize), setup = setup_native_721770eff3c49007)]
    #[bench::alternating(args = (10usize), setup = setup_native_721770eff3c49007)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_721770eff3c49007)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_721770eff3c49007)]
    fn native_721770eff3c49007(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_721770eff3c49007"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_721770eff3c49007(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_721770EFF3C49007,
        GROUP_NAME,
        "count_rust_red_hat_enterprise_linux_721770eff3c49007"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_721770eff3c49007)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_721770eff3c49007)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_721770eff3c49007)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_721770eff3c49007)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_721770eff3c49007)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_721770eff3c49007)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_721770eff3c49007)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_721770eff3c49007)]
    #[bench::space_run(args = (8usize), setup = setup_rust_721770eff3c49007)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_721770eff3c49007)]
    #[bench::alternating(args = (10usize), setup = setup_rust_721770eff3c49007)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_721770eff3c49007)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_721770eff3c49007)]
    fn rust_721770eff3c49007(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_721770eff3c49007"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_721770eff3c49007(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_721770EFF3C49007,
        GROUP_NAME,
        "count_rust_red_hat_enterprise_linux_721770eff3c49007"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_721770eff3c49007)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_721770eff3c49007)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_721770eff3c49007)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_721770eff3c49007)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_721770eff3c49007)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_721770eff3c49007)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_721770eff3c49007)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_721770eff3c49007)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_721770eff3c49007)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_721770eff3c49007)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_721770eff3c49007)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_721770eff3c49007)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_721770eff3c49007)]
    fn reference_721770eff3c49007(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_721770eff3c49007"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd5728e9278353fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD5728E9278353FB,
        GROUP_NAME,
        "count_pcre_git_version_d_d_fd5728e9278353fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd5728e9278353fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd5728e9278353fb)]
    fn native_fd5728e9278353fb(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd5728e9278353fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd5728e9278353fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD5728E9278353FB,
        GROUP_NAME,
        "count_rust_git_version_d_d_fd5728e9278353fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd5728e9278353fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd5728e9278353fb)]
    fn rust_fd5728e9278353fb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd5728e9278353fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd5728e9278353fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD5728E9278353FB,
        GROUP_NAME,
        "count_rust_git_version_d_d_fd5728e9278353fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd5728e9278353fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd5728e9278353fb)]
    fn reference_fd5728e9278353fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd5728e9278353fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_667f082567e81c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_667F082567E81C7F,
        GROUP_NAME,
        "count_pcre_n_d_d_d_667f082567e81c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_667f082567e81c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_667f082567e81c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_667f082567e81c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_667f082567e81c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_667f082567e81c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_667f082567e81c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_667f082567e81c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_667f082567e81c7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_667f082567e81c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_667f082567e81c7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_667f082567e81c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_667f082567e81c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_667f082567e81c7f)]
    fn native_667f082567e81c7f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_667f082567e81c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_667f082567e81c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_667F082567E81C7F,
        GROUP_NAME,
        "count_rust_n_d_d_d_667f082567e81c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_667f082567e81c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_667f082567e81c7f)]
    fn rust_667f082567e81c7f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_667f082567e81c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_667f082567e81c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_667F082567E81C7F,
        GROUP_NAME,
        "count_rust_n_d_d_d_667f082567e81c7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_667f082567e81c7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_667f082567e81c7f)]
    fn reference_667f082567e81c7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_667f082567e81c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03c7d5f6d2afebac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03C7D5F6D2AFEBAC,
        GROUP_NAME,
        "count_rust_li_s_p_xx_03c7d5f6d2afebac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03c7d5f6d2afebac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03c7d5f6d2afebac)]
    fn rust_03c7d5f6d2afebac(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03c7d5f6d2afebac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03c7d5f6d2afebac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03C7D5F6D2AFEBAC,
        GROUP_NAME,
        "count_rust_li_s_p_xx_03c7d5f6d2afebac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03c7d5f6d2afebac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03c7d5f6d2afebac)]
    fn reference_03c7d5f6d2afebac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03c7d5f6d2afebac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32f606ec5214d7e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32F606EC5214D7E7,
        GROUP_NAME,
        "count_pcre_undefined_class_module_w_32f606ec5214d7e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32f606ec5214d7e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32f606ec5214d7e7)]
    fn native_32f606ec5214d7e7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32f606ec5214d7e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32f606ec5214d7e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32F606EC5214D7E7,
        GROUP_NAME,
        "count_rust_undefined_class_module_w_32f606ec5214d7e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32f606ec5214d7e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32f606ec5214d7e7)]
    fn rust_32f606ec5214d7e7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32f606ec5214d7e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32f606ec5214d7e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32F606EC5214D7E7,
        GROUP_NAME,
        "count_rust_undefined_class_module_w_32f606ec5214d7e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32f606ec5214d7e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32f606ec5214d7e7)]
    fn reference_32f606ec5214d7e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32f606ec5214d7e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_394da97cea3ef239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_394DA97CEA3EF239, GROUP_NAME, "count_pcre_d_d_394da97cea3ef239")]
    #[bench::empty(args = (0usize), setup = setup_native_394da97cea3ef239)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_394da97cea3ef239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_394da97cea3ef239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_394da97cea3ef239)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_394da97cea3ef239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_394da97cea3ef239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_394da97cea3ef239)]
    #[bench::zero_run(args = (7usize), setup = setup_native_394da97cea3ef239)]
    #[bench::space_run(args = (8usize), setup = setup_native_394da97cea3ef239)]
    #[bench::newline_run(args = (9usize), setup = setup_native_394da97cea3ef239)]
    #[bench::alternating(args = (10usize), setup = setup_native_394da97cea3ef239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_394da97cea3ef239)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_394da97cea3ef239)]
    fn native_394da97cea3ef239(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_394da97cea3ef239"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_394da97cea3ef239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_394DA97CEA3EF239, GROUP_NAME, "count_rust_d_d_394da97cea3ef239")]
    #[bench::empty(args = (0usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::space_run(args = (8usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::alternating(args = (10usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_394da97cea3ef239)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_394da97cea3ef239)]
    fn rust_394da97cea3ef239(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_394da97cea3ef239"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_394da97cea3ef239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_394DA97CEA3EF239,
        GROUP_NAME,
        "count_rust_d_d_394da97cea3ef239"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_394da97cea3ef239)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_394da97cea3ef239)]
    fn reference_394da97cea3ef239(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_394da97cea3ef239"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bff0c5fe1f5bbfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFF0C5FE1F5BBFCE,
        GROUP_NAME,
        "count_pcre_variable_0_9_bff0c5fe1f5bbfce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::space_run(args = (8usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::alternating(args = (10usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bff0c5fe1f5bbfce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bff0c5fe1f5bbfce)]
    fn native_bff0c5fe1f5bbfce(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bff0c5fe1f5bbfce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bff0c5fe1f5bbfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFF0C5FE1F5BBFCE,
        GROUP_NAME,
        "count_rust_variable_0_9_bff0c5fe1f5bbfce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bff0c5fe1f5bbfce)]
    fn rust_bff0c5fe1f5bbfce(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bff0c5fe1f5bbfce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bff0c5fe1f5bbfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFF0C5FE1F5BBFCE,
        GROUP_NAME,
        "count_rust_variable_0_9_bff0c5fe1f5bbfce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bff0c5fe1f5bbfce)]
    fn reference_bff0c5fe1f5bbfce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bff0c5fe1f5bbfce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f65ace1eecfcd67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F65ACE1EECFCD67A,
        GROUP_NAME,
        "count_pcre_battery_d_charging_d_f65ace1eecfcd67a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f65ace1eecfcd67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f65ace1eecfcd67a)]
    fn native_f65ace1eecfcd67a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f65ace1eecfcd67a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f65ace1eecfcd67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F65ACE1EECFCD67A,
        GROUP_NAME,
        "count_rust_battery_d_charging_d_f65ace1eecfcd67a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f65ace1eecfcd67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f65ace1eecfcd67a)]
    fn rust_f65ace1eecfcd67a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f65ace1eecfcd67a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f65ace1eecfcd67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F65ACE1EECFCD67A,
        GROUP_NAME,
        "count_rust_battery_d_charging_d_f65ace1eecfcd67a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f65ace1eecfcd67a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f65ace1eecfcd67a)]
    fn reference_f65ace1eecfcd67a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f65ace1eecfcd67a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9867c31ed802af36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9867C31ED802AF36,
        GROUP_NAME,
        "count_rust_p_li_p_9867c31ed802af36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9867c31ed802af36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9867c31ed802af36)]
    fn rust_9867c31ed802af36(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9867c31ed802af36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9867c31ed802af36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9867C31ED802AF36,
        GROUP_NAME,
        "count_rust_p_li_p_9867c31ed802af36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9867c31ed802af36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9867c31ed802af36)]
    fn reference_9867c31ed802af36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9867c31ed802af36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1c07551592602e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1C07551592602E4,
        GROUP_NAME,
        "count_pcre_targetp_v_d_e1c07551592602e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1c07551592602e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1c07551592602e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1c07551592602e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1c07551592602e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1c07551592602e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1c07551592602e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1c07551592602e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1c07551592602e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1c07551592602e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1c07551592602e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1c07551592602e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1c07551592602e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1c07551592602e4)]
    fn native_e1c07551592602e4(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1c07551592602e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1c07551592602e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1C07551592602E4,
        GROUP_NAME,
        "count_rust_targetp_v_d_e1c07551592602e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1c07551592602e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1c07551592602e4)]
    fn rust_e1c07551592602e4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1c07551592602e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1c07551592602e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1C07551592602E4,
        GROUP_NAME,
        "count_rust_targetp_v_d_e1c07551592602e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1c07551592602e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1c07551592602e4)]
    fn reference_e1c07551592602e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1c07551592602e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f075ac27b64eb93d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F075AC27B64EB93D,
        GROUP_NAME,
        "count_pcre_build_rk_d_f075ac27b64eb93d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f075ac27b64eb93d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f075ac27b64eb93d)]
    fn native_f075ac27b64eb93d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f075ac27b64eb93d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f075ac27b64eb93d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F075AC27B64EB93D,
        GROUP_NAME,
        "count_rust_build_rk_d_f075ac27b64eb93d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f075ac27b64eb93d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f075ac27b64eb93d)]
    fn rust_f075ac27b64eb93d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f075ac27b64eb93d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f075ac27b64eb93d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F075AC27B64EB93D,
        GROUP_NAME,
        "count_rust_build_rk_d_f075ac27b64eb93d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f075ac27b64eb93d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f075ac27b64eb93d)]
    fn reference_f075ac27b64eb93d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f075ac27b64eb93d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e9a519bee386470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E9A519BEE386470,
        GROUP_NAME,
        "count_pcre_v6_d_9e9a519bee386470"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e9a519bee386470)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e9a519bee386470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e9a519bee386470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e9a519bee386470)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e9a519bee386470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e9a519bee386470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e9a519bee386470)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e9a519bee386470)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e9a519bee386470)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e9a519bee386470)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e9a519bee386470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e9a519bee386470)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e9a519bee386470)]
    fn native_9e9a519bee386470(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e9a519bee386470"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9a519bee386470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9E9A519BEE386470, GROUP_NAME, "count_rust_v6_d_9e9a519bee386470")]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9a519bee386470)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9a519bee386470)]
    fn rust_9e9a519bee386470(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9a519bee386470"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9a519bee386470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9A519BEE386470,
        GROUP_NAME,
        "count_rust_v6_d_9e9a519bee386470"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9a519bee386470)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9a519bee386470)]
    fn reference_9e9a519bee386470(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9a519bee386470"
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
                criterion::BenchmarkId::new(NATIVE_CA07D1A7D189CFB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca07d1a7d189cfb8(regime);
                    bencher.iter(|| native_ca07d1a7d189cfb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA07D1A7D189CFB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca07d1a7d189cfb8(regime);
                    bencher.iter(|| rust_ca07d1a7d189cfb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA07D1A7D189CFB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca07d1a7d189cfb8(regime);
                    bencher.iter(|| reference_ca07d1a7d189cfb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EAA999F818C3A43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eaa999f818c3a43(regime);
                    bencher.iter(|| rust_7eaa999f818c3a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EAA999F818C3A43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eaa999f818c3a43(regime);
                    bencher.iter(|| reference_7eaa999f818c3a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_654FF9E7528B49C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_654ff9e7528b49c6(regime);
                    bencher.iter(|| rust_654ff9e7528b49c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_654FF9E7528B49C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_654ff9e7528b49c6(regime);
                    bencher.iter(|| reference_654ff9e7528b49c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9567D28508454F75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9567d28508454f75(regime);
                    bencher.iter(|| rust_9567d28508454f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9567D28508454F75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9567d28508454f75(regime);
                    bencher.iter(|| reference_9567d28508454f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2E880E66CE56658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2e880e66ce56658(regime);
                    bencher.iter(|| rust_b2e880e66ce56658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2E880E66CE56658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2e880e66ce56658(regime);
                    bencher.iter(|| reference_b2e880e66ce56658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AA4B028B7D8B06A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3aa4b028b7d8b06a(regime);
                    bencher.iter(|| rust_3aa4b028b7d8b06a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AA4B028B7D8B06A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aa4b028b7d8b06a(regime);
                    bencher.iter(|| reference_3aa4b028b7d8b06a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D055C58D903771A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d055c58d903771a(regime);
                    bencher.iter(|| rust_3d055c58d903771a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D055C58D903771A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d055c58d903771a(regime);
                    bencher.iter(|| reference_3d055c58d903771a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30BF06F6FCFD9600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30bf06f6fcfd9600(regime);
                    bencher.iter(|| native_30bf06f6fcfd9600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30BF06F6FCFD9600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30bf06f6fcfd9600(regime);
                    bencher.iter(|| rust_30bf06f6fcfd9600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30BF06F6FCFD9600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30bf06f6fcfd9600(regime);
                    bencher.iter(|| reference_30bf06f6fcfd9600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BB26D3AF22DEA43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bb26d3af22dea43(regime);
                    bencher.iter(|| native_1bb26d3af22dea43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BB26D3AF22DEA43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bb26d3af22dea43(regime);
                    bencher.iter(|| rust_1bb26d3af22dea43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BB26D3AF22DEA43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bb26d3af22dea43(regime);
                    bencher.iter(|| reference_1bb26d3af22dea43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1468199D5A5BD02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1468199d5a5bd02(regime);
                    bencher.iter(|| native_b1468199d5a5bd02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1468199D5A5BD02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1468199d5a5bd02(regime);
                    bencher.iter(|| rust_b1468199d5a5bd02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1468199D5A5BD02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1468199d5a5bd02(regime);
                    bencher.iter(|| reference_b1468199d5a5bd02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58C0E2D9048A5F55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58c0e2d9048a5f55(regime);
                    bencher.iter(|| native_58c0e2d9048a5f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58C0E2D9048A5F55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58c0e2d9048a5f55(regime);
                    bencher.iter(|| rust_58c0e2d9048a5f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58C0E2D9048A5F55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58c0e2d9048a5f55(regime);
                    bencher.iter(|| reference_58c0e2d9048a5f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B66547A3788364FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b66547a3788364fe(regime);
                    bencher.iter(|| native_b66547a3788364fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B66547A3788364FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b66547a3788364fe(regime);
                    bencher.iter(|| rust_b66547a3788364fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B66547A3788364FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b66547a3788364fe(regime);
                    bencher.iter(|| reference_b66547a3788364fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B75FEB3306B9E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b75feb3306b9e63(regime);
                    bencher.iter(|| native_9b75feb3306b9e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B75FEB3306B9E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b75feb3306b9e63(regime);
                    bencher.iter(|| rust_9b75feb3306b9e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B75FEB3306B9E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b75feb3306b9e63(regime);
                    bencher.iter(|| reference_9b75feb3306b9e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E761C7B154826EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e761c7b154826ec8(regime);
                    bencher.iter(|| native_e761c7b154826ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E761C7B154826EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e761c7b154826ec8(regime);
                    bencher.iter(|| rust_e761c7b154826ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E761C7B154826EC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e761c7b154826ec8(regime);
                    bencher.iter(|| reference_e761c7b154826ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7E6042D6CCF755C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7e6042d6ccf755c(regime);
                    bencher.iter(|| native_b7e6042d6ccf755c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7E6042D6CCF755C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7e6042d6ccf755c(regime);
                    bencher.iter(|| rust_b7e6042d6ccf755c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7E6042D6CCF755C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7e6042d6ccf755c(regime);
                    bencher.iter(|| reference_b7e6042d6ccf755c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_171C8928393AC64D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_171c8928393ac64d(regime);
                    bencher.iter(|| native_171c8928393ac64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_171C8928393AC64D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_171c8928393ac64d(regime);
                    bencher.iter(|| rust_171c8928393ac64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_171C8928393AC64D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_171c8928393ac64d(regime);
                    bencher.iter(|| reference_171c8928393ac64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_129D894A06A4693C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_129d894a06a4693c(regime);
                    bencher.iter(|| native_129d894a06a4693c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_129D894A06A4693C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_129d894a06a4693c(regime);
                    bencher.iter(|| rust_129d894a06a4693c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_129D894A06A4693C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_129d894a06a4693c(regime);
                    bencher.iter(|| reference_129d894a06a4693c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_952F243F9F5261AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_952f243f9f5261ac(regime);
                    bencher.iter(|| native_952f243f9f5261ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_952F243F9F5261AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_952f243f9f5261ac(regime);
                    bencher.iter(|| rust_952f243f9f5261ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_952F243F9F5261AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_952f243f9f5261ac(regime);
                    bencher.iter(|| reference_952f243f9f5261ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F4CA07FD04252D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f4ca07fd04252d8(regime);
                    bencher.iter(|| native_9f4ca07fd04252d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F4CA07FD04252D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f4ca07fd04252d8(regime);
                    bencher.iter(|| rust_9f4ca07fd04252d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F4CA07FD04252D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f4ca07fd04252d8(regime);
                    bencher.iter(|| reference_9f4ca07fd04252d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA6F392812681F34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca6f392812681f34(regime);
                    bencher.iter(|| native_ca6f392812681f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA6F392812681F34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca6f392812681f34(regime);
                    bencher.iter(|| rust_ca6f392812681f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA6F392812681F34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca6f392812681f34(regime);
                    bencher.iter(|| reference_ca6f392812681f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_721770EFF3C49007.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_721770eff3c49007(regime);
                    bencher.iter(|| native_721770eff3c49007(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_721770EFF3C49007.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_721770eff3c49007(regime);
                    bencher.iter(|| rust_721770eff3c49007(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_721770EFF3C49007.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_721770eff3c49007(regime);
                    bencher.iter(|| reference_721770eff3c49007(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD5728E9278353FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd5728e9278353fb(regime);
                    bencher.iter(|| native_fd5728e9278353fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD5728E9278353FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd5728e9278353fb(regime);
                    bencher.iter(|| rust_fd5728e9278353fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD5728E9278353FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd5728e9278353fb(regime);
                    bencher.iter(|| reference_fd5728e9278353fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_667F082567E81C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_667f082567e81c7f(regime);
                    bencher.iter(|| native_667f082567e81c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_667F082567E81C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_667f082567e81c7f(regime);
                    bencher.iter(|| rust_667f082567e81c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_667F082567E81C7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_667f082567e81c7f(regime);
                    bencher.iter(|| reference_667f082567e81c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03C7D5F6D2AFEBAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03c7d5f6d2afebac(regime);
                    bencher.iter(|| rust_03c7d5f6d2afebac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03C7D5F6D2AFEBAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03c7d5f6d2afebac(regime);
                    bencher.iter(|| reference_03c7d5f6d2afebac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32F606EC5214D7E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32f606ec5214d7e7(regime);
                    bencher.iter(|| native_32f606ec5214d7e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32F606EC5214D7E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32f606ec5214d7e7(regime);
                    bencher.iter(|| rust_32f606ec5214d7e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32F606EC5214D7E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32f606ec5214d7e7(regime);
                    bencher.iter(|| reference_32f606ec5214d7e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_394DA97CEA3EF239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_394da97cea3ef239(regime);
                    bencher.iter(|| native_394da97cea3ef239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_394DA97CEA3EF239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_394da97cea3ef239(regime);
                    bencher.iter(|| rust_394da97cea3ef239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_394DA97CEA3EF239.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_394da97cea3ef239(regime);
                    bencher.iter(|| reference_394da97cea3ef239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFF0C5FE1F5BBFCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bff0c5fe1f5bbfce(regime);
                    bencher.iter(|| native_bff0c5fe1f5bbfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFF0C5FE1F5BBFCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bff0c5fe1f5bbfce(regime);
                    bencher.iter(|| rust_bff0c5fe1f5bbfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFF0C5FE1F5BBFCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bff0c5fe1f5bbfce(regime);
                    bencher.iter(|| reference_bff0c5fe1f5bbfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F65ACE1EECFCD67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f65ace1eecfcd67a(regime);
                    bencher.iter(|| native_f65ace1eecfcd67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F65ACE1EECFCD67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f65ace1eecfcd67a(regime);
                    bencher.iter(|| rust_f65ace1eecfcd67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F65ACE1EECFCD67A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f65ace1eecfcd67a(regime);
                    bencher.iter(|| reference_f65ace1eecfcd67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9867C31ED802AF36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9867c31ed802af36(regime);
                    bencher.iter(|| rust_9867c31ed802af36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9867C31ED802AF36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9867c31ed802af36(regime);
                    bencher.iter(|| reference_9867c31ed802af36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1C07551592602E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1c07551592602e4(regime);
                    bencher.iter(|| native_e1c07551592602e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1C07551592602E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1c07551592602e4(regime);
                    bencher.iter(|| rust_e1c07551592602e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1C07551592602E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1c07551592602e4(regime);
                    bencher.iter(|| reference_e1c07551592602e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F075AC27B64EB93D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f075ac27b64eb93d(regime);
                    bencher.iter(|| native_f075ac27b64eb93d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F075AC27B64EB93D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f075ac27b64eb93d(regime);
                    bencher.iter(|| rust_f075ac27b64eb93d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F075AC27B64EB93D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f075ac27b64eb93d(regime);
                    bencher.iter(|| reference_f075ac27b64eb93d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E9A519BEE386470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e9a519bee386470(regime);
                    bencher.iter(|| native_9e9a519bee386470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9A519BEE386470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9a519bee386470(regime);
                    bencher.iter(|| rust_9e9a519bee386470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9A519BEE386470.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9a519bee386470(regime);
                    bencher.iter(|| reference_9e9a519bee386470(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CA07D1A7D189CFB8 , RUST_CA07D1A7D189CFB8 , REFERENCE_CA07D1A7D189CFB8 , RUST_7EAA999F818C3A43 , REFERENCE_7EAA999F818C3A43 , RUST_654FF9E7528B49C6 , REFERENCE_654FF9E7528B49C6 , RUST_9567D28508454F75 , REFERENCE_9567D28508454F75 , RUST_B2E880E66CE56658 , REFERENCE_B2E880E66CE56658 , RUST_3AA4B028B7D8B06A , REFERENCE_3AA4B028B7D8B06A , RUST_3D055C58D903771A , REFERENCE_3D055C58D903771A , NATIVE_30BF06F6FCFD9600 , RUST_30BF06F6FCFD9600 , REFERENCE_30BF06F6FCFD9600 , NATIVE_1BB26D3AF22DEA43 , RUST_1BB26D3AF22DEA43 , REFERENCE_1BB26D3AF22DEA43 , NATIVE_B1468199D5A5BD02 , RUST_B1468199D5A5BD02 , REFERENCE_B1468199D5A5BD02 , NATIVE_58C0E2D9048A5F55 , RUST_58C0E2D9048A5F55 , REFERENCE_58C0E2D9048A5F55 , NATIVE_B66547A3788364FE , RUST_B66547A3788364FE , REFERENCE_B66547A3788364FE , NATIVE_9B75FEB3306B9E63 , RUST_9B75FEB3306B9E63 , REFERENCE_9B75FEB3306B9E63 , NATIVE_E761C7B154826EC8 , RUST_E761C7B154826EC8 , REFERENCE_E761C7B154826EC8 , NATIVE_B7E6042D6CCF755C , RUST_B7E6042D6CCF755C , REFERENCE_B7E6042D6CCF755C , NATIVE_171C8928393AC64D , RUST_171C8928393AC64D , REFERENCE_171C8928393AC64D , NATIVE_129D894A06A4693C , RUST_129D894A06A4693C , REFERENCE_129D894A06A4693C , NATIVE_952F243F9F5261AC , RUST_952F243F9F5261AC , REFERENCE_952F243F9F5261AC , NATIVE_9F4CA07FD04252D8 , RUST_9F4CA07FD04252D8 , REFERENCE_9F4CA07FD04252D8 , NATIVE_CA6F392812681F34 , RUST_CA6F392812681F34 , REFERENCE_CA6F392812681F34 , NATIVE_721770EFF3C49007 , RUST_721770EFF3C49007 , REFERENCE_721770EFF3C49007 , NATIVE_FD5728E9278353FB , RUST_FD5728E9278353FB , REFERENCE_FD5728E9278353FB , NATIVE_667F082567E81C7F , RUST_667F082567E81C7F , REFERENCE_667F082567E81C7F , RUST_03C7D5F6D2AFEBAC , REFERENCE_03C7D5F6D2AFEBAC , NATIVE_32F606EC5214D7E7 , RUST_32F606EC5214D7E7 , REFERENCE_32F606EC5214D7E7 , NATIVE_394DA97CEA3EF239 , RUST_394DA97CEA3EF239 , REFERENCE_394DA97CEA3EF239 , NATIVE_BFF0C5FE1F5BBFCE , RUST_BFF0C5FE1F5BBFCE , REFERENCE_BFF0C5FE1F5BBFCE , NATIVE_F65ACE1EECFCD67A , RUST_F65ACE1EECFCD67A , REFERENCE_F65ACE1EECFCD67A , RUST_9867C31ED802AF36 , REFERENCE_9867C31ED802AF36 , NATIVE_E1C07551592602E4 , RUST_E1C07551592602E4 , REFERENCE_E1C07551592602E4 , NATIVE_F075AC27B64EB93D , RUST_F075AC27B64EB93D , REFERENCE_F075AC27B64EB93D , NATIVE_9E9A519BEE386470 , RUST_9E9A519BEE386470 , REFERENCE_9E9A519BEE386470] , } , } ,);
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
