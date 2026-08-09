//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_035";
regexity::regex!(Native0, "; {0,2}([Uu])([89]\\d{3}) Build", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "; {0,2}([Uu])([89]\\d{3}) Build", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "charset=\"?([^;\"]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "charset=\"?([^;\"]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "#\\[CoversClass\\(\\\\?([\\w\\\\]+)::class\\)\\]",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "#\\[CoversClass\\(\\\\?([\\w\\\\]+)::class\\)\\]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "; {0,2}([^;\\/]+) Build/HCL", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "; {0,2}([^;\\/]+) Build/HCL", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{(?:\\/:)?([\\w_]+)\\}", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{(?:\\/:)?([\\w_]+)\\}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}([^;]{1,200}) Build/Karbonn",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "; {0,2}([^;]{1,200}) Build/Karbonn", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    " <&\\|/l(?:_unsafe)?(.*?)&>  (.*?)  </&> ",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    " <&\\|/l(?:_unsafe)?(.*?)&>  (.*?)  </&> ",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "os\\/macos[#]?(\\d*)[.]?(\\d*)[.]?(\\d*)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "os\\/macos[#]?(\\d*)[.]?(\\d*)[.]?(\\d*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(Milestone )(XT[^;/]*) Build",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "; {0,2}(Milestone )(XT[^;/]*) Build", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(Nokia)([ _\\-]{0,5})([^;/]{0,50}) Build",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(Nokia)([ _\\-]{0,5})([^;/]{0,50}) Build",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "nextval\\('\"?\\w+\"?\\.?\"?\\w+\"?'(::regclass)?\\)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "nextval\\('\"?\\w+\"?\\.?\"?\\w+\"?'(::regclass)?\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\{%-?\\s*macro\\s+([a-zA-Z_]\\w*)\\s*\\(",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\{%-?\\s*macro\\s+([a-zA-Z_]\\w*)\\s*\\(",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "line:?\\s?(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "line:?\\s?(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "xref\\r?\\n?.*\\r?\\n?.*65535\\sf",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "xref\\r?\\n?.*\\r?\\n?.*65535\\sf", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "trailer\\r?\\n?.*\\/Size.*\\r?\\n?\\.*",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "trailer\\r?\\n?.*\\/Size.*\\r?\\n?\\.*",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "https?:\\/\\/([\\w\\.-]+)([\\/\\w \\.-]*)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "https?:\\/\\/([\\w\\.-]+)([\\/\\w \\.-]*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "https://dotnetfiddle\\.net(?:/Widget)?/(?<id>[\\w-]+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "https://dotnetfiddle\\.net(?:/Widget)?/(?<id>[\\w-]+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "https?://gitlab\\.com/([\\w-]+)/([\\w-]+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "https?://gitlab\\.com/([\\w-]+)/([\\w-]+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "https?://github\\.com/([^/]+)/([^/]+)/?.*",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "https?://github\\.com/([^/]+)/([^/]+)/?.*",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "https?://gitlab\\.com/([^/]+)/([^/]+)/?.*",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "https?://gitlab\\.com/([^/]+)/([^/]+)/?.*",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "https?://codeberg\\.org/([^/]+)/([^/]+)/?.*",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "https?://codeberg\\.org/([^/]+)/([^/]+)/?.*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "https?://bitbucket\\.org/([^/]+)/([^/]+)/?.*",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "https?://bitbucket\\.org/([^/]+)/([^/]+)/?.*",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "https?://(?<domain>[^/]+)/\\w+/comment/(?<comment_id>\\w+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "https?://(?<domain>[^/]+)/\\w+/comment/(?<comment_id>\\w+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "https://(?:www\\.)?slideshare\\.net/slideshow/embed_code/key/(?<id>\\w{12,14})",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "https://(?:www\\.)?slideshare\\.net/slideshow/embed_code/key/(?<id>\\w{12,14})",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}Pantech([^;/]{1,30}).{0,200}? Build/",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}Pantech([^;/]{1,30}).{0,200}? Build/",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}Micromax[ _](P\\d{3}[^;/]*) Build",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}Micromax[ _](P\\d{3}[^;/]*) Build",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}Micromax[ _](A\\d{2,3}[^;/]*) Build",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}Micromax[ _](A\\d{2,3}[^;/]*) Build",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}LAVA[ _]([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}LAVA[ _]([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}HTC[ _]([^;]{1,200}); Windows Phone",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}HTC[ _]([^;]{1,200}); Windows Phone",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "https?://[^\\s<>\"{}|\\\\^`\\[\\]]+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "https?://[^\\s<>\"{}|\\\\^`\\[\\]]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "https?://api\\.rubyonrails\\.org/v\\d+\\.",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "https?://api\\.rubyonrails\\.org/v\\d+\\.",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "attachedTemplate\" Target=\"http[s]?:\\/\\/[^\"]{4,60}",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "attachedTemplate\" Target=\"http[s]?:\\/\\/[^\"]{4,60}",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4122usize,
        id: "0bc1d5d412a8de78",
        pattern: "; {0,2}([Uu])([89]\\d{3}) Build",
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
        index: 13140usize,
        id: "104c9b3a207351aa",
        pattern: "charset=\"?([^;\"]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/email_in.pl",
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
        index: 327usize,
        id: "7f646f0726a1252f",
        pattern: "#\\[CoversClass\\(\\\\?([\\w\\\\]+)::class\\)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingPackageAttributeInTests.php",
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
        index: 4127usize,
        id: "862f0cbcaf6b6bfc",
        pattern: "; {0,2}([^;\\/]+) Build/HCL",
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
        index: 8453usize,
        id: "de54dace455cd34d",
        pattern: "\\{(?:\\/:)?([\\w_]+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 4130usize,
        id: "46bea450ba3b26cd",
        pattern: "; {0,2}([^;]{1,200}) Build/Karbonn",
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
        index: 138usize,
        id: "4ca5f5f9c167bc5d",
        pattern: " <&\\|/l(?:_unsafe)?(.*?)&>  (.*?)  </&> ",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N/Extract.pm",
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
        index: 13616usize,
        id: "fdc0ec8f1489e55a",
        pattern: "os\\/macos[#]?(\\d*)[.]?(\\d*)[.]?(\\d*)",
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
        index: 4008usize,
        id: "9d84622074fc9c98",
        pattern: "; {0,2}(Milestone )(XT[^;/]*) Build",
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
        index: 4022usize,
        id: "59de6bca0f32738b",
        pattern: "; {0,2}(Nokia)([ _\\-]{0,5})([^;/]{0,50}) Build",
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
        index: 13582usize,
        id: "fbae06bc7e0ec7fb",
        pattern: "nextval\\('\"?\\w+\"?\\.?\"?\\w+\"?'(::regclass)?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/Schema.php",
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
        index: 8434usize,
        id: "a5de611b1871815c",
        pattern: "\\{%-?\\s*macro\\s+([a-zA-Z_]\\w*)\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 13517usize,
        id: "38e701fa09ed5b56",
        pattern: "line:?\\s?(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/FrontMatter/Exception/FrontMatterParseException.php",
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
        index: 13927usize,
        id: "a80ea69aecb29911",
        pattern: "xref\\r?\\n?.*\\r?\\n?.*65535\\sf",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13823usize,
        id: "4916dfab8c3ac444",
        pattern: "trailer\\r?\\n?.*\\/Size.*\\r?\\n?\\.*",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13439usize,
        id: "34322e4ae9880ab7",
        pattern: "https?:\\/\\/([\\w\\.-]+)([\\/\\w \\.-]*)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/url.yar",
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
        index: 13390usize,
        id: "53ce0ecb984596bc",
        pattern: "https://dotnetfiddle\\.net(?:/Widget)?/(?<id>[\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/dotnet_fiddle_tag.rb",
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
        index: 13435usize,
        id: "06baa68c80752d8f",
        pattern: "https?://gitlab\\.com/([\\w-]+)/([\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13433usize,
        id: "17dcb9c4283859eb",
        pattern: "https?://github\\.com/([^/]+)/([^/]+)/?.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13436usize,
        id: "23324fbcc094faf3",
        pattern: "https?://gitlab\\.com/([^/]+)/([^/]+)/?.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13430usize,
        id: "c47ba9c4a2f8eb2c",
        pattern: "https?://codeberg\\.org/([^/]+)/([^/]+)/?.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13429usize,
        id: "dc2ecf097b941c84",
        pattern: "https?://bitbucket\\.org/([^/]+)/([^/]+)/?.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13419usize,
        id: "f4083ce357a776a6",
        pattern: "https?://(?<domain>[^/]+)/\\w+/comment/(?<comment_id>\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/comment_tag.rb",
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
        index: 13379usize,
        id: "032d9280568c9f69",
        pattern: "https://(?:www\\.)?slideshare\\.net/slideshow/embed_code/key/(?<id>\\w{12,14})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/slideshare_tag.rb",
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
        index: 4179usize,
        id: "fd70055846f7e624",
        pattern: "; {0,2}Pantech([^;/]{1,30}).{0,200}? Build/",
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
        index: 4174usize,
        id: "a56b1a58bd484cc7",
        pattern: "; {0,2}Micromax[ _](P\\d{3}[^;/]*) Build",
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
        index: 4173usize,
        id: "ef85e5d219e8fbda",
        pattern: "; {0,2}Micromax[ _](A\\d{2,3}[^;/]*) Build",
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
        index: 4171usize,
        id: "35ae91f6f033a220",
        pattern: "; {0,2}LAVA[ _]([^;/]{1,100}) Build",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4165usize,
        id: "725f87a88aac2367",
        pattern: "; {0,2}HTC[ _]([^;]{1,200}); Windows Phone",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13422usize,
        id: "bd2a388cb9970315",
        pattern: "https?://[^\\s<>\"{}|\\\\^`\\[\\]]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/article.rb",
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
        index: 13428usize,
        id: "12d9e0676008c621",
        pattern: "https?://api\\.rubyonrails\\.org/v\\d+\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 13089usize,
        id: "3a9441b84321c017",
        pattern: "attachedTemplate\" Target=\"http[s]?:\\/\\/[^\"]{4,60}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/susp_office_template_injection.yar",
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
    fn setup_native_0bc1d5d412a8de78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BC1D5D412A8DE78,
        GROUP_NAME,
        "count_pcre_0_2_uu_89_0bc1d5d412a8de78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bc1d5d412a8de78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bc1d5d412a8de78)]
    fn native_0bc1d5d412a8de78(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bc1d5d412a8de78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bc1d5d412a8de78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BC1D5D412A8DE78,
        GROUP_NAME,
        "count_rust_0_2_uu_89_0bc1d5d412a8de78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bc1d5d412a8de78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bc1d5d412a8de78)]
    fn rust_0bc1d5d412a8de78(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bc1d5d412a8de78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bc1d5d412a8de78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BC1D5D412A8DE78,
        GROUP_NAME,
        "count_rust_0_2_uu_89_0bc1d5d412a8de78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bc1d5d412a8de78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bc1d5d412a8de78)]
    fn reference_0bc1d5d412a8de78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bc1d5d412a8de78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_104c9b3a207351aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_104C9B3A207351AA,
        GROUP_NAME,
        "count_rust_charset_104c9b3a207351aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_104c9b3a207351aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_104c9b3a207351aa)]
    fn rust_104c9b3a207351aa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_104c9b3a207351aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_104c9b3a207351aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_104C9B3A207351AA,
        GROUP_NAME,
        "count_rust_charset_104c9b3a207351aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_104c9b3a207351aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_104c9b3a207351aa)]
    fn reference_104c9b3a207351aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_104c9b3a207351aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f646f0726a1252f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F646F0726A1252F,
        GROUP_NAME,
        "count_pcre_coversclass_w_class_7f646f0726a1252f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f646f0726a1252f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f646f0726a1252f)]
    fn native_7f646f0726a1252f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f646f0726a1252f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f646f0726a1252f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F646F0726A1252F,
        GROUP_NAME,
        "count_rust_coversclass_w_class_7f646f0726a1252f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f646f0726a1252f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f646f0726a1252f)]
    fn rust_7f646f0726a1252f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f646f0726a1252f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f646f0726a1252f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F646F0726A1252F,
        GROUP_NAME,
        "count_rust_coversclass_w_class_7f646f0726a1252f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f646f0726a1252f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f646f0726a1252f)]
    fn reference_7f646f0726a1252f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f646f0726a1252f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_862f0cbcaf6b6bfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_862F0CBCAF6B6BFC,
        GROUP_NAME,
        "count_rust_0_2_build_hcl_862f0cbcaf6b6bfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_862f0cbcaf6b6bfc)]
    fn rust_862f0cbcaf6b6bfc(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_862f0cbcaf6b6bfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_862f0cbcaf6b6bfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_862F0CBCAF6B6BFC,
        GROUP_NAME,
        "count_rust_0_2_build_hcl_862f0cbcaf6b6bfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_862f0cbcaf6b6bfc)]
    fn reference_862f0cbcaf6b6bfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_862f0cbcaf6b6bfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de54dace455cd34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DE54DACE455CD34D, GROUP_NAME, "count_pcre_w_de54dace455cd34d")]
    #[bench::empty(args = (0usize), setup = setup_native_de54dace455cd34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de54dace455cd34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de54dace455cd34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de54dace455cd34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de54dace455cd34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de54dace455cd34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de54dace455cd34d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de54dace455cd34d)]
    #[bench::space_run(args = (8usize), setup = setup_native_de54dace455cd34d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de54dace455cd34d)]
    #[bench::alternating(args = (10usize), setup = setup_native_de54dace455cd34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de54dace455cd34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de54dace455cd34d)]
    fn native_de54dace455cd34d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de54dace455cd34d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de54dace455cd34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DE54DACE455CD34D, GROUP_NAME, "count_rust_w_de54dace455cd34d")]
    #[bench::empty(args = (0usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de54dace455cd34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de54dace455cd34d)]
    fn rust_de54dace455cd34d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de54dace455cd34d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de54dace455cd34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE54DACE455CD34D,
        GROUP_NAME,
        "count_rust_w_de54dace455cd34d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de54dace455cd34d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de54dace455cd34d)]
    fn reference_de54dace455cd34d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de54dace455cd34d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46bea450ba3b26cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46BEA450BA3B26CD,
        GROUP_NAME,
        "count_pcre_0_2_1_200_46bea450ba3b26cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46bea450ba3b26cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46bea450ba3b26cd)]
    fn native_46bea450ba3b26cd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46bea450ba3b26cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46bea450ba3b26cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46BEA450BA3B26CD,
        GROUP_NAME,
        "count_rust_0_2_1_200_46bea450ba3b26cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46bea450ba3b26cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46bea450ba3b26cd)]
    fn rust_46bea450ba3b26cd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46bea450ba3b26cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46bea450ba3b26cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46BEA450BA3B26CD,
        GROUP_NAME,
        "count_rust_0_2_1_200_46bea450ba3b26cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46bea450ba3b26cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46bea450ba3b26cd)]
    fn reference_46bea450ba3b26cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46bea450ba3b26cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ca5f5f9c167bc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CA5F5F9C167BC5D,
        GROUP_NAME,
        "count_rust_l_unsafe_4ca5f5f9c167bc5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ca5f5f9c167bc5d)]
    fn rust_4ca5f5f9c167bc5d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ca5f5f9c167bc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ca5f5f9c167bc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CA5F5F9C167BC5D,
        GROUP_NAME,
        "count_rust_l_unsafe_4ca5f5f9c167bc5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ca5f5f9c167bc5d)]
    fn reference_4ca5f5f9c167bc5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ca5f5f9c167bc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdc0ec8f1489e55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDC0EC8F1489E55A,
        GROUP_NAME,
        "count_pcre_os_macos_d_d_fdc0ec8f1489e55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdc0ec8f1489e55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdc0ec8f1489e55a)]
    fn native_fdc0ec8f1489e55a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdc0ec8f1489e55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdc0ec8f1489e55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDC0EC8F1489E55A,
        GROUP_NAME,
        "count_rust_os_macos_d_d_fdc0ec8f1489e55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdc0ec8f1489e55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdc0ec8f1489e55a)]
    fn rust_fdc0ec8f1489e55a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdc0ec8f1489e55a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdc0ec8f1489e55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDC0EC8F1489E55A,
        GROUP_NAME,
        "count_rust_os_macos_d_d_fdc0ec8f1489e55a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdc0ec8f1489e55a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdc0ec8f1489e55a)]
    fn reference_fdc0ec8f1489e55a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdc0ec8f1489e55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d84622074fc9c98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D84622074FC9C98,
        GROUP_NAME,
        "count_rust_0_2_milestone_xt_9d84622074fc9c98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d84622074fc9c98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d84622074fc9c98)]
    fn rust_9d84622074fc9c98(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d84622074fc9c98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d84622074fc9c98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D84622074FC9C98,
        GROUP_NAME,
        "count_rust_0_2_milestone_xt_9d84622074fc9c98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d84622074fc9c98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d84622074fc9c98)]
    fn reference_9d84622074fc9c98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d84622074fc9c98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59de6bca0f32738b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59DE6BCA0F32738B,
        GROUP_NAME,
        "count_pcre_0_2_nokia_0_59de6bca0f32738b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::space_run(args = (8usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::alternating(args = (10usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59de6bca0f32738b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59de6bca0f32738b)]
    fn native_59de6bca0f32738b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59de6bca0f32738b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59de6bca0f32738b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59DE6BCA0F32738B,
        GROUP_NAME,
        "count_rust_0_2_nokia_0_59de6bca0f32738b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59de6bca0f32738b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59de6bca0f32738b)]
    fn rust_59de6bca0f32738b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59de6bca0f32738b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59de6bca0f32738b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59DE6BCA0F32738B,
        GROUP_NAME,
        "count_rust_0_2_nokia_0_59de6bca0f32738b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59de6bca0f32738b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59de6bca0f32738b)]
    fn reference_59de6bca0f32738b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59de6bca0f32738b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbae06bc7e0ec7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBAE06BC7E0EC7FB,
        GROUP_NAME,
        "count_rust_nextval_w_w_regclass_fbae06bc7e0ec7fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbae06bc7e0ec7fb)]
    fn rust_fbae06bc7e0ec7fb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbae06bc7e0ec7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbae06bc7e0ec7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBAE06BC7E0EC7FB,
        GROUP_NAME,
        "count_rust_nextval_w_w_regclass_fbae06bc7e0ec7fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbae06bc7e0ec7fb)]
    fn reference_fbae06bc7e0ec7fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbae06bc7e0ec7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5de611b1871815c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5DE611B1871815C,
        GROUP_NAME,
        "count_pcre_s_macro_s_a_a5de611b1871815c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5de611b1871815c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5de611b1871815c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5de611b1871815c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5de611b1871815c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5de611b1871815c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5de611b1871815c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5de611b1871815c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5de611b1871815c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5de611b1871815c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5de611b1871815c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5de611b1871815c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5de611b1871815c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5de611b1871815c)]
    fn native_a5de611b1871815c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5de611b1871815c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5de611b1871815c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5DE611B1871815C,
        GROUP_NAME,
        "count_rust_s_macro_s_a_a5de611b1871815c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5de611b1871815c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5de611b1871815c)]
    fn rust_a5de611b1871815c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5de611b1871815c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5de611b1871815c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5DE611B1871815C,
        GROUP_NAME,
        "count_rust_s_macro_s_a_a5de611b1871815c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5de611b1871815c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5de611b1871815c)]
    fn reference_a5de611b1871815c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5de611b1871815c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38e701fa09ed5b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38E701FA09ED5B56,
        GROUP_NAME,
        "count_pcre_line_s_d_38e701fa09ed5b56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::space_run(args = (8usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::alternating(args = (10usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38e701fa09ed5b56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38e701fa09ed5b56)]
    fn native_38e701fa09ed5b56(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38e701fa09ed5b56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38e701fa09ed5b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38E701FA09ED5B56,
        GROUP_NAME,
        "count_rust_line_s_d_38e701fa09ed5b56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38e701fa09ed5b56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38e701fa09ed5b56)]
    fn rust_38e701fa09ed5b56(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38e701fa09ed5b56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38e701fa09ed5b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38E701FA09ED5B56,
        GROUP_NAME,
        "count_rust_line_s_d_38e701fa09ed5b56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38e701fa09ed5b56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38e701fa09ed5b56)]
    fn reference_38e701fa09ed5b56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38e701fa09ed5b56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a80ea69aecb29911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A80EA69AECB29911,
        GROUP_NAME,
        "count_rust_xref_r_n_r_a80ea69aecb29911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a80ea69aecb29911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a80ea69aecb29911)]
    fn rust_a80ea69aecb29911(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a80ea69aecb29911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a80ea69aecb29911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A80EA69AECB29911,
        GROUP_NAME,
        "count_rust_xref_r_n_r_a80ea69aecb29911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a80ea69aecb29911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a80ea69aecb29911)]
    fn reference_a80ea69aecb29911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a80ea69aecb29911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4916dfab8c3ac444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4916DFAB8C3AC444,
        GROUP_NAME,
        "count_rust_trailer_r_n_size_4916dfab8c3ac444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4916dfab8c3ac444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4916dfab8c3ac444)]
    fn rust_4916dfab8c3ac444(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4916dfab8c3ac444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4916dfab8c3ac444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4916DFAB8C3AC444,
        GROUP_NAME,
        "count_rust_trailer_r_n_size_4916dfab8c3ac444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4916dfab8c3ac444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4916dfab8c3ac444)]
    fn reference_4916dfab8c3ac444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4916dfab8c3ac444"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34322e4ae9880ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34322E4AE9880AB7,
        GROUP_NAME,
        "count_pcre_https_w_w_34322e4ae9880ab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::space_run(args = (8usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::alternating(args = (10usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34322e4ae9880ab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34322e4ae9880ab7)]
    fn native_34322e4ae9880ab7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34322e4ae9880ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34322e4ae9880ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34322E4AE9880AB7,
        GROUP_NAME,
        "count_rust_https_w_w_34322e4ae9880ab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34322e4ae9880ab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34322e4ae9880ab7)]
    fn rust_34322e4ae9880ab7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34322e4ae9880ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34322e4ae9880ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34322E4AE9880AB7,
        GROUP_NAME,
        "count_rust_https_w_w_34322e4ae9880ab7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34322e4ae9880ab7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34322e4ae9880ab7)]
    fn reference_34322e4ae9880ab7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34322e4ae9880ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53ce0ecb984596bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53CE0ECB984596BC,
        GROUP_NAME,
        "count_pcre_https_dotnetfiddle_net_widge_53ce0ecb984596bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53ce0ecb984596bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53ce0ecb984596bc)]
    fn native_53ce0ecb984596bc(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53ce0ecb984596bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53ce0ecb984596bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53CE0ECB984596BC,
        GROUP_NAME,
        "count_rust_https_dotnetfiddle_net_widge_53ce0ecb984596bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53ce0ecb984596bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53ce0ecb984596bc)]
    fn rust_53ce0ecb984596bc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53ce0ecb984596bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53ce0ecb984596bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53CE0ECB984596BC,
        GROUP_NAME,
        "count_rust_https_dotnetfiddle_net_widge_53ce0ecb984596bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53ce0ecb984596bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53ce0ecb984596bc)]
    fn reference_53ce0ecb984596bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53ce0ecb984596bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06baa68c80752d8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06BAA68C80752D8F,
        GROUP_NAME,
        "count_pcre_https_gitlab_com_w_06baa68c80752d8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06baa68c80752d8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06baa68c80752d8f)]
    fn native_06baa68c80752d8f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06baa68c80752d8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06baa68c80752d8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06BAA68C80752D8F,
        GROUP_NAME,
        "count_rust_https_gitlab_com_w_06baa68c80752d8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06baa68c80752d8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06baa68c80752d8f)]
    fn rust_06baa68c80752d8f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06baa68c80752d8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06baa68c80752d8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06BAA68C80752D8F,
        GROUP_NAME,
        "count_rust_https_gitlab_com_w_06baa68c80752d8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06baa68c80752d8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06baa68c80752d8f)]
    fn reference_06baa68c80752d8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06baa68c80752d8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17dcb9c4283859eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17DCB9C4283859EB,
        GROUP_NAME,
        "count_rust_https_github_com_17dcb9c4283859eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17dcb9c4283859eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17dcb9c4283859eb)]
    fn rust_17dcb9c4283859eb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17dcb9c4283859eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17dcb9c4283859eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17DCB9C4283859EB,
        GROUP_NAME,
        "count_rust_https_github_com_17dcb9c4283859eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17dcb9c4283859eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17dcb9c4283859eb)]
    fn reference_17dcb9c4283859eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17dcb9c4283859eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23324fbcc094faf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23324FBCC094FAF3,
        GROUP_NAME,
        "count_rust_https_gitlab_com_23324fbcc094faf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23324fbcc094faf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23324fbcc094faf3)]
    fn rust_23324fbcc094faf3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23324fbcc094faf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23324fbcc094faf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23324FBCC094FAF3,
        GROUP_NAME,
        "count_rust_https_gitlab_com_23324fbcc094faf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23324fbcc094faf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23324fbcc094faf3)]
    fn reference_23324fbcc094faf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23324fbcc094faf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c47ba9c4a2f8eb2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C47BA9C4A2F8EB2C,
        GROUP_NAME,
        "count_rust_https_codeberg_org_c47ba9c4a2f8eb2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c47ba9c4a2f8eb2c)]
    fn rust_c47ba9c4a2f8eb2c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c47ba9c4a2f8eb2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c47ba9c4a2f8eb2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C47BA9C4A2F8EB2C,
        GROUP_NAME,
        "count_rust_https_codeberg_org_c47ba9c4a2f8eb2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c47ba9c4a2f8eb2c)]
    fn reference_c47ba9c4a2f8eb2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c47ba9c4a2f8eb2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc2ecf097b941c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC2ECF097B941C84,
        GROUP_NAME,
        "count_rust_https_bitbucket_org_dc2ecf097b941c84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc2ecf097b941c84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc2ecf097b941c84)]
    fn rust_dc2ecf097b941c84(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc2ecf097b941c84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc2ecf097b941c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC2ECF097B941C84,
        GROUP_NAME,
        "count_rust_https_bitbucket_org_dc2ecf097b941c84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc2ecf097b941c84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc2ecf097b941c84)]
    fn reference_dc2ecf097b941c84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc2ecf097b941c84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4083ce357a776a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4083CE357A776A6,
        GROUP_NAME,
        "count_pcre_https_domain_w_comment_f4083ce357a776a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4083ce357a776a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4083ce357a776a6)]
    fn native_f4083ce357a776a6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4083ce357a776a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4083ce357a776a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4083CE357A776A6,
        GROUP_NAME,
        "count_rust_https_domain_w_comment_f4083ce357a776a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4083ce357a776a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4083ce357a776a6)]
    fn rust_f4083ce357a776a6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4083ce357a776a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4083ce357a776a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4083CE357A776A6,
        GROUP_NAME,
        "count_rust_https_domain_w_comment_f4083ce357a776a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4083ce357a776a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4083ce357a776a6)]
    fn reference_f4083ce357a776a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4083ce357a776a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_032d9280568c9f69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_032D9280568C9F69,
        GROUP_NAME,
        "count_pcre_https_www_slideshare_net_032d9280568c9f69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_032d9280568c9f69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_032d9280568c9f69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_032d9280568c9f69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_032d9280568c9f69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_032d9280568c9f69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_032d9280568c9f69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_032d9280568c9f69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_032d9280568c9f69)]
    #[bench::space_run(args = (8usize), setup = setup_native_032d9280568c9f69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_032d9280568c9f69)]
    #[bench::alternating(args = (10usize), setup = setup_native_032d9280568c9f69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_032d9280568c9f69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_032d9280568c9f69)]
    fn native_032d9280568c9f69(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_032d9280568c9f69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_032d9280568c9f69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_032D9280568C9F69,
        GROUP_NAME,
        "count_rust_https_www_slideshare_net_032d9280568c9f69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_032d9280568c9f69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_032d9280568c9f69)]
    fn rust_032d9280568c9f69(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_032d9280568c9f69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_032d9280568c9f69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_032D9280568C9F69,
        GROUP_NAME,
        "count_rust_https_www_slideshare_net_032d9280568c9f69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_032d9280568c9f69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_032d9280568c9f69)]
    fn reference_032d9280568c9f69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_032d9280568c9f69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd70055846f7e624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD70055846F7E624,
        GROUP_NAME,
        "count_pcre_0_2_pantech_1_fd70055846f7e624"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd70055846f7e624)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd70055846f7e624)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd70055846f7e624)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd70055846f7e624)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd70055846f7e624)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd70055846f7e624)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd70055846f7e624)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd70055846f7e624)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd70055846f7e624)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd70055846f7e624)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd70055846f7e624)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd70055846f7e624)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd70055846f7e624)]
    fn native_fd70055846f7e624(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd70055846f7e624"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd70055846f7e624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD70055846F7E624,
        GROUP_NAME,
        "count_rust_0_2_pantech_1_fd70055846f7e624"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd70055846f7e624)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd70055846f7e624)]
    fn rust_fd70055846f7e624(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd70055846f7e624"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd70055846f7e624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD70055846F7E624,
        GROUP_NAME,
        "count_rust_0_2_pantech_1_fd70055846f7e624"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd70055846f7e624)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd70055846f7e624)]
    fn reference_fd70055846f7e624(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd70055846f7e624"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a56b1a58bd484cc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A56B1A58BD484CC7,
        GROUP_NAME,
        "count_pcre_0_2_micromax_p_a56b1a58bd484cc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a56b1a58bd484cc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a56b1a58bd484cc7)]
    fn native_a56b1a58bd484cc7(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a56b1a58bd484cc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a56b1a58bd484cc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A56B1A58BD484CC7,
        GROUP_NAME,
        "count_rust_0_2_micromax_p_a56b1a58bd484cc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a56b1a58bd484cc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a56b1a58bd484cc7)]
    fn rust_a56b1a58bd484cc7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a56b1a58bd484cc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a56b1a58bd484cc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A56B1A58BD484CC7,
        GROUP_NAME,
        "count_rust_0_2_micromax_p_a56b1a58bd484cc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a56b1a58bd484cc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a56b1a58bd484cc7)]
    fn reference_a56b1a58bd484cc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a56b1a58bd484cc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef85e5d219e8fbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF85E5D219E8FBDA,
        GROUP_NAME,
        "count_pcre_0_2_micromax_a_ef85e5d219e8fbda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef85e5d219e8fbda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef85e5d219e8fbda)]
    fn native_ef85e5d219e8fbda(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef85e5d219e8fbda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef85e5d219e8fbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF85E5D219E8FBDA,
        GROUP_NAME,
        "count_rust_0_2_micromax_a_ef85e5d219e8fbda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef85e5d219e8fbda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef85e5d219e8fbda)]
    fn rust_ef85e5d219e8fbda(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef85e5d219e8fbda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef85e5d219e8fbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF85E5D219E8FBDA,
        GROUP_NAME,
        "count_rust_0_2_micromax_a_ef85e5d219e8fbda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef85e5d219e8fbda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef85e5d219e8fbda)]
    fn reference_ef85e5d219e8fbda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef85e5d219e8fbda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35ae91f6f033a220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35AE91F6F033A220,
        GROUP_NAME,
        "count_pcre_0_2_lava_1_35ae91f6f033a220"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::space_run(args = (8usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::alternating(args = (10usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35ae91f6f033a220)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35ae91f6f033a220)]
    fn native_35ae91f6f033a220(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35ae91f6f033a220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35ae91f6f033a220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35AE91F6F033A220,
        GROUP_NAME,
        "count_rust_0_2_lava_1_35ae91f6f033a220"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35ae91f6f033a220)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35ae91f6f033a220)]
    fn rust_35ae91f6f033a220(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35ae91f6f033a220"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35ae91f6f033a220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35AE91F6F033A220,
        GROUP_NAME,
        "count_rust_0_2_lava_1_35ae91f6f033a220"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35ae91f6f033a220)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35ae91f6f033a220)]
    fn reference_35ae91f6f033a220(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35ae91f6f033a220"
        );
        std::hint::black_box(result)
    }
    fn setup_native_725f87a88aac2367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_725F87A88AAC2367,
        GROUP_NAME,
        "count_pcre_0_2_htc_1_725f87a88aac2367"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_725f87a88aac2367)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_725f87a88aac2367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_725f87a88aac2367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_725f87a88aac2367)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_725f87a88aac2367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_725f87a88aac2367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_725f87a88aac2367)]
    #[bench::zero_run(args = (7usize), setup = setup_native_725f87a88aac2367)]
    #[bench::space_run(args = (8usize), setup = setup_native_725f87a88aac2367)]
    #[bench::newline_run(args = (9usize), setup = setup_native_725f87a88aac2367)]
    #[bench::alternating(args = (10usize), setup = setup_native_725f87a88aac2367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_725f87a88aac2367)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_725f87a88aac2367)]
    fn native_725f87a88aac2367(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_725f87a88aac2367"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_725f87a88aac2367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_725F87A88AAC2367,
        GROUP_NAME,
        "count_rust_0_2_htc_1_725f87a88aac2367"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::space_run(args = (8usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::alternating(args = (10usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_725f87a88aac2367)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_725f87a88aac2367)]
    fn rust_725f87a88aac2367(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_725f87a88aac2367"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_725f87a88aac2367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_725F87A88AAC2367,
        GROUP_NAME,
        "count_rust_0_2_htc_1_725f87a88aac2367"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_725f87a88aac2367)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_725f87a88aac2367)]
    fn reference_725f87a88aac2367(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_725f87a88aac2367"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd2a388cb9970315(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD2A388CB9970315,
        GROUP_NAME,
        "count_rust_https_s_bd2a388cb9970315"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd2a388cb9970315)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd2a388cb9970315)]
    fn rust_bd2a388cb9970315(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd2a388cb9970315"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd2a388cb9970315(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD2A388CB9970315,
        GROUP_NAME,
        "count_rust_https_s_bd2a388cb9970315"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd2a388cb9970315)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd2a388cb9970315)]
    fn reference_bd2a388cb9970315(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd2a388cb9970315"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12d9e0676008c621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12D9E0676008C621,
        GROUP_NAME,
        "count_rust_https_api_rubyonrails_org_12d9e0676008c621"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12d9e0676008c621)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12d9e0676008c621)]
    fn rust_12d9e0676008c621(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12d9e0676008c621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12d9e0676008c621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12D9E0676008C621,
        GROUP_NAME,
        "count_rust_https_api_rubyonrails_org_12d9e0676008c621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12d9e0676008c621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12d9e0676008c621)]
    fn reference_12d9e0676008c621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12d9e0676008c621"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a9441b84321c017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A9441B84321C017,
        GROUP_NAME,
        "count_rust_attachedtemplate_target_http_3a9441b84321c017"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a9441b84321c017)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a9441b84321c017)]
    fn rust_3a9441b84321c017(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a9441b84321c017"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9441b84321c017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9441B84321C017,
        GROUP_NAME,
        "count_rust_attachedtemplate_target_http_3a9441b84321c017"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9441b84321c017)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9441b84321c017)]
    fn reference_3a9441b84321c017(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9441b84321c017"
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
                criterion::BenchmarkId::new(NATIVE_0BC1D5D412A8DE78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bc1d5d412a8de78(regime);
                    bencher.iter(|| native_0bc1d5d412a8de78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BC1D5D412A8DE78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bc1d5d412a8de78(regime);
                    bencher.iter(|| rust_0bc1d5d412a8de78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BC1D5D412A8DE78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bc1d5d412a8de78(regime);
                    bencher.iter(|| reference_0bc1d5d412a8de78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_104C9B3A207351AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_104c9b3a207351aa(regime);
                    bencher.iter(|| rust_104c9b3a207351aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_104C9B3A207351AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_104c9b3a207351aa(regime);
                    bencher.iter(|| reference_104c9b3a207351aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F646F0726A1252F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f646f0726a1252f(regime);
                    bencher.iter(|| native_7f646f0726a1252f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F646F0726A1252F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f646f0726a1252f(regime);
                    bencher.iter(|| rust_7f646f0726a1252f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F646F0726A1252F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f646f0726a1252f(regime);
                    bencher.iter(|| reference_7f646f0726a1252f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_862F0CBCAF6B6BFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_862f0cbcaf6b6bfc(regime);
                    bencher.iter(|| rust_862f0cbcaf6b6bfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_862F0CBCAF6B6BFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_862f0cbcaf6b6bfc(regime);
                    bencher.iter(|| reference_862f0cbcaf6b6bfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE54DACE455CD34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de54dace455cd34d(regime);
                    bencher.iter(|| native_de54dace455cd34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE54DACE455CD34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de54dace455cd34d(regime);
                    bencher.iter(|| rust_de54dace455cd34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE54DACE455CD34D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de54dace455cd34d(regime);
                    bencher.iter(|| reference_de54dace455cd34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46BEA450BA3B26CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46bea450ba3b26cd(regime);
                    bencher.iter(|| native_46bea450ba3b26cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46BEA450BA3B26CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46bea450ba3b26cd(regime);
                    bencher.iter(|| rust_46bea450ba3b26cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46BEA450BA3B26CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46bea450ba3b26cd(regime);
                    bencher.iter(|| reference_46bea450ba3b26cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CA5F5F9C167BC5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ca5f5f9c167bc5d(regime);
                    bencher.iter(|| rust_4ca5f5f9c167bc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CA5F5F9C167BC5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ca5f5f9c167bc5d(regime);
                    bencher.iter(|| reference_4ca5f5f9c167bc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDC0EC8F1489E55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdc0ec8f1489e55a(regime);
                    bencher.iter(|| native_fdc0ec8f1489e55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDC0EC8F1489E55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdc0ec8f1489e55a(regime);
                    bencher.iter(|| rust_fdc0ec8f1489e55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDC0EC8F1489E55A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdc0ec8f1489e55a(regime);
                    bencher.iter(|| reference_fdc0ec8f1489e55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D84622074FC9C98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d84622074fc9c98(regime);
                    bencher.iter(|| rust_9d84622074fc9c98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D84622074FC9C98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d84622074fc9c98(regime);
                    bencher.iter(|| reference_9d84622074fc9c98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59DE6BCA0F32738B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59de6bca0f32738b(regime);
                    bencher.iter(|| native_59de6bca0f32738b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59DE6BCA0F32738B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59de6bca0f32738b(regime);
                    bencher.iter(|| rust_59de6bca0f32738b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59DE6BCA0F32738B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59de6bca0f32738b(regime);
                    bencher.iter(|| reference_59de6bca0f32738b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBAE06BC7E0EC7FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbae06bc7e0ec7fb(regime);
                    bencher.iter(|| rust_fbae06bc7e0ec7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBAE06BC7E0EC7FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbae06bc7e0ec7fb(regime);
                    bencher.iter(|| reference_fbae06bc7e0ec7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5DE611B1871815C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5de611b1871815c(regime);
                    bencher.iter(|| native_a5de611b1871815c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5DE611B1871815C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5de611b1871815c(regime);
                    bencher.iter(|| rust_a5de611b1871815c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5DE611B1871815C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5de611b1871815c(regime);
                    bencher.iter(|| reference_a5de611b1871815c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38E701FA09ED5B56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38e701fa09ed5b56(regime);
                    bencher.iter(|| native_38e701fa09ed5b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38E701FA09ED5B56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38e701fa09ed5b56(regime);
                    bencher.iter(|| rust_38e701fa09ed5b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38E701FA09ED5B56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38e701fa09ed5b56(regime);
                    bencher.iter(|| reference_38e701fa09ed5b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A80EA69AECB29911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a80ea69aecb29911(regime);
                    bencher.iter(|| rust_a80ea69aecb29911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A80EA69AECB29911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a80ea69aecb29911(regime);
                    bencher.iter(|| reference_a80ea69aecb29911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4916DFAB8C3AC444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4916dfab8c3ac444(regime);
                    bencher.iter(|| rust_4916dfab8c3ac444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4916DFAB8C3AC444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4916dfab8c3ac444(regime);
                    bencher.iter(|| reference_4916dfab8c3ac444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34322E4AE9880AB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34322e4ae9880ab7(regime);
                    bencher.iter(|| native_34322e4ae9880ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34322E4AE9880AB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34322e4ae9880ab7(regime);
                    bencher.iter(|| rust_34322e4ae9880ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34322E4AE9880AB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34322e4ae9880ab7(regime);
                    bencher.iter(|| reference_34322e4ae9880ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53CE0ECB984596BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53ce0ecb984596bc(regime);
                    bencher.iter(|| native_53ce0ecb984596bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53CE0ECB984596BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53ce0ecb984596bc(regime);
                    bencher.iter(|| rust_53ce0ecb984596bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53CE0ECB984596BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53ce0ecb984596bc(regime);
                    bencher.iter(|| reference_53ce0ecb984596bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06BAA68C80752D8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06baa68c80752d8f(regime);
                    bencher.iter(|| native_06baa68c80752d8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06BAA68C80752D8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06baa68c80752d8f(regime);
                    bencher.iter(|| rust_06baa68c80752d8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06BAA68C80752D8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06baa68c80752d8f(regime);
                    bencher.iter(|| reference_06baa68c80752d8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17DCB9C4283859EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17dcb9c4283859eb(regime);
                    bencher.iter(|| rust_17dcb9c4283859eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17DCB9C4283859EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17dcb9c4283859eb(regime);
                    bencher.iter(|| reference_17dcb9c4283859eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23324FBCC094FAF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23324fbcc094faf3(regime);
                    bencher.iter(|| rust_23324fbcc094faf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23324FBCC094FAF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23324fbcc094faf3(regime);
                    bencher.iter(|| reference_23324fbcc094faf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C47BA9C4A2F8EB2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c47ba9c4a2f8eb2c(regime);
                    bencher.iter(|| rust_c47ba9c4a2f8eb2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C47BA9C4A2F8EB2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c47ba9c4a2f8eb2c(regime);
                    bencher.iter(|| reference_c47ba9c4a2f8eb2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC2ECF097B941C84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc2ecf097b941c84(regime);
                    bencher.iter(|| rust_dc2ecf097b941c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC2ECF097B941C84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc2ecf097b941c84(regime);
                    bencher.iter(|| reference_dc2ecf097b941c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4083CE357A776A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4083ce357a776a6(regime);
                    bencher.iter(|| native_f4083ce357a776a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4083CE357A776A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4083ce357a776a6(regime);
                    bencher.iter(|| rust_f4083ce357a776a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4083CE357A776A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4083ce357a776a6(regime);
                    bencher.iter(|| reference_f4083ce357a776a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_032D9280568C9F69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_032d9280568c9f69(regime);
                    bencher.iter(|| native_032d9280568c9f69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_032D9280568C9F69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_032d9280568c9f69(regime);
                    bencher.iter(|| rust_032d9280568c9f69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_032D9280568C9F69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_032d9280568c9f69(regime);
                    bencher.iter(|| reference_032d9280568c9f69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD70055846F7E624.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd70055846f7e624(regime);
                    bencher.iter(|| native_fd70055846f7e624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD70055846F7E624.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd70055846f7e624(regime);
                    bencher.iter(|| rust_fd70055846f7e624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD70055846F7E624.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd70055846f7e624(regime);
                    bencher.iter(|| reference_fd70055846f7e624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A56B1A58BD484CC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a56b1a58bd484cc7(regime);
                    bencher.iter(|| native_a56b1a58bd484cc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A56B1A58BD484CC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a56b1a58bd484cc7(regime);
                    bencher.iter(|| rust_a56b1a58bd484cc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A56B1A58BD484CC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a56b1a58bd484cc7(regime);
                    bencher.iter(|| reference_a56b1a58bd484cc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF85E5D219E8FBDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef85e5d219e8fbda(regime);
                    bencher.iter(|| native_ef85e5d219e8fbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF85E5D219E8FBDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef85e5d219e8fbda(regime);
                    bencher.iter(|| rust_ef85e5d219e8fbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF85E5D219E8FBDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef85e5d219e8fbda(regime);
                    bencher.iter(|| reference_ef85e5d219e8fbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35AE91F6F033A220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35ae91f6f033a220(regime);
                    bencher.iter(|| native_35ae91f6f033a220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35AE91F6F033A220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35ae91f6f033a220(regime);
                    bencher.iter(|| rust_35ae91f6f033a220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35AE91F6F033A220.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35ae91f6f033a220(regime);
                    bencher.iter(|| reference_35ae91f6f033a220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_725F87A88AAC2367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_725f87a88aac2367(regime);
                    bencher.iter(|| native_725f87a88aac2367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_725F87A88AAC2367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_725f87a88aac2367(regime);
                    bencher.iter(|| rust_725f87a88aac2367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_725F87A88AAC2367.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_725f87a88aac2367(regime);
                    bencher.iter(|| reference_725f87a88aac2367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD2A388CB9970315.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd2a388cb9970315(regime);
                    bencher.iter(|| rust_bd2a388cb9970315(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD2A388CB9970315.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd2a388cb9970315(regime);
                    bencher.iter(|| reference_bd2a388cb9970315(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12D9E0676008C621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12d9e0676008c621(regime);
                    bencher.iter(|| rust_12d9e0676008c621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12D9E0676008C621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12d9e0676008c621(regime);
                    bencher.iter(|| reference_12d9e0676008c621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A9441B84321C017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a9441b84321c017(regime);
                    bencher.iter(|| rust_3a9441b84321c017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9441B84321C017.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9441b84321c017(regime);
                    bencher.iter(|| reference_3a9441b84321c017(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0BC1D5D412A8DE78 , RUST_0BC1D5D412A8DE78 , REFERENCE_0BC1D5D412A8DE78 , RUST_104C9B3A207351AA , REFERENCE_104C9B3A207351AA , NATIVE_7F646F0726A1252F , RUST_7F646F0726A1252F , REFERENCE_7F646F0726A1252F , RUST_862F0CBCAF6B6BFC , REFERENCE_862F0CBCAF6B6BFC , NATIVE_DE54DACE455CD34D , RUST_DE54DACE455CD34D , REFERENCE_DE54DACE455CD34D , NATIVE_46BEA450BA3B26CD , RUST_46BEA450BA3B26CD , REFERENCE_46BEA450BA3B26CD , RUST_4CA5F5F9C167BC5D , REFERENCE_4CA5F5F9C167BC5D , NATIVE_FDC0EC8F1489E55A , RUST_FDC0EC8F1489E55A , REFERENCE_FDC0EC8F1489E55A , RUST_9D84622074FC9C98 , REFERENCE_9D84622074FC9C98 , NATIVE_59DE6BCA0F32738B , RUST_59DE6BCA0F32738B , REFERENCE_59DE6BCA0F32738B , RUST_FBAE06BC7E0EC7FB , REFERENCE_FBAE06BC7E0EC7FB , NATIVE_A5DE611B1871815C , RUST_A5DE611B1871815C , REFERENCE_A5DE611B1871815C , NATIVE_38E701FA09ED5B56 , RUST_38E701FA09ED5B56 , REFERENCE_38E701FA09ED5B56 , RUST_A80EA69AECB29911 , REFERENCE_A80EA69AECB29911 , RUST_4916DFAB8C3AC444 , REFERENCE_4916DFAB8C3AC444 , NATIVE_34322E4AE9880AB7 , RUST_34322E4AE9880AB7 , REFERENCE_34322E4AE9880AB7 , NATIVE_53CE0ECB984596BC , RUST_53CE0ECB984596BC , REFERENCE_53CE0ECB984596BC , NATIVE_06BAA68C80752D8F , RUST_06BAA68C80752D8F , REFERENCE_06BAA68C80752D8F , RUST_17DCB9C4283859EB , REFERENCE_17DCB9C4283859EB , RUST_23324FBCC094FAF3 , REFERENCE_23324FBCC094FAF3 , RUST_C47BA9C4A2F8EB2C , REFERENCE_C47BA9C4A2F8EB2C , RUST_DC2ECF097B941C84 , REFERENCE_DC2ECF097B941C84 , NATIVE_F4083CE357A776A6 , RUST_F4083CE357A776A6 , REFERENCE_F4083CE357A776A6 , NATIVE_032D9280568C9F69 , RUST_032D9280568C9F69 , REFERENCE_032D9280568C9F69 , NATIVE_FD70055846F7E624 , RUST_FD70055846F7E624 , REFERENCE_FD70055846F7E624 , NATIVE_A56B1A58BD484CC7 , RUST_A56B1A58BD484CC7 , REFERENCE_A56B1A58BD484CC7 , NATIVE_EF85E5D219E8FBDA , RUST_EF85E5D219E8FBDA , REFERENCE_EF85E5D219E8FBDA , NATIVE_35AE91F6F033A220 , RUST_35AE91F6F033A220 , REFERENCE_35AE91F6F033A220 , NATIVE_725F87A88AAC2367 , RUST_725F87A88AAC2367 , REFERENCE_725F87A88AAC2367 , RUST_BD2A388CB9970315 , REFERENCE_BD2A388CB9970315 , RUST_12D9E0676008C621 , REFERENCE_12D9E0676008C621 , RUST_3A9441B84321C017 , REFERENCE_3A9441B84321C017] , } , } ,);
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
