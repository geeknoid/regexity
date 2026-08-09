//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_000";
regexity::regex!(Native0, "(WinNT4.0)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(WinNT4.0)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([\\x7f-\\x9f])", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([\\x7f-\\x9f])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([^-a-zA-Z0-9!*+\\/])", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([^-a-zA-Z0-9!*+\\/])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([^\\x20-\\x7E])", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([^\\x20-\\x7E])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([\\u0300-\\u036f]|[\\u1AB0-\\u1AFF]|[\\u1DC0-\\u1DFF]|[\\u20D0-\\u20FF])",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([\\u0300-\\u036f]|[\\u1AB0-\\u1AFF]|[\\u1DC0-\\u1DFF]|[\\u20D0-\\u20FF])",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([^a-zA-Z0-9_.\\-\\/ ])", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([^a-zA-Z0-9_.\\-\\/ ])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([[:^ascii:]])", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([[:^ascii:]])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([^a-zA-Z0-9_\\-.])", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([^a-zA-Z0-9_\\-.])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([^A-Za-z0-9\\-_.!~*'()])", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([^A-Za-z0-9\\-_.!~*'()])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([^\\x00-\\x7F])", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([^\\x00-\\x7F])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(\\d\\d\\d\\d)(\\d\\d)(\\d\\d)T(\\d\\d)(\\d\\d)(\\d\\d)Z",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(\\d\\d\\d\\d)(\\d\\d)(\\d\\d)T(\\d\\d)(\\d\\d)(\\d\\d)Z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([a-z\\d])([A-Z])", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([a-z\\d])([A-Z])", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(CF)(Network)/808\\.(\\d)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(CF)(Network)/808\\.(\\d)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(CF)(Network)/711\\.(\\d)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(CF)(Network)/711\\.(\\d)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(CF)(Network)/758\\.(\\d)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(CF)(Network)/758\\.(\\d)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(CF)(Network)/(760)\\.(\\d)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(CF)(Network)/(760)\\.(\\d)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(CF)(Network)/(720)\\.(\\d)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(CF)(Network)/(720)\\.(\\d)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?i)msie [2-8]", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?i)msie [2-8]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?i)msie [2-9]", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?i)msie [2-9]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[-_.\\s]([a-zA-Z0-9])", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[-_.\\s]([a-zA-Z0-9])", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "[\\x00\\x01\\x10\\x11\\x40\\x41\\x50\\x51\\x80\\x81\\x90\\x91\\xC0\\xC1\\xD0\\xD1][\\x20-37][\\x00\\x20\\x40\\x60\\x80\\xA0\\xC0\\xE0]",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "[\\x00\\x01\\x10\\x11\\x40\\x41\\x50\\x51\\x80\\x81\\x90\\x91\\xC0\\xC1\\xD0\\xD1][\\x20-37][\\x00\\x20\\x40\\x60\\x80\\xA0\\xC0\\xE0]",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^\\x00]\\x00\\x00\\x00", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^\\x00]\\x00\\x00\\x00", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\stype=['\"]hidden['\"]\\s", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\stype=['\"]hidden['\"]\\s", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\w\\\"&\\\"\\w", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\w\\\"&\\\"\\w", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\w'\\.'\\w", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\w'\\.'\\w", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\w\\\"\\.\\\"\\w", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\w\\\"\\.\\\"\\w", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^\\\\]\\([^\\?]", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^\\\\]\\([^\\?]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^\\x00]\\x00[^\\x00]\\x00", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^\\x00]\\x00[^\\x00]\\x00", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "text_(\\S\\S)\\.", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "text_(\\S\\S)\\.", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    ", on (... ... .. )(..)(:..:.. ... ....)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    ", on (... ... .. )(..)(:..:.. ... ....)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " ( [^()\\s\\w\\d+\\-*&|!] ) ", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " ( [^()\\s\\w\\d+\\-*&|!] ) ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "%([yYmMdDhHiIsSwW])(\\w)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "%([yYmMdDhHiIsSwW])(\\w)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2251usize,
        id: "225266f961f73134",
        pattern: "(WinNT4.0)",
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
        index: 2455usize,
        id: "140e48928b89e15d",
        pattern: "([\\x7f-\\x9f])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 2473usize,
        id: "3554de85035eb760",
        pattern: "([^-a-zA-Z0-9!*+\\/])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 2530usize,
        id: "456e8909674fa6f1",
        pattern: "([^\\x20-\\x7E])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 2434usize,
        id: "8655578fd77ebeab",
        pattern: "([\\u0300-\\u036f]|[\\u1AB0-\\u1AFF]|[\\u1DC0-\\u1DFF]|[\\u20D0-\\u20FF])",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 2534usize,
        id: "a585cbc1d3db2753",
        pattern: "([^a-zA-Z0-9_.\\-\\/ ])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 2384usize,
        id: "b076b95c624d3993",
        pattern: "([[:^ascii:]])",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/dumpvar.pl",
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
        index: 2535usize,
        id: "b0ae67780b60f23a",
        pattern: "([^a-zA-Z0-9_\\-.])",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Util.pm",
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
        index: 2505usize,
        id: "c7e765811cb7c86f",
        pattern: "([^A-Za-z0-9\\-_.!~*'()])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 2529usize,
        id: "dbe5d583ff776526",
        pattern: "([^\\x00-\\x7F])",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Util.pm",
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
        index: 2774usize,
        id: "21ab6156f6b9fec5",
        pattern: "(\\d\\d\\d\\d)(\\d\\d)(\\d\\d)T(\\d\\d)(\\d\\d)(\\d\\d)Z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/corpus-hourly",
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
        index: 2557usize,
        id: "1fadf161512eca27",
        pattern: "([a-z\\d])([A-Z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/rails/plugin/plugin_generator.rb",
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
        index: 1867usize,
        id: "22102bb19d1bbe04",
        pattern: "(CF)(Network)/808\\.(\\d)",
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
        index: 1865usize,
        id: "ca7bf9bcda52dd03",
        pattern: "(CF)(Network)/711\\.(\\d)",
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
        index: 1866usize,
        id: "ed360b497f76da2c",
        pattern: "(CF)(Network)/758\\.(\\d)",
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
        index: 1863usize,
        id: "5acd510b6eb99e86",
        pattern: "(CF)(Network)/(760)\\.(\\d)",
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
        index: 1862usize,
        id: "cfbc01976a787b92",
        pattern: "(CF)(Network)/(720)\\.(\\d)",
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
        index: 1593usize,
        id: "26323afbc9161113",
        pattern: "(?i)msie [2-8]",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/AppController.php",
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
        index: 1594usize,
        id: "26363efbc91a00b6",
        pattern: "(?i)msie [2-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Users/statistics_data.ctp",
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
        index: 5440usize,
        id: "7df8de005b465f4b",
        pattern: "[-_.\\s]([a-zA-Z0-9])",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formulary.rb",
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
        index: 5819usize,
        id: "b5aa2f20cfd3da79",
        pattern: "[\\x00\\x01\\x10\\x11\\x40\\x41\\x50\\x51\\x80\\x81\\x90\\x91\\xC0\\xC1\\xD0\\xD1][\\x20-37][\\x00\\x20\\x40\\x60\\x80\\xA0\\xC0\\xE0]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.php",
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
        index: 6033usize,
        id: "5e2428d6148e1e7b",
        pattern: "[^\\x00]\\x00\\x00\\x00",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 8366usize,
        id: "c153395cc326f4ae",
        pattern: "\\stype=['\"]hidden['\"]\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/post.php",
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
        index: 8397usize,
        id: "0f3ae891af3184ff",
        pattern: "\\w\\\"&\\\"\\w",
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
        index: 8381usize,
        id: "2d5dd8be074f83c5",
        pattern: "\\w'\\.'\\w",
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
        index: 8398usize,
        id: "68eb13e1db56640f",
        pattern: "\\w\\\"\\.\\\"\\w",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5978usize,
        id: "d551aa07c6824422",
        pattern: "[^\\\\]\\([^\\?]",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/lint-rules-from-freqs",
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
        index: 6032usize,
        id: "3245ba80916bb50d",
        pattern: "[^\\x00]\\x00[^\\x00]\\x00",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 13808usize,
        id: "5452dc40cde2a24e",
        pattern: "text_(\\S\\S)\\.",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/lint-rules-from-freqs",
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
        index: 3265usize,
        id: "95981915d5a7477d",
        pattern: ", on (... ... .. )(..)(:..:.. ... ....)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/import-logs",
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
        index: 95usize,
        id: "ad8c524138be8f56",
        pattern: " ( [^()\\s\\w\\d+\\-*&|!] ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Theme.pm",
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
        index: 368usize,
        id: "bf074301371c784d",
        pattern: "%([yYmMdDhHiIsSwW])(\\w)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Serializer/Normalizer/DateIntervalNormalizer.php",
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
    fn setup_rust_225266f961f73134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_225266F961F73134,
        GROUP_NAME,
        "count_rust_winnt4_0_225266f961f73134"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_225266f961f73134)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_225266f961f73134)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_225266f961f73134)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_225266f961f73134)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_225266f961f73134)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_225266f961f73134)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_225266f961f73134)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_225266f961f73134)]
    #[bench::space_run(args = (8usize), setup = setup_rust_225266f961f73134)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_225266f961f73134)]
    #[bench::alternating(args = (10usize), setup = setup_rust_225266f961f73134)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_225266f961f73134)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_225266f961f73134)]
    fn rust_225266f961f73134(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_225266f961f73134"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_225266f961f73134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_225266F961F73134,
        GROUP_NAME,
        "count_rust_winnt4_0_225266f961f73134"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_225266f961f73134)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_225266f961f73134)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_225266f961f73134)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_225266f961f73134)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_225266f961f73134)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_225266f961f73134)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_225266f961f73134)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_225266f961f73134)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_225266f961f73134)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_225266f961f73134)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_225266f961f73134)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_225266f961f73134)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_225266f961f73134)]
    fn reference_225266f961f73134(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_225266f961f73134"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_140e48928b89e15d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_140E48928B89E15D,
        GROUP_NAME,
        "count_rust_x7f_x9f_140e48928b89e15d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_140e48928b89e15d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_140e48928b89e15d)]
    fn rust_140e48928b89e15d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_140e48928b89e15d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_140e48928b89e15d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_140E48928B89E15D,
        GROUP_NAME,
        "count_rust_x7f_x9f_140e48928b89e15d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_140e48928b89e15d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_140e48928b89e15d)]
    fn reference_140e48928b89e15d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_140e48928b89e15d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3554de85035eb760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3554DE85035EB760,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3554de85035eb760"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3554de85035eb760)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3554de85035eb760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3554de85035eb760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3554de85035eb760)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3554de85035eb760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3554de85035eb760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3554de85035eb760)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3554de85035eb760)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3554de85035eb760)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3554de85035eb760)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3554de85035eb760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3554de85035eb760)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3554de85035eb760)]
    fn rust_3554de85035eb760(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3554de85035eb760"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3554de85035eb760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3554DE85035EB760,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3554de85035eb760"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3554de85035eb760)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3554de85035eb760)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3554de85035eb760)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3554de85035eb760)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3554de85035eb760)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3554de85035eb760)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3554de85035eb760)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3554de85035eb760)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3554de85035eb760)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3554de85035eb760)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3554de85035eb760)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3554de85035eb760)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3554de85035eb760)]
    fn reference_3554de85035eb760(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3554de85035eb760"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_456e8909674fa6f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_456E8909674FA6F1,
        GROUP_NAME,
        "count_rust_x20_x7e_456e8909674fa6f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_456e8909674fa6f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_456e8909674fa6f1)]
    fn rust_456e8909674fa6f1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_456e8909674fa6f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_456e8909674fa6f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_456E8909674FA6F1,
        GROUP_NAME,
        "count_rust_x20_x7e_456e8909674fa6f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_456e8909674fa6f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_456e8909674fa6f1)]
    fn reference_456e8909674fa6f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_456e8909674fa6f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8655578fd77ebeab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8655578FD77EBEAB,
        GROUP_NAME,
        "count_rust_u0300_u036f_u1ab0_u1aff_8655578fd77ebeab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8655578fd77ebeab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8655578fd77ebeab)]
    fn rust_8655578fd77ebeab(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8655578fd77ebeab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8655578fd77ebeab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8655578FD77EBEAB,
        GROUP_NAME,
        "count_rust_u0300_u036f_u1ab0_u1aff_8655578fd77ebeab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8655578fd77ebeab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8655578fd77ebeab)]
    fn reference_8655578fd77ebeab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8655578fd77ebeab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a585cbc1d3db2753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A585CBC1D3DB2753,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a585cbc1d3db2753"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a585cbc1d3db2753)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a585cbc1d3db2753)]
    fn rust_a585cbc1d3db2753(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a585cbc1d3db2753"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a585cbc1d3db2753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A585CBC1D3DB2753,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a585cbc1d3db2753"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a585cbc1d3db2753)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a585cbc1d3db2753)]
    fn reference_a585cbc1d3db2753(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a585cbc1d3db2753"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b076b95c624d3993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B076B95C624D3993, GROUP_NAME, "count_rust_ascii_b076b95c624d3993")]
    #[bench::empty(args = (0usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b076b95c624d3993)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b076b95c624d3993)]
    fn rust_b076b95c624d3993(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b076b95c624d3993"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b076b95c624d3993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B076B95C624D3993,
        GROUP_NAME,
        "count_rust_ascii_b076b95c624d3993"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b076b95c624d3993)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b076b95c624d3993)]
    fn reference_b076b95c624d3993(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b076b95c624d3993"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0ae67780b60f23a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0AE67780B60F23A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b0ae67780b60f23a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0ae67780b60f23a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0ae67780b60f23a)]
    fn rust_b0ae67780b60f23a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0ae67780b60f23a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0ae67780b60f23a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0AE67780B60F23A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b0ae67780b60f23a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0ae67780b60f23a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0ae67780b60f23a)]
    fn reference_b0ae67780b60f23a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0ae67780b60f23a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7e765811cb7c86f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7E765811CB7C86F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7e765811cb7c86f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7e765811cb7c86f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7e765811cb7c86f)]
    fn rust_c7e765811cb7c86f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7e765811cb7c86f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7e765811cb7c86f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7E765811CB7C86F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7e765811cb7c86f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7e765811cb7c86f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7e765811cb7c86f)]
    fn reference_c7e765811cb7c86f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7e765811cb7c86f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbe5d583ff776526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBE5D583FF776526,
        GROUP_NAME,
        "count_rust_x00_x7f_dbe5d583ff776526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbe5d583ff776526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbe5d583ff776526)]
    fn rust_dbe5d583ff776526(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbe5d583ff776526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbe5d583ff776526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBE5D583FF776526,
        GROUP_NAME,
        "count_rust_x00_x7f_dbe5d583ff776526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbe5d583ff776526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbe5d583ff776526)]
    fn reference_dbe5d583ff776526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbe5d583ff776526"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21ab6156f6b9fec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21AB6156F6B9FEC5,
        GROUP_NAME,
        "count_pcre_d_d_d_d_21ab6156f6b9fec5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::space_run(args = (8usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::alternating(args = (10usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21ab6156f6b9fec5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21ab6156f6b9fec5)]
    fn native_21ab6156f6b9fec5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21ab6156f6b9fec5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21ab6156f6b9fec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21AB6156F6B9FEC5,
        GROUP_NAME,
        "count_rust_d_d_d_d_21ab6156f6b9fec5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21ab6156f6b9fec5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21ab6156f6b9fec5)]
    fn rust_21ab6156f6b9fec5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21ab6156f6b9fec5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21ab6156f6b9fec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21AB6156F6B9FEC5,
        GROUP_NAME,
        "count_rust_d_d_d_d_21ab6156f6b9fec5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21ab6156f6b9fec5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21ab6156f6b9fec5)]
    fn reference_21ab6156f6b9fec5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21ab6156f6b9fec5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fadf161512eca27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FADF161512ECA27,
        GROUP_NAME,
        "count_rust_a_z_d_a_1fadf161512eca27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fadf161512eca27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fadf161512eca27)]
    fn rust_1fadf161512eca27(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fadf161512eca27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fadf161512eca27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FADF161512ECA27,
        GROUP_NAME,
        "count_rust_a_z_d_a_1fadf161512eca27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fadf161512eca27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fadf161512eca27)]
    fn reference_1fadf161512eca27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fadf161512eca27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22102bb19d1bbe04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22102BB19D1BBE04,
        GROUP_NAME,
        "count_rust_cf_network_808_d_22102bb19d1bbe04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22102bb19d1bbe04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22102bb19d1bbe04)]
    fn rust_22102bb19d1bbe04(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22102bb19d1bbe04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22102bb19d1bbe04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22102BB19D1BBE04,
        GROUP_NAME,
        "count_rust_cf_network_808_d_22102bb19d1bbe04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22102bb19d1bbe04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22102bb19d1bbe04)]
    fn reference_22102bb19d1bbe04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22102bb19d1bbe04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca7bf9bcda52dd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA7BF9BCDA52DD03,
        GROUP_NAME,
        "count_rust_cf_network_711_d_ca7bf9bcda52dd03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca7bf9bcda52dd03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca7bf9bcda52dd03)]
    fn rust_ca7bf9bcda52dd03(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca7bf9bcda52dd03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca7bf9bcda52dd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA7BF9BCDA52DD03,
        GROUP_NAME,
        "count_rust_cf_network_711_d_ca7bf9bcda52dd03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca7bf9bcda52dd03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca7bf9bcda52dd03)]
    fn reference_ca7bf9bcda52dd03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca7bf9bcda52dd03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed360b497f76da2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED360B497F76DA2C,
        GROUP_NAME,
        "count_rust_cf_network_758_d_ed360b497f76da2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed360b497f76da2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed360b497f76da2c)]
    fn rust_ed360b497f76da2c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed360b497f76da2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed360b497f76da2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED360B497F76DA2C,
        GROUP_NAME,
        "count_rust_cf_network_758_d_ed360b497f76da2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed360b497f76da2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed360b497f76da2c)]
    fn reference_ed360b497f76da2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed360b497f76da2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5acd510b6eb99e86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ACD510B6EB99E86,
        GROUP_NAME,
        "count_rust_cf_network_760_d_5acd510b6eb99e86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5acd510b6eb99e86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5acd510b6eb99e86)]
    fn rust_5acd510b6eb99e86(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5acd510b6eb99e86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5acd510b6eb99e86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ACD510B6EB99E86,
        GROUP_NAME,
        "count_rust_cf_network_760_d_5acd510b6eb99e86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5acd510b6eb99e86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5acd510b6eb99e86)]
    fn reference_5acd510b6eb99e86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5acd510b6eb99e86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfbc01976a787b92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFBC01976A787B92,
        GROUP_NAME,
        "count_rust_cf_network_720_d_cfbc01976a787b92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfbc01976a787b92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfbc01976a787b92)]
    fn rust_cfbc01976a787b92(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfbc01976a787b92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfbc01976a787b92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFBC01976A787B92,
        GROUP_NAME,
        "count_rust_cf_network_720_d_cfbc01976a787b92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfbc01976a787b92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfbc01976a787b92)]
    fn reference_cfbc01976a787b92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfbc01976a787b92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26323afbc9161113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26323AFBC9161113,
        GROUP_NAME,
        "count_rust_i_msie_2_8_26323afbc9161113"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26323afbc9161113)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26323afbc9161113)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26323afbc9161113)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26323afbc9161113)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26323afbc9161113)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26323afbc9161113)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26323afbc9161113)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26323afbc9161113)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26323afbc9161113)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26323afbc9161113)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26323afbc9161113)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26323afbc9161113)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26323afbc9161113)]
    fn rust_26323afbc9161113(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26323afbc9161113"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26323afbc9161113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26323AFBC9161113,
        GROUP_NAME,
        "count_rust_i_msie_2_8_26323afbc9161113"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26323afbc9161113)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26323afbc9161113)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26323afbc9161113)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26323afbc9161113)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26323afbc9161113)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26323afbc9161113)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26323afbc9161113)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26323afbc9161113)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26323afbc9161113)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26323afbc9161113)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26323afbc9161113)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26323afbc9161113)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26323afbc9161113)]
    fn reference_26323afbc9161113(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26323afbc9161113"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26363efbc91a00b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26363EFBC91A00B6,
        GROUP_NAME,
        "count_rust_i_msie_2_9_26363efbc91a00b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26363efbc91a00b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26363efbc91a00b6)]
    fn rust_26363efbc91a00b6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26363efbc91a00b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26363efbc91a00b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26363EFBC91A00B6,
        GROUP_NAME,
        "count_rust_i_msie_2_9_26363efbc91a00b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26363efbc91a00b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26363efbc91a00b6)]
    fn reference_26363efbc91a00b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26363efbc91a00b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7df8de005b465f4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DF8DE005B465F4B,
        GROUP_NAME,
        "count_rust_s_a_za_z0_7df8de005b465f4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7df8de005b465f4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7df8de005b465f4b)]
    fn rust_7df8de005b465f4b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7df8de005b465f4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7df8de005b465f4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DF8DE005B465F4B,
        GROUP_NAME,
        "count_rust_s_a_za_z0_7df8de005b465f4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7df8de005b465f4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7df8de005b465f4b)]
    fn reference_7df8de005b465f4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7df8de005b465f4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5aa2f20cfd3da79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5AA2F20CFD3DA79,
        GROUP_NAME,
        "count_rust_x00_x01_x10_x11_b5aa2f20cfd3da79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5aa2f20cfd3da79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5aa2f20cfd3da79)]
    fn rust_b5aa2f20cfd3da79(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5aa2f20cfd3da79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5aa2f20cfd3da79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5AA2F20CFD3DA79,
        GROUP_NAME,
        "count_rust_x00_x01_x10_x11_b5aa2f20cfd3da79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5aa2f20cfd3da79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5aa2f20cfd3da79)]
    fn reference_b5aa2f20cfd3da79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5aa2f20cfd3da79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e2428d6148e1e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E2428D6148E1E7B,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_5e2428d6148e1e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e2428d6148e1e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e2428d6148e1e7b)]
    fn rust_5e2428d6148e1e7b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e2428d6148e1e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e2428d6148e1e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E2428D6148E1E7B,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_5e2428d6148e1e7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e2428d6148e1e7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e2428d6148e1e7b)]
    fn reference_5e2428d6148e1e7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e2428d6148e1e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c153395cc326f4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C153395CC326F4AE,
        GROUP_NAME,
        "count_rust_stype_hidden_s_c153395cc326f4ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c153395cc326f4ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c153395cc326f4ae)]
    fn rust_c153395cc326f4ae(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c153395cc326f4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c153395cc326f4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C153395CC326F4AE,
        GROUP_NAME,
        "count_rust_stype_hidden_s_c153395cc326f4ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c153395cc326f4ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c153395cc326f4ae)]
    fn reference_c153395cc326f4ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c153395cc326f4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f3ae891af3184ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F3AE891AF3184FF, GROUP_NAME, "count_rust_w_w_0f3ae891af3184ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f3ae891af3184ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f3ae891af3184ff)]
    fn rust_0f3ae891af3184ff(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f3ae891af3184ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f3ae891af3184ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F3AE891AF3184FF,
        GROUP_NAME,
        "count_rust_w_w_0f3ae891af3184ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f3ae891af3184ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f3ae891af3184ff)]
    fn reference_0f3ae891af3184ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f3ae891af3184ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d5dd8be074f83c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D5DD8BE074F83C5, GROUP_NAME, "count_rust_w_w_2d5dd8be074f83c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d5dd8be074f83c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d5dd8be074f83c5)]
    fn rust_2d5dd8be074f83c5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d5dd8be074f83c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d5dd8be074f83c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D5DD8BE074F83C5,
        GROUP_NAME,
        "count_rust_w_w_2d5dd8be074f83c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d5dd8be074f83c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d5dd8be074f83c5)]
    fn reference_2d5dd8be074f83c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d5dd8be074f83c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68eb13e1db56640f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68EB13E1DB56640F, GROUP_NAME, "count_rust_w_w_68eb13e1db56640f")]
    #[bench::empty(args = (0usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68eb13e1db56640f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68eb13e1db56640f)]
    fn rust_68eb13e1db56640f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68eb13e1db56640f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68eb13e1db56640f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68EB13E1DB56640F,
        GROUP_NAME,
        "count_rust_w_w_68eb13e1db56640f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68eb13e1db56640f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68eb13e1db56640f)]
    fn reference_68eb13e1db56640f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68eb13e1db56640f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d551aa07c6824422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D551AA07C6824422,
        GROUP_NAME,
        "count_rust_pattern_d551aa07c6824422"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d551aa07c6824422)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d551aa07c6824422)]
    fn rust_d551aa07c6824422(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d551aa07c6824422"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d551aa07c6824422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D551AA07C6824422,
        GROUP_NAME,
        "count_rust_pattern_d551aa07c6824422"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d551aa07c6824422)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d551aa07c6824422)]
    fn reference_d551aa07c6824422(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d551aa07c6824422"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3245ba80916bb50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3245BA80916BB50D,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_3245ba80916bb50d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3245ba80916bb50d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3245ba80916bb50d)]
    fn rust_3245ba80916bb50d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3245ba80916bb50d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3245ba80916bb50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3245BA80916BB50D,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_3245ba80916bb50d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3245ba80916bb50d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3245ba80916bb50d)]
    fn reference_3245ba80916bb50d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3245ba80916bb50d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5452dc40cde2a24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5452DC40CDE2A24E,
        GROUP_NAME,
        "count_pcre_text_s_s_5452dc40cde2a24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5452dc40cde2a24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5452dc40cde2a24e)]
    fn native_5452dc40cde2a24e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5452dc40cde2a24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5452dc40cde2a24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5452DC40CDE2A24E,
        GROUP_NAME,
        "count_rust_text_s_s_5452dc40cde2a24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5452dc40cde2a24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5452dc40cde2a24e)]
    fn rust_5452dc40cde2a24e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5452dc40cde2a24e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5452dc40cde2a24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5452DC40CDE2A24E,
        GROUP_NAME,
        "count_rust_text_s_s_5452dc40cde2a24e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5452dc40cde2a24e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5452dc40cde2a24e)]
    fn reference_5452dc40cde2a24e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5452dc40cde2a24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95981915d5a7477d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95981915D5A7477D, GROUP_NAME, "count_rust_on_95981915d5a7477d")]
    #[bench::empty(args = (0usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95981915d5a7477d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95981915d5a7477d)]
    fn rust_95981915d5a7477d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95981915d5a7477d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95981915d5a7477d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95981915D5A7477D,
        GROUP_NAME,
        "count_rust_on_95981915d5a7477d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95981915d5a7477d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95981915d5a7477d)]
    fn reference_95981915d5a7477d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95981915d5a7477d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad8c524138be8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD8C524138BE8F56,
        GROUP_NAME,
        "count_pcre_s_w_d_ad8c524138be8f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad8c524138be8f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad8c524138be8f56)]
    fn native_ad8c524138be8f56(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad8c524138be8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad8c524138be8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD8C524138BE8F56, GROUP_NAME, "count_rust_s_w_d_ad8c524138be8f56")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad8c524138be8f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad8c524138be8f56)]
    fn rust_ad8c524138be8f56(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad8c524138be8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad8c524138be8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD8C524138BE8F56,
        GROUP_NAME,
        "count_rust_s_w_d_ad8c524138be8f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad8c524138be8f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad8c524138be8f56)]
    fn reference_ad8c524138be8f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad8c524138be8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf074301371c784d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF074301371C784D,
        GROUP_NAME,
        "count_rust_yymmddhhiissww_w_bf074301371c784d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf074301371c784d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf074301371c784d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf074301371c784d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf074301371c784d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf074301371c784d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf074301371c784d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf074301371c784d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf074301371c784d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf074301371c784d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf074301371c784d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf074301371c784d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf074301371c784d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf074301371c784d)]
    fn rust_bf074301371c784d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf074301371c784d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf074301371c784d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF074301371C784D,
        GROUP_NAME,
        "count_rust_yymmddhhiissww_w_bf074301371c784d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf074301371c784d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf074301371c784d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf074301371c784d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf074301371c784d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf074301371c784d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf074301371c784d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf074301371c784d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf074301371c784d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf074301371c784d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf074301371c784d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf074301371c784d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf074301371c784d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf074301371c784d)]
    fn reference_bf074301371c784d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf074301371c784d"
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
                criterion::BenchmarkId::new(RUST_225266F961F73134.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_225266f961f73134(regime);
                    bencher.iter(|| rust_225266f961f73134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_225266F961F73134.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_225266f961f73134(regime);
                    bencher.iter(|| reference_225266f961f73134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_140E48928B89E15D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_140e48928b89e15d(regime);
                    bencher.iter(|| rust_140e48928b89e15d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_140E48928B89E15D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_140e48928b89e15d(regime);
                    bencher.iter(|| reference_140e48928b89e15d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3554DE85035EB760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3554de85035eb760(regime);
                    bencher.iter(|| rust_3554de85035eb760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3554DE85035EB760.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3554de85035eb760(regime);
                    bencher.iter(|| reference_3554de85035eb760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_456E8909674FA6F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_456e8909674fa6f1(regime);
                    bencher.iter(|| rust_456e8909674fa6f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_456E8909674FA6F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_456e8909674fa6f1(regime);
                    bencher.iter(|| reference_456e8909674fa6f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8655578FD77EBEAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8655578fd77ebeab(regime);
                    bencher.iter(|| rust_8655578fd77ebeab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8655578FD77EBEAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8655578fd77ebeab(regime);
                    bencher.iter(|| reference_8655578fd77ebeab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A585CBC1D3DB2753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a585cbc1d3db2753(regime);
                    bencher.iter(|| rust_a585cbc1d3db2753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A585CBC1D3DB2753.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a585cbc1d3db2753(regime);
                    bencher.iter(|| reference_a585cbc1d3db2753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B076B95C624D3993.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b076b95c624d3993(regime);
                    bencher.iter(|| rust_b076b95c624d3993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B076B95C624D3993.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b076b95c624d3993(regime);
                    bencher.iter(|| reference_b076b95c624d3993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0AE67780B60F23A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0ae67780b60f23a(regime);
                    bencher.iter(|| rust_b0ae67780b60f23a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0AE67780B60F23A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0ae67780b60f23a(regime);
                    bencher.iter(|| reference_b0ae67780b60f23a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7E765811CB7C86F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7e765811cb7c86f(regime);
                    bencher.iter(|| rust_c7e765811cb7c86f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7E765811CB7C86F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7e765811cb7c86f(regime);
                    bencher.iter(|| reference_c7e765811cb7c86f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBE5D583FF776526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbe5d583ff776526(regime);
                    bencher.iter(|| rust_dbe5d583ff776526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBE5D583FF776526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbe5d583ff776526(regime);
                    bencher.iter(|| reference_dbe5d583ff776526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21AB6156F6B9FEC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21ab6156f6b9fec5(regime);
                    bencher.iter(|| native_21ab6156f6b9fec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21AB6156F6B9FEC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21ab6156f6b9fec5(regime);
                    bencher.iter(|| rust_21ab6156f6b9fec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21AB6156F6B9FEC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21ab6156f6b9fec5(regime);
                    bencher.iter(|| reference_21ab6156f6b9fec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FADF161512ECA27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fadf161512eca27(regime);
                    bencher.iter(|| rust_1fadf161512eca27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FADF161512ECA27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fadf161512eca27(regime);
                    bencher.iter(|| reference_1fadf161512eca27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22102BB19D1BBE04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22102bb19d1bbe04(regime);
                    bencher.iter(|| rust_22102bb19d1bbe04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22102BB19D1BBE04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22102bb19d1bbe04(regime);
                    bencher.iter(|| reference_22102bb19d1bbe04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA7BF9BCDA52DD03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca7bf9bcda52dd03(regime);
                    bencher.iter(|| rust_ca7bf9bcda52dd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA7BF9BCDA52DD03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca7bf9bcda52dd03(regime);
                    bencher.iter(|| reference_ca7bf9bcda52dd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED360B497F76DA2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed360b497f76da2c(regime);
                    bencher.iter(|| rust_ed360b497f76da2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED360B497F76DA2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed360b497f76da2c(regime);
                    bencher.iter(|| reference_ed360b497f76da2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ACD510B6EB99E86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5acd510b6eb99e86(regime);
                    bencher.iter(|| rust_5acd510b6eb99e86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ACD510B6EB99E86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5acd510b6eb99e86(regime);
                    bencher.iter(|| reference_5acd510b6eb99e86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFBC01976A787B92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfbc01976a787b92(regime);
                    bencher.iter(|| rust_cfbc01976a787b92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFBC01976A787B92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfbc01976a787b92(regime);
                    bencher.iter(|| reference_cfbc01976a787b92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26323AFBC9161113.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26323afbc9161113(regime);
                    bencher.iter(|| rust_26323afbc9161113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26323AFBC9161113.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26323afbc9161113(regime);
                    bencher.iter(|| reference_26323afbc9161113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26363EFBC91A00B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26363efbc91a00b6(regime);
                    bencher.iter(|| rust_26363efbc91a00b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26363EFBC91A00B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26363efbc91a00b6(regime);
                    bencher.iter(|| reference_26363efbc91a00b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DF8DE005B465F4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7df8de005b465f4b(regime);
                    bencher.iter(|| rust_7df8de005b465f4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DF8DE005B465F4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7df8de005b465f4b(regime);
                    bencher.iter(|| reference_7df8de005b465f4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5AA2F20CFD3DA79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5aa2f20cfd3da79(regime);
                    bencher.iter(|| rust_b5aa2f20cfd3da79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5AA2F20CFD3DA79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5aa2f20cfd3da79(regime);
                    bencher.iter(|| reference_b5aa2f20cfd3da79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E2428D6148E1E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e2428d6148e1e7b(regime);
                    bencher.iter(|| rust_5e2428d6148e1e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E2428D6148E1E7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e2428d6148e1e7b(regime);
                    bencher.iter(|| reference_5e2428d6148e1e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C153395CC326F4AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c153395cc326f4ae(regime);
                    bencher.iter(|| rust_c153395cc326f4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C153395CC326F4AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c153395cc326f4ae(regime);
                    bencher.iter(|| reference_c153395cc326f4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F3AE891AF3184FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f3ae891af3184ff(regime);
                    bencher.iter(|| rust_0f3ae891af3184ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F3AE891AF3184FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f3ae891af3184ff(regime);
                    bencher.iter(|| reference_0f3ae891af3184ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D5DD8BE074F83C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d5dd8be074f83c5(regime);
                    bencher.iter(|| rust_2d5dd8be074f83c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D5DD8BE074F83C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d5dd8be074f83c5(regime);
                    bencher.iter(|| reference_2d5dd8be074f83c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68EB13E1DB56640F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68eb13e1db56640f(regime);
                    bencher.iter(|| rust_68eb13e1db56640f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68EB13E1DB56640F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68eb13e1db56640f(regime);
                    bencher.iter(|| reference_68eb13e1db56640f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D551AA07C6824422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d551aa07c6824422(regime);
                    bencher.iter(|| rust_d551aa07c6824422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D551AA07C6824422.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d551aa07c6824422(regime);
                    bencher.iter(|| reference_d551aa07c6824422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3245BA80916BB50D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3245ba80916bb50d(regime);
                    bencher.iter(|| rust_3245ba80916bb50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3245BA80916BB50D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3245ba80916bb50d(regime);
                    bencher.iter(|| reference_3245ba80916bb50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5452DC40CDE2A24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5452dc40cde2a24e(regime);
                    bencher.iter(|| native_5452dc40cde2a24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5452DC40CDE2A24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5452dc40cde2a24e(regime);
                    bencher.iter(|| rust_5452dc40cde2a24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5452DC40CDE2A24E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5452dc40cde2a24e(regime);
                    bencher.iter(|| reference_5452dc40cde2a24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95981915D5A7477D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95981915d5a7477d(regime);
                    bencher.iter(|| rust_95981915d5a7477d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95981915D5A7477D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95981915d5a7477d(regime);
                    bencher.iter(|| reference_95981915d5a7477d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD8C524138BE8F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad8c524138be8f56(regime);
                    bencher.iter(|| native_ad8c524138be8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD8C524138BE8F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad8c524138be8f56(regime);
                    bencher.iter(|| rust_ad8c524138be8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD8C524138BE8F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad8c524138be8f56(regime);
                    bencher.iter(|| reference_ad8c524138be8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF074301371C784D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf074301371c784d(regime);
                    bencher.iter(|| rust_bf074301371c784d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF074301371C784D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf074301371c784d(regime);
                    bencher.iter(|| reference_bf074301371c784d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_225266F961F73134 , REFERENCE_225266F961F73134 , RUST_140E48928B89E15D , REFERENCE_140E48928B89E15D , RUST_3554DE85035EB760 , REFERENCE_3554DE85035EB760 , RUST_456E8909674FA6F1 , REFERENCE_456E8909674FA6F1 , RUST_8655578FD77EBEAB , REFERENCE_8655578FD77EBEAB , RUST_A585CBC1D3DB2753 , REFERENCE_A585CBC1D3DB2753 , RUST_B076B95C624D3993 , REFERENCE_B076B95C624D3993 , RUST_B0AE67780B60F23A , REFERENCE_B0AE67780B60F23A , RUST_C7E765811CB7C86F , REFERENCE_C7E765811CB7C86F , RUST_DBE5D583FF776526 , REFERENCE_DBE5D583FF776526 , NATIVE_21AB6156F6B9FEC5 , RUST_21AB6156F6B9FEC5 , REFERENCE_21AB6156F6B9FEC5 , RUST_1FADF161512ECA27 , REFERENCE_1FADF161512ECA27 , RUST_22102BB19D1BBE04 , REFERENCE_22102BB19D1BBE04 , RUST_CA7BF9BCDA52DD03 , REFERENCE_CA7BF9BCDA52DD03 , RUST_ED360B497F76DA2C , REFERENCE_ED360B497F76DA2C , RUST_5ACD510B6EB99E86 , REFERENCE_5ACD510B6EB99E86 , RUST_CFBC01976A787B92 , REFERENCE_CFBC01976A787B92 , RUST_26323AFBC9161113 , REFERENCE_26323AFBC9161113 , RUST_26363EFBC91A00B6 , REFERENCE_26363EFBC91A00B6 , RUST_7DF8DE005B465F4B , REFERENCE_7DF8DE005B465F4B , RUST_B5AA2F20CFD3DA79 , REFERENCE_B5AA2F20CFD3DA79 , RUST_5E2428D6148E1E7B , REFERENCE_5E2428D6148E1E7B , RUST_C153395CC326F4AE , REFERENCE_C153395CC326F4AE , RUST_0F3AE891AF3184FF , REFERENCE_0F3AE891AF3184FF , RUST_2D5DD8BE074F83C5 , REFERENCE_2D5DD8BE074F83C5 , RUST_68EB13E1DB56640F , REFERENCE_68EB13E1DB56640F , RUST_D551AA07C6824422 , REFERENCE_D551AA07C6824422 , RUST_3245BA80916BB50D , REFERENCE_3245BA80916BB50D , NATIVE_5452DC40CDE2A24E , RUST_5452DC40CDE2A24E , REFERENCE_5452DC40CDE2A24E , RUST_95981915D5A7477D , REFERENCE_95981915D5A7477D , NATIVE_AD8C524138BE8F56 , RUST_AD8C524138BE8F56 , REFERENCE_AD8C524138BE8F56 , RUST_BF074301371C784D , REFERENCE_BF074301371C784D] , } , } ,);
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
