//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_007";
regexity::regex!(
    Native0,
    "; {0,2}(?:Polaroid )(Tablet)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(?:Polaroid )(Tablet)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, " [+]? (?: < | >{1,2} ) ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, " [+]? (?: < | >{1,2} ) ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}BASE_Varia(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}BASE_Varia(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}BASE_Lutea_3(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}BASE_Lutea_3(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(?:Micromax[ _](A111|A240)|(A111|A240)) Build",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(?:Micromax[ _](A111|A240)|(A111|A240)) Build",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "; {0,2}(?:Ideapad |)K1 Build/", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "; {0,2}(?:Ideapad |)K1 Build/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(?:Ideos |IDEOS )(S7) Build",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "; {0,2}(?:Ideos |IDEOS )(S7) Build", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(?:Dell|DELL) (Streak)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(?:Dell|DELL) (Streak)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "%(?:26|2[bB]|3[dD])", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "%(?:26|2[bB]|3[dD])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "SAMSUNG(?:; |[ -/])([A-Za-z0-9\\-]+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "SAMSUNG(?:; |[ -/])([A-Za-z0-9\\-]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "text/x-(?:diff|patch)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "text/x-(?:diff|patch)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Cannot find a (?:platform|version)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Cannot find a (?:platform|version)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "archive_(?:numeric|blob)_([0-9]+)_",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "archive_(?:numeric|blob)_([0-9]+)_", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "youtube\\.com/(?:shorts|live)/([a-zA-Z0-9_-]{11})",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "youtube\\.com/(?:shorts|live)/([a-zA-Z0-9_-]{11})",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.(?:bat|cmd)\\?\\&", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.(?:bat|cmd)\\?\\&", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\$(?:PRE|POST|)MATCH", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\$(?:PRE|POST|)MATCH", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:Pantech|PANTECH)[ _-]?([A-Za-z0-9\\-]+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:Pantech|PANTECH)[ _-]?([A-Za-z0-9\\-]+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?:ALCATEL|Alcatel)-([A-Za-z0-9\\-]+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?:ALCATEL|Alcatel)-([A-Za-z0-9\\-]+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?:Amoi|AMOI)\\-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?:Amoi|AMOI)\\-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?:PPC|Intel) (Mac OS X)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?:PPC|Intel) (Mac OS X)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?:%7D|})i", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?:%7D|})i", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?:github|gitlab)\\.com", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?:github|gitlab)\\.com", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:NOKIA|Nokia)(?:\\-| {0,2})(?:([A-Za-z0-9]+)\\-[0-9a-f]{32}|([A-Za-z0-9\\-]+)(?:UCBrowser)|([A-Za-z0-9\\-]+))",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:NOKIA|Nokia)(?:\\-| {0,2})(?:([A-Za-z0-9]+)\\-[0-9a-f]{32}|([A-Za-z0-9\\-]+)(?:UCBrowser)|([A-Za-z0-9\\-]+))",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?:c|g|clang)\\+\\+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?:c|g|clang)\\+\\+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?:(WeTab)-Browser|; (wetab) Build)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?:(WeTab)-Browser|; (wetab) Build)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[A-Za-z]+/[A-Za-z]+|all", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[A-Za-z]+/[A-Za-z]+|all", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "&[0-9a-z]{2,8};|&#[0-9]{1,7};|[0-9a-f]{1,6};",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "&[0-9a-z]{2,8};|&#[0-9]{1,7};|[0-9a-f]{1,6};",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "&[0-9a-z]{2,8};|&#[0-9]{1,7};|&#x[0-9a-f]{1,6};",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "&[0-9a-z]{2,8};|&#[0-9]{1,7};|&#x[0-9a-f]{1,6};",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "beta[0-9]*|b[0-9]+", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "beta[0-9]*|b[0-9]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "alpha[0-9]*|a[0-9]+", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "alpha[0-9]*|a[0-9]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[\\\\(&=}]|/\\*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[\\\\(&=}]|/\\*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?-mix:foo)|(?i:bar)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?-mix:foo)|(?i:bar)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3849usize,
        id: "f3f99e16f7f51fc0",
        pattern: "; {0,2}(?:Polaroid )(Tablet)(?: Build|\\) AppleWebKit)",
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
        index: 154usize,
        id: "3a3281af92d3528c",
        pattern: " [+]? (?: < | >{1,2} ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/InputOutput/RequireEncodingWithUTF8Layer.pm",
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
        index: 4156usize,
        id: "1fa5ea4f5a4b7444",
        pattern: "; {0,2}BASE_Varia(?: Build|\\) AppleWebKit)",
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
        index: 4155usize,
        id: "a0bba1013674815a",
        pattern: "; {0,2}BASE_Lutea_3(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3846usize,
        id: "7365b9dd3fd7ffe9",
        pattern: "; {0,2}(?:Micromax[ _](A111|A240)|(A111|A240)) Build",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3837usize,
        id: "1a42cc3cb156e60d",
        pattern: "; {0,2}(?:Ideapad |)K1 Build/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3838usize,
        id: "7c893cdf95941cd5",
        pattern: "; {0,2}(?:Ideos |IDEOS )(S7) Build",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3830usize,
        id: "31b863062d380f34",
        pattern: "; {0,2}(?:Dell|DELL) (Streak)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 352usize,
        id: "4a19a53612d1916d",
        pattern: "%(?:26|2[bB]|3[dD])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/URL.pm",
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
        index: 5127usize,
        id: "407acea4a12fd2e9",
        pattern: "SAMSUNG(?:; |[ -/])([A-Za-z0-9\\-]+)",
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
        index: 13807usize,
        id: "0be7d8952376fdcf",
        pattern: "text/x-(?:diff|patch)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Attachment.pm",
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
        index: 4758usize,
        id: "95cdbf768ce617cf",
        pattern: "Cannot find a (?:platform|version)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/cookbook_version.rb",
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
        index: 13077usize,
        id: "cac750ba71f33abe",
        pattern: "archive_(?:numeric|blob)_([0-9]+)_",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/DBStats/API.php",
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
        index: 13930usize,
        id: "ee2deb5f6aa6a597",
        pattern: "youtube\\.com/(?:shorts|live)/([a-zA-Z0-9_-]{11})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 6600usize,
        id: "f5e3a389c82eb675",
        pattern: "\\.(?:bat|cmd)\\?\\&",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2019-0232/cve-2019-0232.rules",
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
        index: 6246usize,
        id: "0f6ac27bd5fdd065",
        pattern: "\\$(?:PRE|POST|)MATCH",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitMatchVars.pm",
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
        index: 919usize,
        id: "f810b8d96d085b7b",
        pattern: "(?:Pantech|PANTECH)[ _-]?([A-Za-z0-9\\-]+)",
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
        index: 896usize,
        id: "8f13246702ca5571",
        pattern: "(?:ALCATEL|Alcatel)-([A-Za-z0-9\\-]+)",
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
        index: 899usize,
        id: "eb9101140ddcbe9e",
        pattern: "(?:Amoi|AMOI)\\-([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 918usize,
        id: "6140f588fef6559c",
        pattern: "(?:PPC|Intel) (Mac OS X)",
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
        index: 844usize,
        id: "14de29966c6bf3df",
        pattern: "(?:%7D|})i",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Spring4Shell/Spring4Shell.rules",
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
        index: 1093usize,
        id: "ebd4c15aa2159dca",
        pattern: "(?:github|gitlab)\\.com",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Project.pm",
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
        index: 916usize,
        id: "0f6b0a34844223dc",
        pattern: "(?:NOKIA|Nokia)(?:\\-| {0,2})(?:([A-Za-z0-9]+)\\-[0-9a-f]{32}|([A-Za-z0-9\\-]+)(?:UCBrowser)|([A-Za-z0-9\\-]+))",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1090usize,
        id: "02769d5b72fd2e96",
        pattern: "(?:c|g|clang)\\+\\+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 862usize,
        id: "83db4a86816c8929",
        pattern: "(?:(WeTab)-Browser|; (wetab) Build)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5590usize,
        id: "02e1789f7304f1d7",
        pattern: "[A-Za-z]+/[A-Za-z]+|all",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/migration/department_name.rb",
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
        index: 442usize,
        id: "44b56c2d26a401c2",
        pattern: "&[0-9a-z]{2,8};|&#[0-9]{1,7};|[0-9a-f]{1,6};",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/Truncator.php",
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
        index: 441usize,
        id: "a41b94d7cd70c74b",
        pattern: "&[0-9a-z]{2,8};|&#[0-9]{1,7};|&#x[0-9a-f]{1,6};",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 13102usize,
        id: "7ba34d39d5526be6",
        pattern: "beta[0-9]*|b[0-9]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 13060usize,
        id: "94b77ad2296800c3",
        pattern: "alpha[0-9]*|a[0-9]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 5650usize,
        id: "cd72f4b42df9799a",
        pattern: "[\\\\(&=}]|/\\*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 833usize,
        id: "29208f6acd88c352",
        pattern: "(?-mix:foo)|(?i:bar)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/parameter_filter.rb",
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
    fn setup_rust_f3f99e16f7f51fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3F99E16F7F51FC0,
        GROUP_NAME,
        "count_rust_0_2_polaroid_tablet_f3f99e16f7f51fc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3f99e16f7f51fc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3f99e16f7f51fc0)]
    fn rust_f3f99e16f7f51fc0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3f99e16f7f51fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3f99e16f7f51fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3F99E16F7F51FC0,
        GROUP_NAME,
        "count_rust_0_2_polaroid_tablet_f3f99e16f7f51fc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3f99e16f7f51fc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3f99e16f7f51fc0)]
    fn reference_f3f99e16f7f51fc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3f99e16f7f51fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a3281af92d3528c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A3281AF92D3528C, GROUP_NAME, "count_rust_1_2_3a3281af92d3528c")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a3281af92d3528c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a3281af92d3528c)]
    fn rust_3a3281af92d3528c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a3281af92d3528c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a3281af92d3528c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A3281AF92D3528C,
        GROUP_NAME,
        "count_rust_1_2_3a3281af92d3528c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a3281af92d3528c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a3281af92d3528c)]
    fn reference_3a3281af92d3528c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a3281af92d3528c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fa5ea4f5a4b7444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FA5EA4F5A4B7444,
        GROUP_NAME,
        "count_rust_0_2_base_varia_1fa5ea4f5a4b7444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fa5ea4f5a4b7444)]
    fn rust_1fa5ea4f5a4b7444(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fa5ea4f5a4b7444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fa5ea4f5a4b7444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FA5EA4F5A4B7444,
        GROUP_NAME,
        "count_rust_0_2_base_varia_1fa5ea4f5a4b7444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fa5ea4f5a4b7444)]
    fn reference_1fa5ea4f5a4b7444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fa5ea4f5a4b7444"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0bba1013674815a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0BBA1013674815A,
        GROUP_NAME,
        "count_rust_0_2_base_lutea_a0bba1013674815a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0bba1013674815a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0bba1013674815a)]
    fn rust_a0bba1013674815a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0bba1013674815a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0bba1013674815a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0BBA1013674815A,
        GROUP_NAME,
        "count_rust_0_2_base_lutea_a0bba1013674815a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0bba1013674815a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0bba1013674815a)]
    fn reference_a0bba1013674815a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0bba1013674815a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7365b9dd3fd7ffe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7365B9DD3FD7FFE9,
        GROUP_NAME,
        "count_pcre_0_2_micromax_a111_7365b9dd3fd7ffe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7365b9dd3fd7ffe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7365b9dd3fd7ffe9)]
    fn native_7365b9dd3fd7ffe9(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7365b9dd3fd7ffe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7365b9dd3fd7ffe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7365B9DD3FD7FFE9,
        GROUP_NAME,
        "count_rust_0_2_micromax_a111_7365b9dd3fd7ffe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7365b9dd3fd7ffe9)]
    fn rust_7365b9dd3fd7ffe9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7365b9dd3fd7ffe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7365b9dd3fd7ffe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7365B9DD3FD7FFE9,
        GROUP_NAME,
        "count_rust_0_2_micromax_a111_7365b9dd3fd7ffe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7365b9dd3fd7ffe9)]
    fn reference_7365b9dd3fd7ffe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7365b9dd3fd7ffe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a42cc3cb156e60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A42CC3CB156E60D,
        GROUP_NAME,
        "count_rust_0_2_ideapad_k1_1a42cc3cb156e60d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a42cc3cb156e60d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a42cc3cb156e60d)]
    fn rust_1a42cc3cb156e60d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a42cc3cb156e60d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a42cc3cb156e60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A42CC3CB156E60D,
        GROUP_NAME,
        "count_rust_0_2_ideapad_k1_1a42cc3cb156e60d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a42cc3cb156e60d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a42cc3cb156e60d)]
    fn reference_1a42cc3cb156e60d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a42cc3cb156e60d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c893cdf95941cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C893CDF95941CD5,
        GROUP_NAME,
        "count_rust_0_2_ideos_ideos_7c893cdf95941cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c893cdf95941cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c893cdf95941cd5)]
    fn rust_7c893cdf95941cd5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c893cdf95941cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c893cdf95941cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C893CDF95941CD5,
        GROUP_NAME,
        "count_rust_0_2_ideos_ideos_7c893cdf95941cd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c893cdf95941cd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c893cdf95941cd5)]
    fn reference_7c893cdf95941cd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c893cdf95941cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31b863062d380f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31B863062D380F34,
        GROUP_NAME,
        "count_rust_0_2_dell_dell_31b863062d380f34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31b863062d380f34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31b863062d380f34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31b863062d380f34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31b863062d380f34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31b863062d380f34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31b863062d380f34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31b863062d380f34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31b863062d380f34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31b863062d380f34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31b863062d380f34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31b863062d380f34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31b863062d380f34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31b863062d380f34)]
    fn rust_31b863062d380f34(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31b863062d380f34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31b863062d380f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31B863062D380F34,
        GROUP_NAME,
        "count_rust_0_2_dell_dell_31b863062d380f34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31b863062d380f34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31b863062d380f34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31b863062d380f34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31b863062d380f34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31b863062d380f34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31b863062d380f34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31b863062d380f34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31b863062d380f34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31b863062d380f34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31b863062d380f34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31b863062d380f34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31b863062d380f34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31b863062d380f34)]
    fn reference_31b863062d380f34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31b863062d380f34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a19a53612d1916d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A19A53612D1916D,
        GROUP_NAME,
        "count_rust_26_2_bb_3_4a19a53612d1916d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a19a53612d1916d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a19a53612d1916d)]
    fn rust_4a19a53612d1916d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a19a53612d1916d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a19a53612d1916d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A19A53612D1916D,
        GROUP_NAME,
        "count_rust_26_2_bb_3_4a19a53612d1916d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a19a53612d1916d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a19a53612d1916d)]
    fn reference_4a19a53612d1916d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a19a53612d1916d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_407acea4a12fd2e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_407ACEA4A12FD2E9,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_407acea4a12fd2e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_407acea4a12fd2e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_407acea4a12fd2e9)]
    fn rust_407acea4a12fd2e9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_407acea4a12fd2e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_407acea4a12fd2e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_407ACEA4A12FD2E9,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_407acea4a12fd2e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_407acea4a12fd2e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_407acea4a12fd2e9)]
    fn reference_407acea4a12fd2e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_407acea4a12fd2e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0be7d8952376fdcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BE7D8952376FDCF,
        GROUP_NAME,
        "count_rust_text_x_diff_patch_0be7d8952376fdcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0be7d8952376fdcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0be7d8952376fdcf)]
    fn rust_0be7d8952376fdcf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0be7d8952376fdcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0be7d8952376fdcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BE7D8952376FDCF,
        GROUP_NAME,
        "count_rust_text_x_diff_patch_0be7d8952376fdcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0be7d8952376fdcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0be7d8952376fdcf)]
    fn reference_0be7d8952376fdcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0be7d8952376fdcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95cdbf768ce617cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95CDBF768CE617CF,
        GROUP_NAME,
        "count_rust_cannot_find_a_platform_95cdbf768ce617cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95cdbf768ce617cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95cdbf768ce617cf)]
    fn rust_95cdbf768ce617cf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95cdbf768ce617cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95cdbf768ce617cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95CDBF768CE617CF,
        GROUP_NAME,
        "count_rust_cannot_find_a_platform_95cdbf768ce617cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95cdbf768ce617cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95cdbf768ce617cf)]
    fn reference_95cdbf768ce617cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95cdbf768ce617cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cac750ba71f33abe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAC750BA71F33ABE,
        GROUP_NAME,
        "count_rust_archive_numeric_blob_0_cac750ba71f33abe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cac750ba71f33abe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cac750ba71f33abe)]
    fn rust_cac750ba71f33abe(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cac750ba71f33abe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cac750ba71f33abe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAC750BA71F33ABE,
        GROUP_NAME,
        "count_rust_archive_numeric_blob_0_cac750ba71f33abe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cac750ba71f33abe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cac750ba71f33abe)]
    fn reference_cac750ba71f33abe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cac750ba71f33abe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee2deb5f6aa6a597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE2DEB5F6AA6A597,
        GROUP_NAME,
        "count_rust_youtube_com_shorts_live_ee2deb5f6aa6a597"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee2deb5f6aa6a597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee2deb5f6aa6a597)]
    fn rust_ee2deb5f6aa6a597(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee2deb5f6aa6a597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee2deb5f6aa6a597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE2DEB5F6AA6A597,
        GROUP_NAME,
        "count_rust_youtube_com_shorts_live_ee2deb5f6aa6a597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee2deb5f6aa6a597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee2deb5f6aa6a597)]
    fn reference_ee2deb5f6aa6a597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee2deb5f6aa6a597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5e3a389c82eb675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5E3A389C82EB675,
        GROUP_NAME,
        "count_rust_bat_cmd_f5e3a389c82eb675"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5e3a389c82eb675)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5e3a389c82eb675)]
    fn rust_f5e3a389c82eb675(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5e3a389c82eb675"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5e3a389c82eb675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5E3A389C82EB675,
        GROUP_NAME,
        "count_rust_bat_cmd_f5e3a389c82eb675"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5e3a389c82eb675)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5e3a389c82eb675)]
    fn reference_f5e3a389c82eb675(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5e3a389c82eb675"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f6ac27bd5fdd065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F6AC27BD5FDD065,
        GROUP_NAME,
        "count_rust_pre_post_match_0f6ac27bd5fdd065"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f6ac27bd5fdd065)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f6ac27bd5fdd065)]
    fn rust_0f6ac27bd5fdd065(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f6ac27bd5fdd065"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f6ac27bd5fdd065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F6AC27BD5FDD065,
        GROUP_NAME,
        "count_rust_pre_post_match_0f6ac27bd5fdd065"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f6ac27bd5fdd065)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f6ac27bd5fdd065)]
    fn reference_0f6ac27bd5fdd065(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f6ac27bd5fdd065"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f810b8d96d085b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F810B8D96D085B7B,
        GROUP_NAME,
        "count_pcre_pantech_pantech_a_za_f810b8d96d085b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f810b8d96d085b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f810b8d96d085b7b)]
    fn native_f810b8d96d085b7b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f810b8d96d085b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f810b8d96d085b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F810B8D96D085B7B,
        GROUP_NAME,
        "count_rust_pantech_pantech_a_za_f810b8d96d085b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f810b8d96d085b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f810b8d96d085b7b)]
    fn rust_f810b8d96d085b7b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f810b8d96d085b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f810b8d96d085b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F810B8D96D085B7B,
        GROUP_NAME,
        "count_rust_pantech_pantech_a_za_f810b8d96d085b7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f810b8d96d085b7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f810b8d96d085b7b)]
    fn reference_f810b8d96d085b7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f810b8d96d085b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f13246702ca5571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F13246702CA5571,
        GROUP_NAME,
        "count_pcre_alcatel_alcatel_a_za_8f13246702ca5571"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f13246702ca5571)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f13246702ca5571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f13246702ca5571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f13246702ca5571)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f13246702ca5571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f13246702ca5571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f13246702ca5571)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f13246702ca5571)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f13246702ca5571)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f13246702ca5571)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f13246702ca5571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f13246702ca5571)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f13246702ca5571)]
    fn native_8f13246702ca5571(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f13246702ca5571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f13246702ca5571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F13246702CA5571,
        GROUP_NAME,
        "count_rust_alcatel_alcatel_a_za_8f13246702ca5571"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f13246702ca5571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f13246702ca5571)]
    fn rust_8f13246702ca5571(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f13246702ca5571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f13246702ca5571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F13246702CA5571,
        GROUP_NAME,
        "count_rust_alcatel_alcatel_a_za_8f13246702ca5571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f13246702ca5571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f13246702ca5571)]
    fn reference_8f13246702ca5571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f13246702ca5571"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb9101140ddcbe9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB9101140DDCBE9E,
        GROUP_NAME,
        "count_pcre_amoi_amoi_a_za_eb9101140ddcbe9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb9101140ddcbe9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb9101140ddcbe9e)]
    fn native_eb9101140ddcbe9e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb9101140ddcbe9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb9101140ddcbe9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB9101140DDCBE9E,
        GROUP_NAME,
        "count_rust_amoi_amoi_a_za_eb9101140ddcbe9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb9101140ddcbe9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb9101140ddcbe9e)]
    fn rust_eb9101140ddcbe9e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb9101140ddcbe9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb9101140ddcbe9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB9101140DDCBE9E,
        GROUP_NAME,
        "count_rust_amoi_amoi_a_za_eb9101140ddcbe9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb9101140ddcbe9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb9101140ddcbe9e)]
    fn reference_eb9101140ddcbe9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb9101140ddcbe9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6140f588fef6559c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6140F588FEF6559C,
        GROUP_NAME,
        "count_rust_ppc_intel_mac_os_6140f588fef6559c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6140f588fef6559c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6140f588fef6559c)]
    fn rust_6140f588fef6559c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6140f588fef6559c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6140f588fef6559c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6140F588FEF6559C,
        GROUP_NAME,
        "count_rust_ppc_intel_mac_os_6140f588fef6559c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6140f588fef6559c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6140f588fef6559c)]
    fn reference_6140f588fef6559c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6140f588fef6559c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14de29966c6bf3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_14DE29966C6BF3DF, GROUP_NAME, "count_rust_7d_i_14de29966c6bf3df")]
    #[bench::empty(args = (0usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14de29966c6bf3df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14de29966c6bf3df)]
    fn rust_14de29966c6bf3df(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14de29966c6bf3df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14de29966c6bf3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14DE29966C6BF3DF,
        GROUP_NAME,
        "count_rust_7d_i_14de29966c6bf3df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14de29966c6bf3df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14de29966c6bf3df)]
    fn reference_14de29966c6bf3df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14de29966c6bf3df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebd4c15aa2159dca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBD4C15AA2159DCA,
        GROUP_NAME,
        "count_rust_github_gitlab_com_ebd4c15aa2159dca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebd4c15aa2159dca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebd4c15aa2159dca)]
    fn rust_ebd4c15aa2159dca(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebd4c15aa2159dca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebd4c15aa2159dca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBD4C15AA2159DCA,
        GROUP_NAME,
        "count_rust_github_gitlab_com_ebd4c15aa2159dca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebd4c15aa2159dca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebd4c15aa2159dca)]
    fn reference_ebd4c15aa2159dca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebd4c15aa2159dca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f6b0a34844223dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F6B0A34844223DC,
        GROUP_NAME,
        "count_pcre_nokia_nokia_0_2_0f6b0a34844223dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f6b0a34844223dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f6b0a34844223dc)]
    fn native_0f6b0a34844223dc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f6b0a34844223dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f6b0a34844223dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F6B0A34844223DC,
        GROUP_NAME,
        "count_rust_nokia_nokia_0_2_0f6b0a34844223dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f6b0a34844223dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f6b0a34844223dc)]
    fn rust_0f6b0a34844223dc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f6b0a34844223dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f6b0a34844223dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F6B0A34844223DC,
        GROUP_NAME,
        "count_rust_nokia_nokia_0_2_0f6b0a34844223dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f6b0a34844223dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f6b0a34844223dc)]
    fn reference_0f6b0a34844223dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f6b0a34844223dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02769d5b72fd2e96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02769D5B72FD2E96,
        GROUP_NAME,
        "count_rust_c_g_clang_02769d5b72fd2e96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02769d5b72fd2e96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02769d5b72fd2e96)]
    fn rust_02769d5b72fd2e96(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02769d5b72fd2e96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02769d5b72fd2e96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02769D5B72FD2E96,
        GROUP_NAME,
        "count_rust_c_g_clang_02769d5b72fd2e96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02769d5b72fd2e96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02769d5b72fd2e96)]
    fn reference_02769d5b72fd2e96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02769d5b72fd2e96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83db4a86816c8929(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83DB4A86816C8929,
        GROUP_NAME,
        "count_rust_wetab_browser_wetab_build_83db4a86816c8929"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83db4a86816c8929)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83db4a86816c8929)]
    fn rust_83db4a86816c8929(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83db4a86816c8929"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83db4a86816c8929(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83DB4A86816C8929,
        GROUP_NAME,
        "count_rust_wetab_browser_wetab_build_83db4a86816c8929"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83db4a86816c8929)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83db4a86816c8929)]
    fn reference_83db4a86816c8929(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83db4a86816c8929"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02e1789f7304f1d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02E1789F7304F1D7,
        GROUP_NAME,
        "count_rust_a_za_z_a_02e1789f7304f1d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02e1789f7304f1d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02e1789f7304f1d7)]
    fn rust_02e1789f7304f1d7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02e1789f7304f1d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02e1789f7304f1d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02E1789F7304F1D7,
        GROUP_NAME,
        "count_rust_a_za_z_a_02e1789f7304f1d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02e1789f7304f1d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02e1789f7304f1d7)]
    fn reference_02e1789f7304f1d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02e1789f7304f1d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44b56c2d26a401c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44B56C2D26A401C2,
        GROUP_NAME,
        "count_rust_0_9a_z_2_44b56c2d26a401c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44b56c2d26a401c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44b56c2d26a401c2)]
    fn rust_44b56c2d26a401c2(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44b56c2d26a401c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44b56c2d26a401c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44B56C2D26A401C2,
        GROUP_NAME,
        "count_rust_0_9a_z_2_44b56c2d26a401c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44b56c2d26a401c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44b56c2d26a401c2)]
    fn reference_44b56c2d26a401c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44b56c2d26a401c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a41b94d7cd70c74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A41B94D7CD70C74B,
        GROUP_NAME,
        "count_rust_0_9a_z_2_a41b94d7cd70c74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a41b94d7cd70c74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a41b94d7cd70c74b)]
    fn rust_a41b94d7cd70c74b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a41b94d7cd70c74b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a41b94d7cd70c74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A41B94D7CD70C74B,
        GROUP_NAME,
        "count_rust_0_9a_z_2_a41b94d7cd70c74b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a41b94d7cd70c74b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a41b94d7cd70c74b)]
    fn reference_a41b94d7cd70c74b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a41b94d7cd70c74b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ba34d39d5526be6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BA34D39D5526BE6,
        GROUP_NAME,
        "count_rust_beta_0_9_b_7ba34d39d5526be6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ba34d39d5526be6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ba34d39d5526be6)]
    fn rust_7ba34d39d5526be6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ba34d39d5526be6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ba34d39d5526be6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BA34D39D5526BE6,
        GROUP_NAME,
        "count_rust_beta_0_9_b_7ba34d39d5526be6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ba34d39d5526be6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ba34d39d5526be6)]
    fn reference_7ba34d39d5526be6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ba34d39d5526be6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94b77ad2296800c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94B77AD2296800C3,
        GROUP_NAME,
        "count_rust_alpha_0_9_a_94b77ad2296800c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94b77ad2296800c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94b77ad2296800c3)]
    fn rust_94b77ad2296800c3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94b77ad2296800c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94b77ad2296800c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94B77AD2296800C3,
        GROUP_NAME,
        "count_rust_alpha_0_9_a_94b77ad2296800c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94b77ad2296800c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94b77ad2296800c3)]
    fn reference_94b77ad2296800c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94b77ad2296800c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd72f4b42df9799a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD72F4B42DF9799A,
        GROUP_NAME,
        "count_rust_pattern_cd72f4b42df9799a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd72f4b42df9799a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd72f4b42df9799a)]
    fn rust_cd72f4b42df9799a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd72f4b42df9799a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd72f4b42df9799a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD72F4B42DF9799A,
        GROUP_NAME,
        "count_rust_pattern_cd72f4b42df9799a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd72f4b42df9799a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd72f4b42df9799a)]
    fn reference_cd72f4b42df9799a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd72f4b42df9799a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29208f6acd88c352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29208F6ACD88C352,
        GROUP_NAME,
        "count_rust_mix_foo_i_bar_29208f6acd88c352"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29208f6acd88c352)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29208f6acd88c352)]
    fn rust_29208f6acd88c352(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29208f6acd88c352"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29208f6acd88c352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29208F6ACD88C352,
        GROUP_NAME,
        "count_rust_mix_foo_i_bar_29208f6acd88c352"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29208f6acd88c352)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29208f6acd88c352)]
    fn reference_29208f6acd88c352(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29208f6acd88c352"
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
                criterion::BenchmarkId::new(RUST_F3F99E16F7F51FC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3f99e16f7f51fc0(regime);
                    bencher.iter(|| rust_f3f99e16f7f51fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3F99E16F7F51FC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3f99e16f7f51fc0(regime);
                    bencher.iter(|| reference_f3f99e16f7f51fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A3281AF92D3528C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a3281af92d3528c(regime);
                    bencher.iter(|| rust_3a3281af92d3528c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A3281AF92D3528C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a3281af92d3528c(regime);
                    bencher.iter(|| reference_3a3281af92d3528c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FA5EA4F5A4B7444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fa5ea4f5a4b7444(regime);
                    bencher.iter(|| rust_1fa5ea4f5a4b7444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FA5EA4F5A4B7444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fa5ea4f5a4b7444(regime);
                    bencher.iter(|| reference_1fa5ea4f5a4b7444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0BBA1013674815A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0bba1013674815a(regime);
                    bencher.iter(|| rust_a0bba1013674815a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0BBA1013674815A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0bba1013674815a(regime);
                    bencher.iter(|| reference_a0bba1013674815a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7365B9DD3FD7FFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7365b9dd3fd7ffe9(regime);
                    bencher.iter(|| native_7365b9dd3fd7ffe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7365B9DD3FD7FFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7365b9dd3fd7ffe9(regime);
                    bencher.iter(|| rust_7365b9dd3fd7ffe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7365B9DD3FD7FFE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7365b9dd3fd7ffe9(regime);
                    bencher.iter(|| reference_7365b9dd3fd7ffe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A42CC3CB156E60D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a42cc3cb156e60d(regime);
                    bencher.iter(|| rust_1a42cc3cb156e60d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A42CC3CB156E60D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a42cc3cb156e60d(regime);
                    bencher.iter(|| reference_1a42cc3cb156e60d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C893CDF95941CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c893cdf95941cd5(regime);
                    bencher.iter(|| rust_7c893cdf95941cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C893CDF95941CD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c893cdf95941cd5(regime);
                    bencher.iter(|| reference_7c893cdf95941cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31B863062D380F34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31b863062d380f34(regime);
                    bencher.iter(|| rust_31b863062d380f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31B863062D380F34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31b863062d380f34(regime);
                    bencher.iter(|| reference_31b863062d380f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A19A53612D1916D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a19a53612d1916d(regime);
                    bencher.iter(|| rust_4a19a53612d1916d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A19A53612D1916D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a19a53612d1916d(regime);
                    bencher.iter(|| reference_4a19a53612d1916d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_407ACEA4A12FD2E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_407acea4a12fd2e9(regime);
                    bencher.iter(|| rust_407acea4a12fd2e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_407ACEA4A12FD2E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_407acea4a12fd2e9(regime);
                    bencher.iter(|| reference_407acea4a12fd2e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BE7D8952376FDCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0be7d8952376fdcf(regime);
                    bencher.iter(|| rust_0be7d8952376fdcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BE7D8952376FDCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0be7d8952376fdcf(regime);
                    bencher.iter(|| reference_0be7d8952376fdcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95CDBF768CE617CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95cdbf768ce617cf(regime);
                    bencher.iter(|| rust_95cdbf768ce617cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95CDBF768CE617CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95cdbf768ce617cf(regime);
                    bencher.iter(|| reference_95cdbf768ce617cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAC750BA71F33ABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cac750ba71f33abe(regime);
                    bencher.iter(|| rust_cac750ba71f33abe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAC750BA71F33ABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cac750ba71f33abe(regime);
                    bencher.iter(|| reference_cac750ba71f33abe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE2DEB5F6AA6A597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee2deb5f6aa6a597(regime);
                    bencher.iter(|| rust_ee2deb5f6aa6a597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE2DEB5F6AA6A597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee2deb5f6aa6a597(regime);
                    bencher.iter(|| reference_ee2deb5f6aa6a597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5E3A389C82EB675.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5e3a389c82eb675(regime);
                    bencher.iter(|| rust_f5e3a389c82eb675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5E3A389C82EB675.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5e3a389c82eb675(regime);
                    bencher.iter(|| reference_f5e3a389c82eb675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F6AC27BD5FDD065.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f6ac27bd5fdd065(regime);
                    bencher.iter(|| rust_0f6ac27bd5fdd065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F6AC27BD5FDD065.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f6ac27bd5fdd065(regime);
                    bencher.iter(|| reference_0f6ac27bd5fdd065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F810B8D96D085B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f810b8d96d085b7b(regime);
                    bencher.iter(|| native_f810b8d96d085b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F810B8D96D085B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f810b8d96d085b7b(regime);
                    bencher.iter(|| rust_f810b8d96d085b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F810B8D96D085B7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f810b8d96d085b7b(regime);
                    bencher.iter(|| reference_f810b8d96d085b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F13246702CA5571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f13246702ca5571(regime);
                    bencher.iter(|| native_8f13246702ca5571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F13246702CA5571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f13246702ca5571(regime);
                    bencher.iter(|| rust_8f13246702ca5571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F13246702CA5571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f13246702ca5571(regime);
                    bencher.iter(|| reference_8f13246702ca5571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB9101140DDCBE9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb9101140ddcbe9e(regime);
                    bencher.iter(|| native_eb9101140ddcbe9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB9101140DDCBE9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb9101140ddcbe9e(regime);
                    bencher.iter(|| rust_eb9101140ddcbe9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB9101140DDCBE9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb9101140ddcbe9e(regime);
                    bencher.iter(|| reference_eb9101140ddcbe9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6140F588FEF6559C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6140f588fef6559c(regime);
                    bencher.iter(|| rust_6140f588fef6559c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6140F588FEF6559C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6140f588fef6559c(regime);
                    bencher.iter(|| reference_6140f588fef6559c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14DE29966C6BF3DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14de29966c6bf3df(regime);
                    bencher.iter(|| rust_14de29966c6bf3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14DE29966C6BF3DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14de29966c6bf3df(regime);
                    bencher.iter(|| reference_14de29966c6bf3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBD4C15AA2159DCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebd4c15aa2159dca(regime);
                    bencher.iter(|| rust_ebd4c15aa2159dca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBD4C15AA2159DCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebd4c15aa2159dca(regime);
                    bencher.iter(|| reference_ebd4c15aa2159dca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F6B0A34844223DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f6b0a34844223dc(regime);
                    bencher.iter(|| native_0f6b0a34844223dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F6B0A34844223DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f6b0a34844223dc(regime);
                    bencher.iter(|| rust_0f6b0a34844223dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F6B0A34844223DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f6b0a34844223dc(regime);
                    bencher.iter(|| reference_0f6b0a34844223dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02769D5B72FD2E96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02769d5b72fd2e96(regime);
                    bencher.iter(|| rust_02769d5b72fd2e96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02769D5B72FD2E96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02769d5b72fd2e96(regime);
                    bencher.iter(|| reference_02769d5b72fd2e96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83DB4A86816C8929.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83db4a86816c8929(regime);
                    bencher.iter(|| rust_83db4a86816c8929(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83DB4A86816C8929.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83db4a86816c8929(regime);
                    bencher.iter(|| reference_83db4a86816c8929(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02E1789F7304F1D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02e1789f7304f1d7(regime);
                    bencher.iter(|| rust_02e1789f7304f1d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02E1789F7304F1D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02e1789f7304f1d7(regime);
                    bencher.iter(|| reference_02e1789f7304f1d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44B56C2D26A401C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44b56c2d26a401c2(regime);
                    bencher.iter(|| rust_44b56c2d26a401c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44B56C2D26A401C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44b56c2d26a401c2(regime);
                    bencher.iter(|| reference_44b56c2d26a401c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A41B94D7CD70C74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a41b94d7cd70c74b(regime);
                    bencher.iter(|| rust_a41b94d7cd70c74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A41B94D7CD70C74B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a41b94d7cd70c74b(regime);
                    bencher.iter(|| reference_a41b94d7cd70c74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BA34D39D5526BE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ba34d39d5526be6(regime);
                    bencher.iter(|| rust_7ba34d39d5526be6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BA34D39D5526BE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ba34d39d5526be6(regime);
                    bencher.iter(|| reference_7ba34d39d5526be6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94B77AD2296800C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94b77ad2296800c3(regime);
                    bencher.iter(|| rust_94b77ad2296800c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94B77AD2296800C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94b77ad2296800c3(regime);
                    bencher.iter(|| reference_94b77ad2296800c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD72F4B42DF9799A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd72f4b42df9799a(regime);
                    bencher.iter(|| rust_cd72f4b42df9799a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD72F4B42DF9799A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd72f4b42df9799a(regime);
                    bencher.iter(|| reference_cd72f4b42df9799a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29208F6ACD88C352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29208f6acd88c352(regime);
                    bencher.iter(|| rust_29208f6acd88c352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29208F6ACD88C352.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29208f6acd88c352(regime);
                    bencher.iter(|| reference_29208f6acd88c352(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F3F99E16F7F51FC0 , REFERENCE_F3F99E16F7F51FC0 , RUST_3A3281AF92D3528C , REFERENCE_3A3281AF92D3528C , RUST_1FA5EA4F5A4B7444 , REFERENCE_1FA5EA4F5A4B7444 , RUST_A0BBA1013674815A , REFERENCE_A0BBA1013674815A , NATIVE_7365B9DD3FD7FFE9 , RUST_7365B9DD3FD7FFE9 , REFERENCE_7365B9DD3FD7FFE9 , RUST_1A42CC3CB156E60D , REFERENCE_1A42CC3CB156E60D , RUST_7C893CDF95941CD5 , REFERENCE_7C893CDF95941CD5 , RUST_31B863062D380F34 , REFERENCE_31B863062D380F34 , RUST_4A19A53612D1916D , REFERENCE_4A19A53612D1916D , RUST_407ACEA4A12FD2E9 , REFERENCE_407ACEA4A12FD2E9 , RUST_0BE7D8952376FDCF , REFERENCE_0BE7D8952376FDCF , RUST_95CDBF768CE617CF , REFERENCE_95CDBF768CE617CF , RUST_CAC750BA71F33ABE , REFERENCE_CAC750BA71F33ABE , RUST_EE2DEB5F6AA6A597 , REFERENCE_EE2DEB5F6AA6A597 , RUST_F5E3A389C82EB675 , REFERENCE_F5E3A389C82EB675 , RUST_0F6AC27BD5FDD065 , REFERENCE_0F6AC27BD5FDD065 , NATIVE_F810B8D96D085B7B , RUST_F810B8D96D085B7B , REFERENCE_F810B8D96D085B7B , NATIVE_8F13246702CA5571 , RUST_8F13246702CA5571 , REFERENCE_8F13246702CA5571 , NATIVE_EB9101140DDCBE9E , RUST_EB9101140DDCBE9E , REFERENCE_EB9101140DDCBE9E , RUST_6140F588FEF6559C , REFERENCE_6140F588FEF6559C , RUST_14DE29966C6BF3DF , REFERENCE_14DE29966C6BF3DF , RUST_EBD4C15AA2159DCA , REFERENCE_EBD4C15AA2159DCA , NATIVE_0F6B0A34844223DC , RUST_0F6B0A34844223DC , REFERENCE_0F6B0A34844223DC , RUST_02769D5B72FD2E96 , REFERENCE_02769D5B72FD2E96 , RUST_83DB4A86816C8929 , REFERENCE_83DB4A86816C8929 , RUST_02E1789F7304F1D7 , REFERENCE_02E1789F7304F1D7 , RUST_44B56C2D26A401C2 , REFERENCE_44B56C2D26A401C2 , RUST_A41B94D7CD70C74B , REFERENCE_A41B94D7CD70C74B , RUST_7BA34D39D5526BE6 , REFERENCE_7BA34D39D5526BE6 , RUST_94B77AD2296800C3 , REFERENCE_94B77AD2296800C3 , RUST_CD72F4B42DF9799A , REFERENCE_CD72F4B42DF9799A , RUST_29208F6ACD88C352 , REFERENCE_29208F6ACD88C352] , } , } ,);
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
