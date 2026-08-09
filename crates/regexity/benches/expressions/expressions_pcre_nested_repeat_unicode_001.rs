//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_001";
regexity::regex!(Native0, "(?i)proc(\\s|/\\*.*?\\*/)*lua", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?i)proc(\\s|/\\*.*?\\*/)*lua", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)proc(\\s|/\\*.*?\\*/)*python", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)proc(\\s|/\\*.*?\\*/)*python", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[Aa]ccept\\-[Ee]ncoding: [a-z\\-]{1,16},([a-z\\-\\s]{1,16},|)*[\\s]{1,20},",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[Aa]ccept\\-[Ee]ncoding: [a-z\\-]{1,16},([a-z\\-\\s]{1,16},|)*[\\s]{1,20},",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\d+\\.)+(\\d+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\d+\\.)+(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?:\\d+(?:\\.\\d+)+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?:\\d+(?:\\.\\d+)+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?:\\d+(?:\\.\\d+){1,2})", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?:\\d+(?:\\.\\d+){1,2})", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[\\p{L}\\p{N}]+(?:['’\\-][\\p{L}\\p{N}]+)*",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[\\p{L}\\p{N}]+(?:['’\\-][\\p{L}\\p{N}]+)*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:\\d+(?:\\.\\d+)*)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:\\d+(?:\\.\\d+)*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\d+(?:\\.\\d+){0,2}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\d+(?:\\.\\d+){0,2}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\d+(?:\\.\\d+)?", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\d+(?:\\.\\d+)?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\d+(?:\\.\\d+){0,3}.*", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\d+(?:\\.\\d+){0,3}.*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\d+(?:\\.\\d+){0,2}(?:[.-][a-zA-Z0-9.-]+)?",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\d+(?:\\.\\d+){0,2}(?:[.-][a-zA-Z0-9.-]+)?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\d+:([^:,]+(?:,[^:,]+)?):(/.*)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\d+:([^:,]+(?:,[^:,]+)?):(/.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "-+BEGIN CERTIFICATE-+\\r?\\n(?:[^-]*\\r?\\n)+-+END CERTIFICATE-+\\r?\\n?",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "-+BEGIN CERTIFICATE-+\\r?\\n(?:[^-]*\\r?\\n)+-+END CERTIFICATE-+\\r?\\n?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "-+BEGIN CERTIFICATE-+\\n(?:[^-]*\\n)+-+END CERTIFICATE-+\\n",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "-+BEGIN CERTIFICATE-+\\n(?:[^-]*\\n)+-+END CERTIFICATE-+\\n",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\w{5}\\s&\\s){7}\\w{5}", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\w{5}\\s&\\s){7}\\w{5}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:[a-f\\d]{40}(?:[a-f\\d]{24})?)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?:[a-f\\d]{40}(?:[a-f\\d]{24})?)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\d{1,2}:\\d{1,2}(:\\d{1,2})?", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\d{1,2}:\\d{1,2}(:\\d{1,2})?", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(/gems/.*)*/gems/(?<dirname>[^/]+)(?<rest>.*)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(/gems/.*)*/gems/(?<dirname>[^/]+)(?<rest>.*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\s*[\\w.]+=(?:[\\w.]+|\"(?:[^\"\\\\]|\\\\.)*\")?\\s*",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\s*[\\w.]+=(?:[\\w.]+|\"(?:[^\"\\\\]|\\\\.)*\")?\\s*",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\s*# Supported LTS versions\\n\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n(?:\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n)*",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\s*# Supported LTS versions\\n\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n(?:\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n)*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([\\w\\.-]+\\/){0,4}[\\w\\.-]+", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([\\w\\.-]+\\/){0,4}[\\w\\.-]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(\\d{2}:)?\\d{2}:\\d{2}(\\.\\d{1,3})?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(\\d{2}:)?\\d{2}:\\d{2}(\\.\\d{1,3})?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(<.+?>)?([^<>]*)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(<.+?>)?([^<>]*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(<blockquote>.*?</blockquote>)?.*(<iframe.*?></iframe>)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(<blockquote>.*?</blockquote>)?.*(<iframe.*?></iframe>)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(<\\/?([\\w+]+)[^>]*>)?([^<>]*)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(<\\/?([\\w+]+)[^>]*>)?([^<>]*)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(Release\\s)?(?<version>\\d+(?:\\.\\d+)+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(Release\\s)?(?<version>\\d+(?:\\.\\d+)+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(unsigned)?\\s*([a-z]+)(?:\\(([0-9,]+)\\))?",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(unsigned)?\\s*([a-z]+)(?:\\(([0-9,]+)\\))?",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?:(.+)-)?([a-z]{2,3}(?:_[A-Z]{2})?(?:_[a-z0-9]+)?)\\.(?:mo|l10n\\.php)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?:(.+)-)?([a-z]{2,3}(?:_[A-Z]{2})?(?:_[a-z0-9]+)?)\\.(?:mo|l10n\\.php)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:([^:/?#]+):)?(?://([^/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:([^:/?#]+):)?(?://([^/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?:\\[\\S+\\])?\\s", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?:\\[\\S+\\])?\\s", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1597usize,
        id: "43e684cfa8229c4f",
        pattern: "(?i)proc(\\s|/\\*.*?\\*/)*lua",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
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
        index: 1598usize,
        id: "dcfa3012ee7781c9",
        pattern: "(?i)proc(\\s|/\\*.*?\\*/)*python",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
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
        index: 5602usize,
        id: "39f1ab11e8292887",
        pattern: "[Aa]ccept\\-[Ee]ncoding: [a-z\\-]{1,16},([a-z\\-\\s]{1,16},|)*[\\s]{1,20},",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/exploit_cve_2021_31166.yar",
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
        index: 2762usize,
        id: "7445483e65e28fb6",
        pattern: "(\\d+\\.)+(\\d+)",
        engine: "W3C XML Schema regex",
        url: "https://github.com/keymanapp/keyboards/blob/fd6422e7a9157ef5184beeaf72f3d0c69754bd56/tools/kps.xsd",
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
        index: 1002usize,
        id: "bdc7c4589e73a12a",
        pattern: "(?:\\d+(?:\\.\\d+)+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 1003usize,
        id: "93f5e67c1e9ccf62",
        pattern: "(?:\\d+(?:\\.\\d+){1,2})",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 5702usize,
        id: "d1cdeb16b624d396",
        pattern: "[\\p{L}\\p{N}]+(?:['’\\-][\\p{L}\\p{N}]+)*",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/plugins/discourse-ai/lib/agents/tools/read_post.rb",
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
        index: 1001usize,
        id: "bdc460589e70c167",
        pattern: "(?:\\d+(?:\\.\\d+)*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 8016usize,
        id: "52ac05ff660cb75b",
        pattern: "\\d+(?:\\.\\d+){0,2}",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Db/Schema.php",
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
        index: 8014usize,
        id: "a8e0b0c5d0950086",
        pattern: "\\d+(?:\\.\\d+)?",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/SipSak.pm",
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
        index: 8018usize,
        id: "5879a784823656ee",
        pattern: "\\d+(?:\\.\\d+){0,3}.*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Windower/packages/blob/756138eaf493320739a0eee7849164c4deb343a7/manifest.xsd",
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
        index: 8017usize,
        id: "ee374a8ece321a2f",
        pattern: "\\d+(?:\\.\\d+){0,2}(?:[.-][a-zA-Z0-9.-]+)?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/GPM/GPM.php",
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
        index: 8027usize,
        id: "569d469f16ae47a8",
        pattern: "\\d+:([^:,]+(?:,[^:,]+)?):(/.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/logstash-core/lib/logstash/instrument/periodic_poller/cgroup.rb",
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
        index: 3312usize,
        id: "f25cba0b6dd167a5",
        pattern: "-+BEGIN CERTIFICATE-+\\r?\\n(?:[^-]*\\r?\\n)+-+END CERTIFICATE-+\\r?\\n?",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin_helper/cert_option.rb",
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
        index: 3311usize,
        id: "b046ee9cf4f9e4ff",
        pattern: "-+BEGIN CERTIFICATE-+\\n(?:[^-]*\\n)+-+END CERTIFICATE-+\\n",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/command/ca_generate.rb",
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
        index: 2870usize,
        id: "3d16ad3d40029d5d",
        pattern: "(\\w{5}\\s&\\s){7}\\w{5}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_APT19_CVE-2017-0199.yar",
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
        index: 953usize,
        id: "7c539e8c999428ae",
        pattern: "(?:[a-f\\d]{40}(?:[a-f\\d]{24})?)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 8046usize,
        id: "39aa3f80e0005a0c",
        pattern: "\\d{1,2}:\\d{1,2}(:\\d{1,2})?",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 738usize,
        id: "c81aec8af35358f8",
        pattern: "(/gems/.*)*/gems/(?<dirname>[^/]+)(?<rest>.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/liquid_renderer.rb",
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
        index: 8246usize,
        id: "70923bcc6f86a753",
        pattern: "\\s*[\\w.]+=(?:[\\w.]+|\"(?:[^\"\\\\]|\\\\.)*\")?\\s*",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 8163usize,
        id: "09d42d23f25ca2b7",
        pattern: "\\s*# Supported LTS versions\\n\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n(?:\\s*\\{ version => .*?expected_lts => 1, desc => .*? \\},\\n)*",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/lts_autobump.pl",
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
        index: 2447usize,
        id: "148910335874432d",
        pattern: "([\\w\\.-]+\\/){0,4}[\\w\\.-]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/path_regex.rb",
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
        index: 2788usize,
        id: "773e902954bf72c7",
        pattern: "(\\d{2}:)?\\d{2}:\\d{2}(\\.\\d{1,3})?",
        engine: "W3C XML Schema regex",
        url: "https://github.com/InteractiveAdvertisingBureau/vast/blob/e0858cd714474bf17ef61065097456d7643ff838/vast_4.4.xsd",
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
        index: 781usize,
        id: "01be0febed910f78",
        pattern: "(<.+?>)?([^<>]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/Truncator.php",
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
        index: 794usize,
        id: "e583d18982e1e66a",
        pattern: "(<blockquote>.*?</blockquote>)?.*(<iframe.*?></iframe>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/embed.php",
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
        index: 787usize,
        id: "fe190416073ce97a",
        pattern: "(<\\/?([\\w+]+)[^>]*>)?([^<>]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Text.php",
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
        index: 2130usize,
        id: "5e3779a703d7c7ee",
        pattern: "(Release\\s)?(?<version>\\d+(?:\\.\\d+)+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/pdo/subdrivers/pdo_oci_driver.php",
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
        index: 3225usize,
        id: "93c5343ffdd50b95",
        pattern: "(unsigned)?\\s*([a-z]+)(?:\\(([0-9,]+)\\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/SqliteSchemaDialect.php",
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
        index: 849usize,
        id: "5a97a7c7d14f8935",
        pattern: "(?:(.+)-)?([a-z]{2,3}(?:_[A-Z]{2})?(?:_[a-z0-9]+)?)\\.(?:mo|l10n\\.php)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/l10n.php",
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
        index: 864usize,
        id: "38b62eab8267a2a8",
        pattern: "(?:([^:/?#]+):)?(?://([^/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Split.pm",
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
        index: 955usize,
        id: "5d69e49ddcb1688d",
        pattern: "(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap.rb",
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
        index: 991usize,
        id: "7576ad8d0626c025",
        pattern: "(?:\\[\\S+\\])?\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
    fn setup_rust_43e684cfa8229c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43E684CFA8229C4F,
        GROUP_NAME,
        "count_rust_i_proc_s_lua_43e684cfa8229c4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43e684cfa8229c4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43e684cfa8229c4f)]
    fn rust_43e684cfa8229c4f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43e684cfa8229c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43e684cfa8229c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43E684CFA8229C4F,
        GROUP_NAME,
        "count_rust_i_proc_s_lua_43e684cfa8229c4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43e684cfa8229c4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43e684cfa8229c4f)]
    fn reference_43e684cfa8229c4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43e684cfa8229c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcfa3012ee7781c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCFA3012EE7781C9,
        GROUP_NAME,
        "count_rust_i_proc_s_python_dcfa3012ee7781c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcfa3012ee7781c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcfa3012ee7781c9)]
    fn rust_dcfa3012ee7781c9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcfa3012ee7781c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcfa3012ee7781c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCFA3012EE7781C9,
        GROUP_NAME,
        "count_rust_i_proc_s_python_dcfa3012ee7781c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcfa3012ee7781c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcfa3012ee7781c9)]
    fn reference_dcfa3012ee7781c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcfa3012ee7781c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39f1ab11e8292887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39F1AB11E8292887,
        GROUP_NAME,
        "count_pcre_aa_ccept_ee_ncoding_39f1ab11e8292887"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::space_run(args = (8usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::alternating(args = (10usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39f1ab11e8292887)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39f1ab11e8292887)]
    fn native_39f1ab11e8292887(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39f1ab11e8292887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39f1ab11e8292887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39F1AB11E8292887,
        GROUP_NAME,
        "count_rust_aa_ccept_ee_ncoding_39f1ab11e8292887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39f1ab11e8292887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39f1ab11e8292887)]
    fn rust_39f1ab11e8292887(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39f1ab11e8292887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39f1ab11e8292887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39F1AB11E8292887,
        GROUP_NAME,
        "count_rust_aa_ccept_ee_ncoding_39f1ab11e8292887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39f1ab11e8292887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39f1ab11e8292887)]
    fn reference_39f1ab11e8292887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39f1ab11e8292887"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7445483e65e28fb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7445483E65E28FB6, GROUP_NAME, "count_pcre_d_d_7445483e65e28fb6")]
    #[bench::empty(args = (0usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7445483e65e28fb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7445483e65e28fb6)]
    fn native_7445483e65e28fb6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7445483e65e28fb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7445483e65e28fb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7445483E65E28FB6, GROUP_NAME, "count_rust_d_d_7445483e65e28fb6")]
    #[bench::empty(args = (0usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7445483e65e28fb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7445483e65e28fb6)]
    fn rust_7445483e65e28fb6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7445483e65e28fb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7445483e65e28fb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7445483E65E28FB6,
        GROUP_NAME,
        "count_rust_d_d_7445483e65e28fb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7445483e65e28fb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7445483e65e28fb6)]
    fn reference_7445483e65e28fb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7445483e65e28fb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc7c4589e73a12a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BDC7C4589E73A12A, GROUP_NAME, "count_rust_d_d_bdc7c4589e73a12a")]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc7c4589e73a12a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc7c4589e73a12a)]
    fn rust_bdc7c4589e73a12a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc7c4589e73a12a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc7c4589e73a12a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC7C4589E73A12A,
        GROUP_NAME,
        "count_rust_d_d_bdc7c4589e73a12a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc7c4589e73a12a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc7c4589e73a12a)]
    fn reference_bdc7c4589e73a12a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc7c4589e73a12a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93f5e67c1e9ccf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93F5E67C1E9CCF62,
        GROUP_NAME,
        "count_rust_d_d_1_2_93f5e67c1e9ccf62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93f5e67c1e9ccf62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93f5e67c1e9ccf62)]
    fn rust_93f5e67c1e9ccf62(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93f5e67c1e9ccf62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93f5e67c1e9ccf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93F5E67C1E9CCF62,
        GROUP_NAME,
        "count_rust_d_d_1_2_93f5e67c1e9ccf62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93f5e67c1e9ccf62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93f5e67c1e9ccf62)]
    fn reference_93f5e67c1e9ccf62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93f5e67c1e9ccf62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1cdeb16b624d396(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1CDEB16B624D396,
        GROUP_NAME,
        "count_rust_p_l_p_n_d1cdeb16b624d396"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1cdeb16b624d396)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1cdeb16b624d396)]
    fn rust_d1cdeb16b624d396(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1cdeb16b624d396"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1cdeb16b624d396(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1CDEB16B624D396,
        GROUP_NAME,
        "count_rust_p_l_p_n_d1cdeb16b624d396"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1cdeb16b624d396)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1cdeb16b624d396)]
    fn reference_d1cdeb16b624d396(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1cdeb16b624d396"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc460589e70c167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BDC460589E70C167, GROUP_NAME, "count_rust_d_d_bdc460589e70c167")]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc460589e70c167)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc460589e70c167)]
    fn rust_bdc460589e70c167(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc460589e70c167"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc460589e70c167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC460589E70C167,
        GROUP_NAME,
        "count_rust_d_d_bdc460589e70c167"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc460589e70c167)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc460589e70c167)]
    fn reference_bdc460589e70c167(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc460589e70c167"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52ac05ff660cb75b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52AC05FF660CB75B,
        GROUP_NAME,
        "count_rust_d_d_0_2_52ac05ff660cb75b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52ac05ff660cb75b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52ac05ff660cb75b)]
    fn rust_52ac05ff660cb75b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52ac05ff660cb75b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52ac05ff660cb75b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52AC05FF660CB75B,
        GROUP_NAME,
        "count_rust_d_d_0_2_52ac05ff660cb75b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52ac05ff660cb75b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52ac05ff660cb75b)]
    fn reference_52ac05ff660cb75b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52ac05ff660cb75b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8e0b0c5d0950086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A8E0B0C5D0950086, GROUP_NAME, "count_rust_d_d_a8e0b0c5d0950086")]
    #[bench::empty(args = (0usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8e0b0c5d0950086)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8e0b0c5d0950086)]
    fn rust_a8e0b0c5d0950086(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8e0b0c5d0950086"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8e0b0c5d0950086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8E0B0C5D0950086,
        GROUP_NAME,
        "count_rust_d_d_a8e0b0c5d0950086"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8e0b0c5d0950086)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8e0b0c5d0950086)]
    fn reference_a8e0b0c5d0950086(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8e0b0c5d0950086"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5879a784823656ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5879A784823656EE,
        GROUP_NAME,
        "count_rust_d_d_0_3_5879a784823656ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5879a784823656ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5879a784823656ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5879a784823656ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5879a784823656ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5879a784823656ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5879a784823656ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5879a784823656ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5879a784823656ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5879a784823656ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5879a784823656ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5879a784823656ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5879a784823656ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5879a784823656ee)]
    fn rust_5879a784823656ee(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5879a784823656ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5879a784823656ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5879A784823656EE,
        GROUP_NAME,
        "count_rust_d_d_0_3_5879a784823656ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5879a784823656ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5879a784823656ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5879a784823656ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5879a784823656ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5879a784823656ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5879a784823656ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5879a784823656ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5879a784823656ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5879a784823656ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5879a784823656ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5879a784823656ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5879a784823656ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5879a784823656ee)]
    fn reference_5879a784823656ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5879a784823656ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee374a8ece321a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE374A8ECE321A2F,
        GROUP_NAME,
        "count_rust_d_d_0_2_ee374a8ece321a2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee374a8ece321a2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee374a8ece321a2f)]
    fn rust_ee374a8ece321a2f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee374a8ece321a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee374a8ece321a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE374A8ECE321A2F,
        GROUP_NAME,
        "count_rust_d_d_0_2_ee374a8ece321a2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee374a8ece321a2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee374a8ece321a2f)]
    fn reference_ee374a8ece321a2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee374a8ece321a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_569d469f16ae47a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_569D469F16AE47A8, GROUP_NAME, "count_pcre_d_569d469f16ae47a8")]
    #[bench::empty(args = (0usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_569d469f16ae47a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_569d469f16ae47a8)]
    fn native_569d469f16ae47a8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_569d469f16ae47a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_569d469f16ae47a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_569D469F16AE47A8, GROUP_NAME, "count_rust_d_569d469f16ae47a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_569d469f16ae47a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_569d469f16ae47a8)]
    fn rust_569d469f16ae47a8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_569d469f16ae47a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_569d469f16ae47a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_569D469F16AE47A8,
        GROUP_NAME,
        "count_rust_d_569d469f16ae47a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_569d469f16ae47a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_569d469f16ae47a8)]
    fn reference_569d469f16ae47a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_569d469f16ae47a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f25cba0b6dd167a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F25CBA0B6DD167A5,
        GROUP_NAME,
        "count_rust_begin_certificate_r_n_f25cba0b6dd167a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f25cba0b6dd167a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f25cba0b6dd167a5)]
    fn rust_f25cba0b6dd167a5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f25cba0b6dd167a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25cba0b6dd167a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25CBA0B6DD167A5,
        GROUP_NAME,
        "count_rust_begin_certificate_r_n_f25cba0b6dd167a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25cba0b6dd167a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25cba0b6dd167a5)]
    fn reference_f25cba0b6dd167a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25cba0b6dd167a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b046ee9cf4f9e4ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B046EE9CF4F9E4FF,
        GROUP_NAME,
        "count_rust_begin_certificate_n_n_b046ee9cf4f9e4ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b046ee9cf4f9e4ff)]
    fn rust_b046ee9cf4f9e4ff(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b046ee9cf4f9e4ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b046ee9cf4f9e4ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B046EE9CF4F9E4FF,
        GROUP_NAME,
        "count_rust_begin_certificate_n_n_b046ee9cf4f9e4ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b046ee9cf4f9e4ff)]
    fn reference_b046ee9cf4f9e4ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b046ee9cf4f9e4ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d16ad3d40029d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D16AD3D40029D5D,
        GROUP_NAME,
        "count_pcre_w_5_s_s_3d16ad3d40029d5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d16ad3d40029d5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d16ad3d40029d5d)]
    fn native_3d16ad3d40029d5d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d16ad3d40029d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d16ad3d40029d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D16AD3D40029D5D,
        GROUP_NAME,
        "count_rust_w_5_s_s_3d16ad3d40029d5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d16ad3d40029d5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d16ad3d40029d5d)]
    fn rust_3d16ad3d40029d5d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d16ad3d40029d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d16ad3d40029d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D16AD3D40029D5D,
        GROUP_NAME,
        "count_rust_w_5_s_s_3d16ad3d40029d5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d16ad3d40029d5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d16ad3d40029d5d)]
    fn reference_3d16ad3d40029d5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d16ad3d40029d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c539e8c999428ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C539E8C999428AE,
        GROUP_NAME,
        "count_rust_a_f_d_40_7c539e8c999428ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c539e8c999428ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c539e8c999428ae)]
    fn rust_7c539e8c999428ae(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c539e8c999428ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c539e8c999428ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C539E8C999428AE,
        GROUP_NAME,
        "count_rust_a_f_d_40_7c539e8c999428ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c539e8c999428ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c539e8c999428ae)]
    fn reference_7c539e8c999428ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c539e8c999428ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39aa3f80e0005a0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39AA3F80E0005A0C,
        GROUP_NAME,
        "count_pcre_d_1_2_d_39aa3f80e0005a0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39aa3f80e0005a0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39aa3f80e0005a0c)]
    fn native_39aa3f80e0005a0c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39aa3f80e0005a0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39aa3f80e0005a0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39AA3F80E0005A0C,
        GROUP_NAME,
        "count_rust_d_1_2_d_39aa3f80e0005a0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39aa3f80e0005a0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39aa3f80e0005a0c)]
    fn rust_39aa3f80e0005a0c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39aa3f80e0005a0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39aa3f80e0005a0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39AA3F80E0005A0C,
        GROUP_NAME,
        "count_rust_d_1_2_d_39aa3f80e0005a0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39aa3f80e0005a0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39aa3f80e0005a0c)]
    fn reference_39aa3f80e0005a0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39aa3f80e0005a0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c81aec8af35358f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C81AEC8AF35358F8,
        GROUP_NAME,
        "count_pcre_gems_gems_dirname_rest_c81aec8af35358f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c81aec8af35358f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c81aec8af35358f8)]
    fn native_c81aec8af35358f8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c81aec8af35358f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c81aec8af35358f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C81AEC8AF35358F8,
        GROUP_NAME,
        "count_rust_gems_gems_dirname_rest_c81aec8af35358f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c81aec8af35358f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c81aec8af35358f8)]
    fn rust_c81aec8af35358f8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c81aec8af35358f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c81aec8af35358f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C81AEC8AF35358F8,
        GROUP_NAME,
        "count_rust_gems_gems_dirname_rest_c81aec8af35358f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c81aec8af35358f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c81aec8af35358f8)]
    fn reference_c81aec8af35358f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c81aec8af35358f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70923bcc6f86a753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70923BCC6F86A753,
        GROUP_NAME,
        "count_rust_s_w_w_s_70923bcc6f86a753"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70923bcc6f86a753)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70923bcc6f86a753)]
    fn rust_70923bcc6f86a753(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70923bcc6f86a753"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70923bcc6f86a753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70923BCC6F86A753,
        GROUP_NAME,
        "count_rust_s_w_w_s_70923bcc6f86a753"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70923bcc6f86a753)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70923bcc6f86a753)]
    fn reference_70923bcc6f86a753(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70923bcc6f86a753"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09d42d23f25ca2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09D42D23F25CA2B7,
        GROUP_NAME,
        "count_rust_s_supported_lts_versions_09d42d23f25ca2b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09d42d23f25ca2b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09d42d23f25ca2b7)]
    fn rust_09d42d23f25ca2b7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09d42d23f25ca2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09d42d23f25ca2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09D42D23F25CA2B7,
        GROUP_NAME,
        "count_rust_s_supported_lts_versions_09d42d23f25ca2b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09d42d23f25ca2b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09d42d23f25ca2b7)]
    fn reference_09d42d23f25ca2b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09d42d23f25ca2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_148910335874432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_148910335874432D,
        GROUP_NAME,
        "count_pcre_w_0_4_w_148910335874432d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_148910335874432d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_148910335874432d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_148910335874432d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_148910335874432d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_148910335874432d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_148910335874432d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_148910335874432d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_148910335874432d)]
    #[bench::space_run(args = (8usize), setup = setup_native_148910335874432d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_148910335874432d)]
    #[bench::alternating(args = (10usize), setup = setup_native_148910335874432d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_148910335874432d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_148910335874432d)]
    fn native_148910335874432d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_148910335874432d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_148910335874432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_148910335874432D,
        GROUP_NAME,
        "count_rust_w_0_4_w_148910335874432d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_148910335874432d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_148910335874432d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_148910335874432d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_148910335874432d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_148910335874432d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_148910335874432d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_148910335874432d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_148910335874432d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_148910335874432d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_148910335874432d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_148910335874432d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_148910335874432d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_148910335874432d)]
    fn rust_148910335874432d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_148910335874432d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_148910335874432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_148910335874432D,
        GROUP_NAME,
        "count_rust_w_0_4_w_148910335874432d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_148910335874432d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_148910335874432d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_148910335874432d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_148910335874432d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_148910335874432d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_148910335874432d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_148910335874432d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_148910335874432d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_148910335874432d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_148910335874432d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_148910335874432d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_148910335874432d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_148910335874432d)]
    fn reference_148910335874432d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_148910335874432d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_773e902954bf72c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_773E902954BF72C7,
        GROUP_NAME,
        "count_pcre_d_2_d_2_773e902954bf72c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_773e902954bf72c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_773e902954bf72c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_773e902954bf72c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_773e902954bf72c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_773e902954bf72c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_773e902954bf72c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_773e902954bf72c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_773e902954bf72c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_773e902954bf72c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_773e902954bf72c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_773e902954bf72c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_773e902954bf72c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_773e902954bf72c7)]
    fn native_773e902954bf72c7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_773e902954bf72c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_773e902954bf72c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_773E902954BF72C7,
        GROUP_NAME,
        "count_rust_d_2_d_2_773e902954bf72c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_773e902954bf72c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_773e902954bf72c7)]
    fn rust_773e902954bf72c7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_773e902954bf72c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773e902954bf72c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773E902954BF72C7,
        GROUP_NAME,
        "count_rust_d_2_d_2_773e902954bf72c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773e902954bf72c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773e902954bf72c7)]
    fn reference_773e902954bf72c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773e902954bf72c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01be0febed910f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01BE0FEBED910F78,
        GROUP_NAME,
        "count_pcre_pattern_01be0febed910f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01be0febed910f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01be0febed910f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01be0febed910f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01be0febed910f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01be0febed910f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01be0febed910f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01be0febed910f78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01be0febed910f78)]
    #[bench::space_run(args = (8usize), setup = setup_native_01be0febed910f78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01be0febed910f78)]
    #[bench::alternating(args = (10usize), setup = setup_native_01be0febed910f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01be0febed910f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01be0febed910f78)]
    fn native_01be0febed910f78(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01be0febed910f78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01be0febed910f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01BE0FEBED910F78,
        GROUP_NAME,
        "count_rust_pattern_01be0febed910f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01be0febed910f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01be0febed910f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01be0febed910f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01be0febed910f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01be0febed910f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01be0febed910f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01be0febed910f78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01be0febed910f78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01be0febed910f78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01be0febed910f78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01be0febed910f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01be0febed910f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01be0febed910f78)]
    fn rust_01be0febed910f78(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01be0febed910f78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01be0febed910f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01BE0FEBED910F78,
        GROUP_NAME,
        "count_rust_pattern_01be0febed910f78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01be0febed910f78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01be0febed910f78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01be0febed910f78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01be0febed910f78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01be0febed910f78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01be0febed910f78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01be0febed910f78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01be0febed910f78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01be0febed910f78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01be0febed910f78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01be0febed910f78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01be0febed910f78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01be0febed910f78)]
    fn reference_01be0febed910f78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01be0febed910f78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e583d18982e1e66a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E583D18982E1E66A,
        GROUP_NAME,
        "count_pcre_blockquote_blockquote_iframe_e583d18982e1e66a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e583d18982e1e66a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e583d18982e1e66a)]
    fn native_e583d18982e1e66a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e583d18982e1e66a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e583d18982e1e66a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E583D18982E1E66A,
        GROUP_NAME,
        "count_rust_blockquote_blockquote_iframe_e583d18982e1e66a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e583d18982e1e66a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e583d18982e1e66a)]
    fn rust_e583d18982e1e66a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e583d18982e1e66a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e583d18982e1e66a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E583D18982E1E66A,
        GROUP_NAME,
        "count_rust_blockquote_blockquote_iframe_e583d18982e1e66a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e583d18982e1e66a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e583d18982e1e66a)]
    fn reference_e583d18982e1e66a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e583d18982e1e66a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe190416073ce97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FE190416073CE97A, GROUP_NAME, "count_pcre_w_fe190416073ce97a")]
    #[bench::empty(args = (0usize), setup = setup_native_fe190416073ce97a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe190416073ce97a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe190416073ce97a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe190416073ce97a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe190416073ce97a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe190416073ce97a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe190416073ce97a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe190416073ce97a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe190416073ce97a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe190416073ce97a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe190416073ce97a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe190416073ce97a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe190416073ce97a)]
    fn native_fe190416073ce97a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe190416073ce97a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe190416073ce97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FE190416073CE97A, GROUP_NAME, "count_rust_w_fe190416073ce97a")]
    #[bench::empty(args = (0usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe190416073ce97a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe190416073ce97a)]
    fn rust_fe190416073ce97a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe190416073ce97a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe190416073ce97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE190416073CE97A,
        GROUP_NAME,
        "count_rust_w_fe190416073ce97a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe190416073ce97a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe190416073ce97a)]
    fn reference_fe190416073ce97a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe190416073ce97a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e3779a703d7c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E3779A703D7C7EE,
        GROUP_NAME,
        "count_pcre_release_s_version_d_5e3779a703d7c7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e3779a703d7c7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e3779a703d7c7ee)]
    fn native_5e3779a703d7c7ee(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e3779a703d7c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e3779a703d7c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E3779A703D7C7EE,
        GROUP_NAME,
        "count_rust_release_s_version_d_5e3779a703d7c7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e3779a703d7c7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e3779a703d7c7ee)]
    fn rust_5e3779a703d7c7ee(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e3779a703d7c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e3779a703d7c7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E3779A703D7C7EE,
        GROUP_NAME,
        "count_rust_release_s_version_d_5e3779a703d7c7ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e3779a703d7c7ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e3779a703d7c7ee)]
    fn reference_5e3779a703d7c7ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e3779a703d7c7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93c5343ffdd50b95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93C5343FFDD50B95,
        GROUP_NAME,
        "count_pcre_unsigned_s_a_z_93c5343ffdd50b95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::space_run(args = (8usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::alternating(args = (10usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93c5343ffdd50b95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93c5343ffdd50b95)]
    fn native_93c5343ffdd50b95(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93c5343ffdd50b95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93c5343ffdd50b95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93C5343FFDD50B95,
        GROUP_NAME,
        "count_rust_unsigned_s_a_z_93c5343ffdd50b95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93c5343ffdd50b95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93c5343ffdd50b95)]
    fn rust_93c5343ffdd50b95(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93c5343ffdd50b95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93c5343ffdd50b95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93C5343FFDD50B95,
        GROUP_NAME,
        "count_rust_unsigned_s_a_z_93c5343ffdd50b95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93c5343ffdd50b95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93c5343ffdd50b95)]
    fn reference_93c5343ffdd50b95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93c5343ffdd50b95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a97a7c7d14f8935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A97A7C7D14F8935,
        GROUP_NAME,
        "count_pcre_a_z_2_3_5a97a7c7d14f8935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a97a7c7d14f8935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a97a7c7d14f8935)]
    fn native_5a97a7c7d14f8935(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a97a7c7d14f8935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a97a7c7d14f8935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A97A7C7D14F8935,
        GROUP_NAME,
        "count_rust_a_z_2_3_5a97a7c7d14f8935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a97a7c7d14f8935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a97a7c7d14f8935)]
    fn rust_5a97a7c7d14f8935(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a97a7c7d14f8935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a97a7c7d14f8935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A97A7C7D14F8935,
        GROUP_NAME,
        "count_rust_a_z_2_3_5a97a7c7d14f8935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a97a7c7d14f8935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a97a7c7d14f8935)]
    fn reference_5a97a7c7d14f8935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a97a7c7d14f8935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38b62eab8267a2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38B62EAB8267A2A8,
        GROUP_NAME,
        "count_pcre_pattern_38b62eab8267a2a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38b62eab8267a2a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38b62eab8267a2a8)]
    fn native_38b62eab8267a2a8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38b62eab8267a2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38b62eab8267a2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38B62EAB8267A2A8,
        GROUP_NAME,
        "count_rust_pattern_38b62eab8267a2a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38b62eab8267a2a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38b62eab8267a2a8)]
    fn rust_38b62eab8267a2a8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38b62eab8267a2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38b62eab8267a2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38B62EAB8267A2A8,
        GROUP_NAME,
        "count_rust_pattern_38b62eab8267a2a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38b62eab8267a2a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38b62eab8267a2a8)]
    fn reference_38b62eab8267a2a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38b62eab8267a2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d69e49ddcb1688d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D69E49DDCB1688D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5d69e49ddcb1688d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d69e49ddcb1688d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d69e49ddcb1688d)]
    fn rust_5d69e49ddcb1688d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d69e49ddcb1688d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d69e49ddcb1688d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D69E49DDCB1688D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5d69e49ddcb1688d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d69e49ddcb1688d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d69e49ddcb1688d)]
    fn reference_5d69e49ddcb1688d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d69e49ddcb1688d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7576ad8d0626c025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7576AD8D0626C025, GROUP_NAME, "count_rust_s_s_7576ad8d0626c025")]
    #[bench::empty(args = (0usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7576ad8d0626c025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7576ad8d0626c025)]
    fn rust_7576ad8d0626c025(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7576ad8d0626c025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7576ad8d0626c025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7576AD8D0626C025,
        GROUP_NAME,
        "count_rust_s_s_7576ad8d0626c025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7576ad8d0626c025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7576ad8d0626c025)]
    fn reference_7576ad8d0626c025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7576ad8d0626c025"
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
                criterion::BenchmarkId::new(RUST_43E684CFA8229C4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43e684cfa8229c4f(regime);
                    bencher.iter(|| rust_43e684cfa8229c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43E684CFA8229C4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43e684cfa8229c4f(regime);
                    bencher.iter(|| reference_43e684cfa8229c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCFA3012EE7781C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcfa3012ee7781c9(regime);
                    bencher.iter(|| rust_dcfa3012ee7781c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCFA3012EE7781C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcfa3012ee7781c9(regime);
                    bencher.iter(|| reference_dcfa3012ee7781c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39F1AB11E8292887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39f1ab11e8292887(regime);
                    bencher.iter(|| native_39f1ab11e8292887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39F1AB11E8292887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39f1ab11e8292887(regime);
                    bencher.iter(|| rust_39f1ab11e8292887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39F1AB11E8292887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39f1ab11e8292887(regime);
                    bencher.iter(|| reference_39f1ab11e8292887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7445483E65E28FB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7445483e65e28fb6(regime);
                    bencher.iter(|| native_7445483e65e28fb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7445483E65E28FB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7445483e65e28fb6(regime);
                    bencher.iter(|| rust_7445483e65e28fb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7445483E65E28FB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7445483e65e28fb6(regime);
                    bencher.iter(|| reference_7445483e65e28fb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC7C4589E73A12A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc7c4589e73a12a(regime);
                    bencher.iter(|| rust_bdc7c4589e73a12a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC7C4589E73A12A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc7c4589e73a12a(regime);
                    bencher.iter(|| reference_bdc7c4589e73a12a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93F5E67C1E9CCF62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93f5e67c1e9ccf62(regime);
                    bencher.iter(|| rust_93f5e67c1e9ccf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93F5E67C1E9CCF62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93f5e67c1e9ccf62(regime);
                    bencher.iter(|| reference_93f5e67c1e9ccf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1CDEB16B624D396.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1cdeb16b624d396(regime);
                    bencher.iter(|| rust_d1cdeb16b624d396(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1CDEB16B624D396.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1cdeb16b624d396(regime);
                    bencher.iter(|| reference_d1cdeb16b624d396(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC460589E70C167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc460589e70c167(regime);
                    bencher.iter(|| rust_bdc460589e70c167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC460589E70C167.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc460589e70c167(regime);
                    bencher.iter(|| reference_bdc460589e70c167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52AC05FF660CB75B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52ac05ff660cb75b(regime);
                    bencher.iter(|| rust_52ac05ff660cb75b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52AC05FF660CB75B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52ac05ff660cb75b(regime);
                    bencher.iter(|| reference_52ac05ff660cb75b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8E0B0C5D0950086.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8e0b0c5d0950086(regime);
                    bencher.iter(|| rust_a8e0b0c5d0950086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8E0B0C5D0950086.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8e0b0c5d0950086(regime);
                    bencher.iter(|| reference_a8e0b0c5d0950086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5879A784823656EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5879a784823656ee(regime);
                    bencher.iter(|| rust_5879a784823656ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5879A784823656EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5879a784823656ee(regime);
                    bencher.iter(|| reference_5879a784823656ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE374A8ECE321A2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee374a8ece321a2f(regime);
                    bencher.iter(|| rust_ee374a8ece321a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE374A8ECE321A2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee374a8ece321a2f(regime);
                    bencher.iter(|| reference_ee374a8ece321a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_569D469F16AE47A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_569d469f16ae47a8(regime);
                    bencher.iter(|| native_569d469f16ae47a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_569D469F16AE47A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_569d469f16ae47a8(regime);
                    bencher.iter(|| rust_569d469f16ae47a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_569D469F16AE47A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_569d469f16ae47a8(regime);
                    bencher.iter(|| reference_569d469f16ae47a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F25CBA0B6DD167A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f25cba0b6dd167a5(regime);
                    bencher.iter(|| rust_f25cba0b6dd167a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25CBA0B6DD167A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25cba0b6dd167a5(regime);
                    bencher.iter(|| reference_f25cba0b6dd167a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B046EE9CF4F9E4FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b046ee9cf4f9e4ff(regime);
                    bencher.iter(|| rust_b046ee9cf4f9e4ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B046EE9CF4F9E4FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b046ee9cf4f9e4ff(regime);
                    bencher.iter(|| reference_b046ee9cf4f9e4ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D16AD3D40029D5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d16ad3d40029d5d(regime);
                    bencher.iter(|| native_3d16ad3d40029d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D16AD3D40029D5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d16ad3d40029d5d(regime);
                    bencher.iter(|| rust_3d16ad3d40029d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D16AD3D40029D5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d16ad3d40029d5d(regime);
                    bencher.iter(|| reference_3d16ad3d40029d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C539E8C999428AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c539e8c999428ae(regime);
                    bencher.iter(|| rust_7c539e8c999428ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C539E8C999428AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c539e8c999428ae(regime);
                    bencher.iter(|| reference_7c539e8c999428ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39AA3F80E0005A0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39aa3f80e0005a0c(regime);
                    bencher.iter(|| native_39aa3f80e0005a0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39AA3F80E0005A0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39aa3f80e0005a0c(regime);
                    bencher.iter(|| rust_39aa3f80e0005a0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39AA3F80E0005A0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39aa3f80e0005a0c(regime);
                    bencher.iter(|| reference_39aa3f80e0005a0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C81AEC8AF35358F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c81aec8af35358f8(regime);
                    bencher.iter(|| native_c81aec8af35358f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C81AEC8AF35358F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c81aec8af35358f8(regime);
                    bencher.iter(|| rust_c81aec8af35358f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C81AEC8AF35358F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c81aec8af35358f8(regime);
                    bencher.iter(|| reference_c81aec8af35358f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70923BCC6F86A753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70923bcc6f86a753(regime);
                    bencher.iter(|| rust_70923bcc6f86a753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70923BCC6F86A753.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70923bcc6f86a753(regime);
                    bencher.iter(|| reference_70923bcc6f86a753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09D42D23F25CA2B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09d42d23f25ca2b7(regime);
                    bencher.iter(|| rust_09d42d23f25ca2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09D42D23F25CA2B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09d42d23f25ca2b7(regime);
                    bencher.iter(|| reference_09d42d23f25ca2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_148910335874432D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_148910335874432d(regime);
                    bencher.iter(|| native_148910335874432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_148910335874432D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_148910335874432d(regime);
                    bencher.iter(|| rust_148910335874432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_148910335874432D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_148910335874432d(regime);
                    bencher.iter(|| reference_148910335874432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_773E902954BF72C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_773e902954bf72c7(regime);
                    bencher.iter(|| native_773e902954bf72c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_773E902954BF72C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_773e902954bf72c7(regime);
                    bencher.iter(|| rust_773e902954bf72c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773E902954BF72C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773e902954bf72c7(regime);
                    bencher.iter(|| reference_773e902954bf72c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01BE0FEBED910F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01be0febed910f78(regime);
                    bencher.iter(|| native_01be0febed910f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01BE0FEBED910F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01be0febed910f78(regime);
                    bencher.iter(|| rust_01be0febed910f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01BE0FEBED910F78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01be0febed910f78(regime);
                    bencher.iter(|| reference_01be0febed910f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E583D18982E1E66A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e583d18982e1e66a(regime);
                    bencher.iter(|| native_e583d18982e1e66a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E583D18982E1E66A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e583d18982e1e66a(regime);
                    bencher.iter(|| rust_e583d18982e1e66a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E583D18982E1E66A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e583d18982e1e66a(regime);
                    bencher.iter(|| reference_e583d18982e1e66a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE190416073CE97A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe190416073ce97a(regime);
                    bencher.iter(|| native_fe190416073ce97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE190416073CE97A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe190416073ce97a(regime);
                    bencher.iter(|| rust_fe190416073ce97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE190416073CE97A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe190416073ce97a(regime);
                    bencher.iter(|| reference_fe190416073ce97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E3779A703D7C7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e3779a703d7c7ee(regime);
                    bencher.iter(|| native_5e3779a703d7c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E3779A703D7C7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e3779a703d7c7ee(regime);
                    bencher.iter(|| rust_5e3779a703d7c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E3779A703D7C7EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e3779a703d7c7ee(regime);
                    bencher.iter(|| reference_5e3779a703d7c7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93C5343FFDD50B95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93c5343ffdd50b95(regime);
                    bencher.iter(|| native_93c5343ffdd50b95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93C5343FFDD50B95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93c5343ffdd50b95(regime);
                    bencher.iter(|| rust_93c5343ffdd50b95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93C5343FFDD50B95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93c5343ffdd50b95(regime);
                    bencher.iter(|| reference_93c5343ffdd50b95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A97A7C7D14F8935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a97a7c7d14f8935(regime);
                    bencher.iter(|| native_5a97a7c7d14f8935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A97A7C7D14F8935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a97a7c7d14f8935(regime);
                    bencher.iter(|| rust_5a97a7c7d14f8935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A97A7C7D14F8935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a97a7c7d14f8935(regime);
                    bencher.iter(|| reference_5a97a7c7d14f8935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38B62EAB8267A2A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38b62eab8267a2a8(regime);
                    bencher.iter(|| native_38b62eab8267a2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38B62EAB8267A2A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38b62eab8267a2a8(regime);
                    bencher.iter(|| rust_38b62eab8267a2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38B62EAB8267A2A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38b62eab8267a2a8(regime);
                    bencher.iter(|| reference_38b62eab8267a2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D69E49DDCB1688D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d69e49ddcb1688d(regime);
                    bencher.iter(|| rust_5d69e49ddcb1688d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D69E49DDCB1688D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d69e49ddcb1688d(regime);
                    bencher.iter(|| reference_5d69e49ddcb1688d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7576AD8D0626C025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7576ad8d0626c025(regime);
                    bencher.iter(|| rust_7576ad8d0626c025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7576AD8D0626C025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7576ad8d0626c025(regime);
                    bencher.iter(|| reference_7576ad8d0626c025(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_43E684CFA8229C4F , REFERENCE_43E684CFA8229C4F , RUST_DCFA3012EE7781C9 , REFERENCE_DCFA3012EE7781C9 , NATIVE_39F1AB11E8292887 , RUST_39F1AB11E8292887 , REFERENCE_39F1AB11E8292887 , NATIVE_7445483E65E28FB6 , RUST_7445483E65E28FB6 , REFERENCE_7445483E65E28FB6 , RUST_BDC7C4589E73A12A , REFERENCE_BDC7C4589E73A12A , RUST_93F5E67C1E9CCF62 , REFERENCE_93F5E67C1E9CCF62 , RUST_D1CDEB16B624D396 , REFERENCE_D1CDEB16B624D396 , RUST_BDC460589E70C167 , REFERENCE_BDC460589E70C167 , RUST_52AC05FF660CB75B , REFERENCE_52AC05FF660CB75B , RUST_A8E0B0C5D0950086 , REFERENCE_A8E0B0C5D0950086 , RUST_5879A784823656EE , REFERENCE_5879A784823656EE , RUST_EE374A8ECE321A2F , REFERENCE_EE374A8ECE321A2F , NATIVE_569D469F16AE47A8 , RUST_569D469F16AE47A8 , REFERENCE_569D469F16AE47A8 , RUST_F25CBA0B6DD167A5 , REFERENCE_F25CBA0B6DD167A5 , RUST_B046EE9CF4F9E4FF , REFERENCE_B046EE9CF4F9E4FF , NATIVE_3D16AD3D40029D5D , RUST_3D16AD3D40029D5D , REFERENCE_3D16AD3D40029D5D , RUST_7C539E8C999428AE , REFERENCE_7C539E8C999428AE , NATIVE_39AA3F80E0005A0C , RUST_39AA3F80E0005A0C , REFERENCE_39AA3F80E0005A0C , NATIVE_C81AEC8AF35358F8 , RUST_C81AEC8AF35358F8 , REFERENCE_C81AEC8AF35358F8 , RUST_70923BCC6F86A753 , REFERENCE_70923BCC6F86A753 , RUST_09D42D23F25CA2B7 , REFERENCE_09D42D23F25CA2B7 , NATIVE_148910335874432D , RUST_148910335874432D , REFERENCE_148910335874432D , NATIVE_773E902954BF72C7 , RUST_773E902954BF72C7 , REFERENCE_773E902954BF72C7 , NATIVE_01BE0FEBED910F78 , RUST_01BE0FEBED910F78 , REFERENCE_01BE0FEBED910F78 , NATIVE_E583D18982E1E66A , RUST_E583D18982E1E66A , REFERENCE_E583D18982E1E66A , NATIVE_FE190416073CE97A , RUST_FE190416073CE97A , REFERENCE_FE190416073CE97A , NATIVE_5E3779A703D7C7EE , RUST_5E3779A703D7C7EE , REFERENCE_5E3779A703D7C7EE , NATIVE_93C5343FFDD50B95 , RUST_93C5343FFDD50B95 , REFERENCE_93C5343FFDD50B95 , NATIVE_5A97A7C7D14F8935 , RUST_5A97A7C7D14F8935 , REFERENCE_5A97A7C7D14F8935 , NATIVE_38B62EAB8267A2A8 , RUST_38B62EAB8267A2A8 , REFERENCE_38B62EAB8267A2A8 , RUST_5D69E49DDCB1688D , REFERENCE_5D69E49DDCB1688D , RUST_7576AD8D0626C025 , REFERENCE_7576AD8D0626C025] , } , } ,);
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
