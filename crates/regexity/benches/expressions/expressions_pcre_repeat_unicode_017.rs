//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_017";
regexity::regex!(
    Native0,
    "\\(Mobile; Nokia_([A-Za-z0-9\\-]{1,100})_.{1,100}; rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\(Mobile; Nokia_([A-Za-z0-9\\-]{1,100})_.{1,100}; rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\(Mobile; LYF\\/([A-Za-z0-9\\-]{1,100})\\/.{0,100};.{0,100}rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\(Mobile; LYF\\/([A-Za-z0-9\\-]{1,100})\\/.{0,100};.{0,100}rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Migration(\\d{10})", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Migration(\\d{10})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "SAMSUNG-ANDROID-MMS/([^;/]{1,100})",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "SAMSUNG-ANDROID-MMS/([^;/]{1,100})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.(\\d{1,12})", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.(\\d{1,12})", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "embed%2F(.{4,11})", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "embed%2F(.{4,11})", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "height=(\\d{3,4})", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "height=(\\d{3,4})", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "Build/HCL ME Tablet ([^;\\)]{1,3})[\\);]",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "Build/HCL ME Tablet ([^;\\)]{1,3})[\\);]",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "ARCHOS; GOGI; ([^;]{1,200});", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "ARCHOS; GOGI; ([^;]{1,200});", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "ref: refs/heads/(.*?)\\s+HEAD", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "ref: refs/heads/(.*?)\\s+HEAD", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\{(.*?)(\\?)?\\}", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\{(.*?)(\\?)?\\}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "<h3>example-(.*?)/?</h3>", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "<h3>example-(.*?)/?</h3>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "<rule(.*?)>(.*?<\\/rule>)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "<rule(.*?)>(.*?<\\/rule>)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "<category(.*?)>(.*?<\\/category>)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<category(.*?)>(.*?<\\/category>)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "opengraphobject:\\[(\\d*?) : (.*?) : title=\"(.*?)\" : description=\"(.*?)\"\\]",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "opengraphobject:\\[(\\d*?) : (.*?) : title=\"(.*?)\" : description=\"(.*?)\"\\]",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<nabble_img src=\"(.*?)\" (.*?)>", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<nabble_img src=\"(.*?)\" (.*?)>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "<nabble_a href=\"(.*?)\">(.*?)</nabble_a>",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "<nabble_a href=\"(.*?)\">(.*?)</nabble_a>",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\\"\\\"(.*?)\\\"\\\"", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\\"\\\"(.*?)\\\"\\\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Segment (.*?) is not a supported segment",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "Segment (.*?) is not a supported segment",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\\\\\#\\{(.*?)\\}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\\\\\#\\{(.*?)\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "<rule>(.*?)</rule>", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "<rule>(.*?)</rule>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\%5B([^\\%5B\\%5D]*?)\\%5D", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\%5B([^\\%5B\\%5D]*?)\\%5D", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "yyvsp\\[(.*?)\\]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "yyvsp\\[(.*?)\\]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "<message>(.*?)<\\/message>", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "<message>(.*?)<\\/message>", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, " DEFAULT '(.*?)'", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, " DEFAULT '(.*?)'", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<!--(.*?)-->", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<!--(.*?)-->", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "COMMENT '(.*?)'", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "COMMENT '(.*?)'", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "TAB_TITLE\\[(.*?)\\]", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "TAB_TITLE\\[(.*?)\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\{rows\\}(.*?)\\{\\/rows\\}", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\{rows\\}(.*?)\\{\\/rows\\}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "<div class=\"d-msg-text\">(.*?)</div>",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "<div class=\"d-msg-text\">(.*?)</div>",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "<pre><code>(.*?)</code></pre>", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "<pre><code>(.*?)</code></pre>", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\{unwrap\\}(.*?)\\{\\/unwrap\\}", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\{unwrap\\}(.*?)\\{\\/unwrap\\}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6513usize,
        id: "c2d5576849946131",
        pattern: "\\(Mobile; Nokia_([A-Za-z0-9\\-]{1,100})_.{1,100}; rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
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
        index: 6512usize,
        id: "bcdb66876ef7b1b0",
        pattern: "\\(Mobile; LYF\\/([A-Za-z0-9\\-]{1,100})\\/.{0,100};.{0,100}rv:[^\\)]{1,100}\\) Gecko/[^\\/]{1,100} Firefox/[^\\/]{1,100} KAIOS/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4982usize,
        id: "09ae32e92a5fab65",
        pattern: "Migration(\\d{10})",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/Migration/NoAfterStatementRule.php",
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
        index: 5128usize,
        id: "3b5e68651eb1d76f",
        pattern: "SAMSUNG-ANDROID-MMS/([^;/]{1,100})",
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
        index: 6632usize,
        id: "6c836ff7b0f93592",
        pattern: "\\.(\\d{1,12})",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 13229usize,
        id: "9c226ebae11d1eb0",
        pattern: "embed%2F(.{4,11})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
        index: 13353usize,
        id: "dd8db7ebf40a385b",
        pattern: "height=(\\d{3,4})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codepen_tag.rb",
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
        index: 4669usize,
        id: "0a73c1ea74461d08",
        pattern: "Build/HCL ME Tablet ([^;\\)]{1,3})[\\);]",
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
        index: 4594usize,
        id: "9444954645a6e7e3",
        pattern: "ARCHOS; GOGI; ([^;]{1,200});",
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
        index: 13690usize,
        id: "577b903ca0480dfb",
        pattern: "ref: refs/heads/(.*?)\\s+HEAD",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/resource_auditor.rb",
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
        index: 8450usize,
        id: "af41577d7acca2fe",
        pattern: "\\{(.*?)(\\?)?\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/RouteUrlGenerator.php",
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
        index: 4396usize,
        id: "8b403f6ee0e62015",
        pattern: "<h3>example-(.*?)/?</h3>",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/hackage.rb",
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
        index: 4446usize,
        id: "9f04b1e546587158",
        pattern: "<rule(.*?)>(.*?<\\/rule>)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 4380usize,
        id: "a2dc0ca63cc952a8",
        pattern: "<category(.*?)>(.*?<\\/category>)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 13612usize,
        id: "ee68a3d32be18e6c",
        pattern: "opengraphobject:\\[(\\d*?) : (.*?) : title=\"(.*?)\" : description=\"(.*?)\"\\]",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/yammer.rb",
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
        index: 4428usize,
        id: "a08cd77d6aabaae0",
        pattern: "<nabble_img src=\"(.*?)\" (.*?)>",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 4427usize,
        id: "bf0bb7f31b857550",
        pattern: "<nabble_a href=\"(.*?)\">(.*?)</nabble_a>",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 6233usize,
        id: "4aaf9248d1bfffc7",
        pattern: "\\\"\\\"(.*?)\\\"\\\"",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/EmailParser.pm",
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
        index: 5155usize,
        id: "525d78652d240c07",
        pattern: "Segment (.*?) is not a supported segment",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/CronArchive.php",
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
        index: 7522usize,
        id: "673bae01ea2a9bf4",
        pattern: "\\\\\\#\\{(.*?)\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/util.rb",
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
        index: 4447usize,
        id: "69ee85b65e0ac642",
        pattern: "<rule>(.*?)</rule>",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/list-bad-rules",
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
        index: 6356usize,
        id: "7fac22f90e5b6665",
        pattern: "\\%5B([^\\%5B\\%5D]*?)\\%5D",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Util/Url/UrlCleaner.php",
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
        index: 13932usize,
        id: "956f4092bcdebedc",
        pattern: "yyvsp\\[(.*?)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 4420usize,
        id: "988218fe164f9f7e",
        pattern: "<message>(.*?)<\\/message>",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Trackback.php",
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
        index: 144usize,
        id: "a78ef1adf694d0b8",
        pattern: " DEFAULT '(.*?)'",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/upgrade.php",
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
        index: 4203usize,
        id: "be476446cf0302b8",
        pattern: "<!--(.*?)-->",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/filter/src/Plugin/Filter/FilterUrl.php",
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
        index: 4741usize,
        id: "c645bd56cd821372",
        pattern: "COMMENT '(.*?)'",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/cubrid/QueryBuilder.php",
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
        index: 5185usize,
        id: "c9408c6b0b89a98f",
        pattern: "TAB_TITLE\\[(.*?)\\]",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8539usize,
        id: "deeefd544c552b0c",
        pattern: "\\{rows\\}(.*?)\\{\\/rows\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Unit_test.php",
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
        index: 4382usize,
        id: "ec6702f12b98eaa5",
        pattern: "<div class=\"d-msg-text\">(.*?)</div>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/password/drivers/domainfactory.php",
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
        index: 4443usize,
        id: "f82a7770ff258fcd",
        pattern: "<pre><code>(.*?)</code></pre>",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/agent_session_renderers/markdown_renderer.rb",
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
        index: 8540usize,
        id: "ff8df1816e9dca00",
        pattern: "\\{unwrap\\}(.*?)\\{\\/unwrap\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Email.php",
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
    fn setup_native_c2d5576849946131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2D5576849946131,
        GROUP_NAME,
        "count_pcre_mobile_nokia_a_za_c2d5576849946131"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2d5576849946131)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2d5576849946131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2d5576849946131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2d5576849946131)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2d5576849946131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2d5576849946131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2d5576849946131)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2d5576849946131)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2d5576849946131)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2d5576849946131)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2d5576849946131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2d5576849946131)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2d5576849946131)]
    fn native_c2d5576849946131(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2d5576849946131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2d5576849946131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2D5576849946131,
        GROUP_NAME,
        "count_rust_mobile_nokia_a_za_c2d5576849946131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2d5576849946131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2d5576849946131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2d5576849946131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2d5576849946131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2d5576849946131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2d5576849946131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2d5576849946131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2d5576849946131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2d5576849946131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2d5576849946131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2d5576849946131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2d5576849946131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2d5576849946131)]
    fn rust_c2d5576849946131(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2d5576849946131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2d5576849946131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2D5576849946131,
        GROUP_NAME,
        "count_rust_mobile_nokia_a_za_c2d5576849946131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2d5576849946131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2d5576849946131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2d5576849946131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2d5576849946131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2d5576849946131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2d5576849946131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2d5576849946131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2d5576849946131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2d5576849946131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2d5576849946131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2d5576849946131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2d5576849946131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2d5576849946131)]
    fn reference_c2d5576849946131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2d5576849946131"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcdb66876ef7b1b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCDB66876EF7B1B0,
        GROUP_NAME,
        "count_pcre_mobile_lyf_a_za_bcdb66876ef7b1b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcdb66876ef7b1b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcdb66876ef7b1b0)]
    fn native_bcdb66876ef7b1b0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcdb66876ef7b1b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcdb66876ef7b1b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCDB66876EF7B1B0,
        GROUP_NAME,
        "count_rust_mobile_lyf_a_za_bcdb66876ef7b1b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcdb66876ef7b1b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcdb66876ef7b1b0)]
    fn rust_bcdb66876ef7b1b0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcdb66876ef7b1b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcdb66876ef7b1b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCDB66876EF7B1B0,
        GROUP_NAME,
        "count_rust_mobile_lyf_a_za_bcdb66876ef7b1b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcdb66876ef7b1b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcdb66876ef7b1b0)]
    fn reference_bcdb66876ef7b1b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcdb66876ef7b1b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09ae32e92a5fab65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09AE32E92A5FAB65,
        GROUP_NAME,
        "count_pcre_migration_d_10_09ae32e92a5fab65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::space_run(args = (8usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::alternating(args = (10usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09ae32e92a5fab65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09ae32e92a5fab65)]
    fn native_09ae32e92a5fab65(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09ae32e92a5fab65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09ae32e92a5fab65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09AE32E92A5FAB65,
        GROUP_NAME,
        "count_rust_migration_d_10_09ae32e92a5fab65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09ae32e92a5fab65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09ae32e92a5fab65)]
    fn rust_09ae32e92a5fab65(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09ae32e92a5fab65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09ae32e92a5fab65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09AE32E92A5FAB65,
        GROUP_NAME,
        "count_rust_migration_d_10_09ae32e92a5fab65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09ae32e92a5fab65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09ae32e92a5fab65)]
    fn reference_09ae32e92a5fab65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09ae32e92a5fab65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b5e68651eb1d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B5E68651EB1D76F,
        GROUP_NAME,
        "count_pcre_samsung_android_mms_1_3b5e68651eb1d76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b5e68651eb1d76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b5e68651eb1d76f)]
    fn native_3b5e68651eb1d76f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b5e68651eb1d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b5e68651eb1d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B5E68651EB1D76F,
        GROUP_NAME,
        "count_rust_samsung_android_mms_1_3b5e68651eb1d76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b5e68651eb1d76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b5e68651eb1d76f)]
    fn rust_3b5e68651eb1d76f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b5e68651eb1d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b5e68651eb1d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B5E68651EB1D76F,
        GROUP_NAME,
        "count_rust_samsung_android_mms_1_3b5e68651eb1d76f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b5e68651eb1d76f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b5e68651eb1d76f)]
    fn reference_3b5e68651eb1d76f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b5e68651eb1d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c836ff7b0f93592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C836FF7B0F93592,
        GROUP_NAME,
        "count_pcre_d_1_12_6c836ff7b0f93592"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c836ff7b0f93592)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c836ff7b0f93592)]
    fn native_6c836ff7b0f93592(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c836ff7b0f93592"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c836ff7b0f93592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C836FF7B0F93592,
        GROUP_NAME,
        "count_rust_d_1_12_6c836ff7b0f93592"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c836ff7b0f93592)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c836ff7b0f93592)]
    fn rust_6c836ff7b0f93592(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c836ff7b0f93592"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c836ff7b0f93592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C836FF7B0F93592,
        GROUP_NAME,
        "count_rust_d_1_12_6c836ff7b0f93592"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c836ff7b0f93592)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c836ff7b0f93592)]
    fn reference_6c836ff7b0f93592(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c836ff7b0f93592"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c226ebae11d1eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C226EBAE11D1EB0,
        GROUP_NAME,
        "count_pcre_embed_2f_4_11_9c226ebae11d1eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c226ebae11d1eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c226ebae11d1eb0)]
    fn native_9c226ebae11d1eb0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c226ebae11d1eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c226ebae11d1eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C226EBAE11D1EB0,
        GROUP_NAME,
        "count_rust_embed_2f_4_11_9c226ebae11d1eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c226ebae11d1eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c226ebae11d1eb0)]
    fn rust_9c226ebae11d1eb0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c226ebae11d1eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c226ebae11d1eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C226EBAE11D1EB0,
        GROUP_NAME,
        "count_rust_embed_2f_4_11_9c226ebae11d1eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c226ebae11d1eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c226ebae11d1eb0)]
    fn reference_9c226ebae11d1eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c226ebae11d1eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd8db7ebf40a385b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD8DB7EBF40A385B,
        GROUP_NAME,
        "count_pcre_height_d_3_4_dd8db7ebf40a385b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd8db7ebf40a385b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd8db7ebf40a385b)]
    fn native_dd8db7ebf40a385b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd8db7ebf40a385b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd8db7ebf40a385b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD8DB7EBF40A385B,
        GROUP_NAME,
        "count_rust_height_d_3_4_dd8db7ebf40a385b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd8db7ebf40a385b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd8db7ebf40a385b)]
    fn rust_dd8db7ebf40a385b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd8db7ebf40a385b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd8db7ebf40a385b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD8DB7EBF40A385B,
        GROUP_NAME,
        "count_rust_height_d_3_4_dd8db7ebf40a385b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd8db7ebf40a385b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd8db7ebf40a385b)]
    fn reference_dd8db7ebf40a385b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd8db7ebf40a385b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a73c1ea74461d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A73C1EA74461D08,
        GROUP_NAME,
        "count_rust_build_hcl_me_tablet_0a73c1ea74461d08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a73c1ea74461d08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a73c1ea74461d08)]
    fn rust_0a73c1ea74461d08(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a73c1ea74461d08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a73c1ea74461d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A73C1EA74461D08,
        GROUP_NAME,
        "count_rust_build_hcl_me_tablet_0a73c1ea74461d08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a73c1ea74461d08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a73c1ea74461d08)]
    fn reference_0a73c1ea74461d08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a73c1ea74461d08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9444954645a6e7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9444954645A6E7E3,
        GROUP_NAME,
        "count_pcre_archos_gogi_1_200_9444954645a6e7e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9444954645a6e7e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9444954645a6e7e3)]
    fn native_9444954645a6e7e3(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9444954645a6e7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9444954645a6e7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9444954645A6E7E3,
        GROUP_NAME,
        "count_rust_archos_gogi_1_200_9444954645a6e7e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9444954645a6e7e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9444954645a6e7e3)]
    fn rust_9444954645a6e7e3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9444954645a6e7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9444954645a6e7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9444954645A6E7E3,
        GROUP_NAME,
        "count_rust_archos_gogi_1_200_9444954645a6e7e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9444954645a6e7e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9444954645a6e7e3)]
    fn reference_9444954645a6e7e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9444954645a6e7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_577b903ca0480dfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_577B903CA0480DFB,
        GROUP_NAME,
        "count_rust_ref_refs_heads_s_577b903ca0480dfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_577b903ca0480dfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_577b903ca0480dfb)]
    fn rust_577b903ca0480dfb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_577b903ca0480dfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_577b903ca0480dfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_577B903CA0480DFB,
        GROUP_NAME,
        "count_rust_ref_refs_heads_s_577b903ca0480dfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_577b903ca0480dfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_577b903ca0480dfb)]
    fn reference_577b903ca0480dfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_577b903ca0480dfb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af41577d7acca2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF41577D7ACCA2FE,
        GROUP_NAME,
        "count_pcre_pattern_af41577d7acca2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af41577d7acca2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af41577d7acca2fe)]
    fn native_af41577d7acca2fe(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af41577d7acca2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af41577d7acca2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF41577D7ACCA2FE,
        GROUP_NAME,
        "count_rust_pattern_af41577d7acca2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af41577d7acca2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af41577d7acca2fe)]
    fn rust_af41577d7acca2fe(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af41577d7acca2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af41577d7acca2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF41577D7ACCA2FE,
        GROUP_NAME,
        "count_rust_pattern_af41577d7acca2fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af41577d7acca2fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af41577d7acca2fe)]
    fn reference_af41577d7acca2fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af41577d7acca2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b403f6ee0e62015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B403F6EE0E62015,
        GROUP_NAME,
        "count_rust_h3_example_h3_8b403f6ee0e62015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b403f6ee0e62015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b403f6ee0e62015)]
    fn rust_8b403f6ee0e62015(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b403f6ee0e62015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b403f6ee0e62015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B403F6EE0E62015,
        GROUP_NAME,
        "count_rust_h3_example_h3_8b403f6ee0e62015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b403f6ee0e62015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b403f6ee0e62015)]
    fn reference_8b403f6ee0e62015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b403f6ee0e62015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f04b1e546587158(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F04B1E546587158,
        GROUP_NAME,
        "count_rust_rule_rule_9f04b1e546587158"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f04b1e546587158)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f04b1e546587158)]
    fn rust_9f04b1e546587158(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f04b1e546587158"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f04b1e546587158(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F04B1E546587158,
        GROUP_NAME,
        "count_rust_rule_rule_9f04b1e546587158"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f04b1e546587158)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f04b1e546587158)]
    fn reference_9f04b1e546587158(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f04b1e546587158"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2dc0ca63cc952a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2DC0CA63CC952A8,
        GROUP_NAME,
        "count_rust_category_category_a2dc0ca63cc952a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2dc0ca63cc952a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2dc0ca63cc952a8)]
    fn rust_a2dc0ca63cc952a8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2dc0ca63cc952a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2dc0ca63cc952a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2DC0CA63CC952A8,
        GROUP_NAME,
        "count_rust_category_category_a2dc0ca63cc952a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2dc0ca63cc952a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2dc0ca63cc952a8)]
    fn reference_a2dc0ca63cc952a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2dc0ca63cc952a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee68a3d32be18e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE68A3D32BE18E6C,
        GROUP_NAME,
        "count_pcre_opengraphobject_d_title_desc_ee68a3d32be18e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee68a3d32be18e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee68a3d32be18e6c)]
    fn native_ee68a3d32be18e6c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee68a3d32be18e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee68a3d32be18e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE68A3D32BE18E6C,
        GROUP_NAME,
        "count_rust_opengraphobject_d_title_desc_ee68a3d32be18e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee68a3d32be18e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee68a3d32be18e6c)]
    fn rust_ee68a3d32be18e6c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee68a3d32be18e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee68a3d32be18e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE68A3D32BE18E6C,
        GROUP_NAME,
        "count_rust_opengraphobject_d_title_desc_ee68a3d32be18e6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee68a3d32be18e6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee68a3d32be18e6c)]
    fn reference_ee68a3d32be18e6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee68a3d32be18e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a08cd77d6aabaae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A08CD77D6AABAAE0,
        GROUP_NAME,
        "count_rust_nabble_img_src_a08cd77d6aabaae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a08cd77d6aabaae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a08cd77d6aabaae0)]
    fn rust_a08cd77d6aabaae0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a08cd77d6aabaae0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a08cd77d6aabaae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A08CD77D6AABAAE0,
        GROUP_NAME,
        "count_rust_nabble_img_src_a08cd77d6aabaae0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a08cd77d6aabaae0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a08cd77d6aabaae0)]
    fn reference_a08cd77d6aabaae0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a08cd77d6aabaae0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf0bb7f31b857550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF0BB7F31B857550,
        GROUP_NAME,
        "count_rust_nabble_a_href_nabble_bf0bb7f31b857550"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf0bb7f31b857550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf0bb7f31b857550)]
    fn rust_bf0bb7f31b857550(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf0bb7f31b857550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf0bb7f31b857550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF0BB7F31B857550,
        GROUP_NAME,
        "count_rust_nabble_a_href_nabble_bf0bb7f31b857550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf0bb7f31b857550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf0bb7f31b857550)]
    fn reference_bf0bb7f31b857550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf0bb7f31b857550"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4aaf9248d1bfffc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AAF9248D1BFFFC7,
        GROUP_NAME,
        "count_rust_pattern_4aaf9248d1bfffc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4aaf9248d1bfffc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4aaf9248d1bfffc7)]
    fn rust_4aaf9248d1bfffc7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4aaf9248d1bfffc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4aaf9248d1bfffc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AAF9248D1BFFFC7,
        GROUP_NAME,
        "count_rust_pattern_4aaf9248d1bfffc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4aaf9248d1bfffc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4aaf9248d1bfffc7)]
    fn reference_4aaf9248d1bfffc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4aaf9248d1bfffc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_525d78652d240c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_525D78652D240C07,
        GROUP_NAME,
        "count_rust_segment_is_not_a_525d78652d240c07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_525d78652d240c07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_525d78652d240c07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_525d78652d240c07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_525d78652d240c07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_525d78652d240c07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_525d78652d240c07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_525d78652d240c07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_525d78652d240c07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_525d78652d240c07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_525d78652d240c07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_525d78652d240c07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_525d78652d240c07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_525d78652d240c07)]
    fn rust_525d78652d240c07(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_525d78652d240c07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_525d78652d240c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_525D78652D240C07,
        GROUP_NAME,
        "count_rust_segment_is_not_a_525d78652d240c07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_525d78652d240c07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_525d78652d240c07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_525d78652d240c07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_525d78652d240c07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_525d78652d240c07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_525d78652d240c07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_525d78652d240c07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_525d78652d240c07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_525d78652d240c07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_525d78652d240c07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_525d78652d240c07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_525d78652d240c07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_525d78652d240c07)]
    fn reference_525d78652d240c07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_525d78652d240c07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_673bae01ea2a9bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_673BAE01EA2A9BF4,
        GROUP_NAME,
        "count_rust_pattern_673bae01ea2a9bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_673bae01ea2a9bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_673bae01ea2a9bf4)]
    fn rust_673bae01ea2a9bf4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_673bae01ea2a9bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_673bae01ea2a9bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_673BAE01EA2A9BF4,
        GROUP_NAME,
        "count_rust_pattern_673bae01ea2a9bf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_673bae01ea2a9bf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_673bae01ea2a9bf4)]
    fn reference_673bae01ea2a9bf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_673bae01ea2a9bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69ee85b65e0ac642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69EE85B65E0AC642,
        GROUP_NAME,
        "count_rust_rule_rule_69ee85b65e0ac642"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69ee85b65e0ac642)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69ee85b65e0ac642)]
    fn rust_69ee85b65e0ac642(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69ee85b65e0ac642"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69ee85b65e0ac642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69EE85B65E0AC642,
        GROUP_NAME,
        "count_rust_rule_rule_69ee85b65e0ac642"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69ee85b65e0ac642)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69ee85b65e0ac642)]
    fn reference_69ee85b65e0ac642(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69ee85b65e0ac642"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fac22f90e5b6665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FAC22F90E5B6665,
        GROUP_NAME,
        "count_rust_5b_5b_5d_5d_7fac22f90e5b6665"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fac22f90e5b6665)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fac22f90e5b6665)]
    fn rust_7fac22f90e5b6665(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fac22f90e5b6665"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fac22f90e5b6665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FAC22F90E5B6665,
        GROUP_NAME,
        "count_rust_5b_5b_5d_5d_7fac22f90e5b6665"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fac22f90e5b6665)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fac22f90e5b6665)]
    fn reference_7fac22f90e5b6665(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fac22f90e5b6665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_956f4092bcdebedc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_956F4092BCDEBEDC, GROUP_NAME, "count_rust_yyvsp_956f4092bcdebedc")]
    #[bench::empty(args = (0usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_956f4092bcdebedc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_956f4092bcdebedc)]
    fn rust_956f4092bcdebedc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_956f4092bcdebedc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_956f4092bcdebedc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_956F4092BCDEBEDC,
        GROUP_NAME,
        "count_rust_yyvsp_956f4092bcdebedc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_956f4092bcdebedc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_956f4092bcdebedc)]
    fn reference_956f4092bcdebedc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_956f4092bcdebedc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_988218fe164f9f7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_988218FE164F9F7E,
        GROUP_NAME,
        "count_rust_message_message_988218fe164f9f7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_988218fe164f9f7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_988218fe164f9f7e)]
    fn rust_988218fe164f9f7e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_988218fe164f9f7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_988218fe164f9f7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_988218FE164F9F7E,
        GROUP_NAME,
        "count_rust_message_message_988218fe164f9f7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_988218fe164f9f7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_988218fe164f9f7e)]
    fn reference_988218fe164f9f7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_988218fe164f9f7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a78ef1adf694d0b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A78EF1ADF694D0B8,
        GROUP_NAME,
        "count_rust_default_a78ef1adf694d0b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a78ef1adf694d0b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a78ef1adf694d0b8)]
    fn rust_a78ef1adf694d0b8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a78ef1adf694d0b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a78ef1adf694d0b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A78EF1ADF694D0B8,
        GROUP_NAME,
        "count_rust_default_a78ef1adf694d0b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a78ef1adf694d0b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a78ef1adf694d0b8)]
    fn reference_a78ef1adf694d0b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a78ef1adf694d0b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be476446cf0302b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE476446CF0302B8,
        GROUP_NAME,
        "count_rust_pattern_be476446cf0302b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be476446cf0302b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be476446cf0302b8)]
    fn rust_be476446cf0302b8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be476446cf0302b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be476446cf0302b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE476446CF0302B8,
        GROUP_NAME,
        "count_rust_pattern_be476446cf0302b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be476446cf0302b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be476446cf0302b8)]
    fn reference_be476446cf0302b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be476446cf0302b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c645bd56cd821372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C645BD56CD821372,
        GROUP_NAME,
        "count_rust_comment_c645bd56cd821372"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c645bd56cd821372)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c645bd56cd821372)]
    fn rust_c645bd56cd821372(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c645bd56cd821372"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c645bd56cd821372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C645BD56CD821372,
        GROUP_NAME,
        "count_rust_comment_c645bd56cd821372"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c645bd56cd821372)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c645bd56cd821372)]
    fn reference_c645bd56cd821372(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c645bd56cd821372"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9408c6b0b89a98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9408C6B0B89A98F,
        GROUP_NAME,
        "count_rust_tab_title_c9408c6b0b89a98f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9408c6b0b89a98f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9408c6b0b89a98f)]
    fn rust_c9408c6b0b89a98f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9408c6b0b89a98f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9408c6b0b89a98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9408C6B0B89A98F,
        GROUP_NAME,
        "count_rust_tab_title_c9408c6b0b89a98f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9408c6b0b89a98f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9408c6b0b89a98f)]
    fn reference_c9408c6b0b89a98f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9408c6b0b89a98f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_deeefd544c552b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEEEFD544C552B0C,
        GROUP_NAME,
        "count_rust_rows_rows_deeefd544c552b0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_deeefd544c552b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_deeefd544c552b0c)]
    fn rust_deeefd544c552b0c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_deeefd544c552b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_deeefd544c552b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEEEFD544C552B0C,
        GROUP_NAME,
        "count_rust_rows_rows_deeefd544c552b0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_deeefd544c552b0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_deeefd544c552b0c)]
    fn reference_deeefd544c552b0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_deeefd544c552b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec6702f12b98eaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC6702F12B98EAA5,
        GROUP_NAME,
        "count_rust_div_class_d_msg_ec6702f12b98eaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec6702f12b98eaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec6702f12b98eaa5)]
    fn rust_ec6702f12b98eaa5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec6702f12b98eaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec6702f12b98eaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC6702F12B98EAA5,
        GROUP_NAME,
        "count_rust_div_class_d_msg_ec6702f12b98eaa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec6702f12b98eaa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec6702f12b98eaa5)]
    fn reference_ec6702f12b98eaa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec6702f12b98eaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f82a7770ff258fcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F82A7770FF258FCD,
        GROUP_NAME,
        "count_rust_pre_code_code_pre_f82a7770ff258fcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f82a7770ff258fcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f82a7770ff258fcd)]
    fn rust_f82a7770ff258fcd(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f82a7770ff258fcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f82a7770ff258fcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F82A7770FF258FCD,
        GROUP_NAME,
        "count_rust_pre_code_code_pre_f82a7770ff258fcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f82a7770ff258fcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f82a7770ff258fcd)]
    fn reference_f82a7770ff258fcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f82a7770ff258fcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff8df1816e9dca00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF8DF1816E9DCA00,
        GROUP_NAME,
        "count_rust_unwrap_unwrap_ff8df1816e9dca00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff8df1816e9dca00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff8df1816e9dca00)]
    fn rust_ff8df1816e9dca00(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff8df1816e9dca00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff8df1816e9dca00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF8DF1816E9DCA00,
        GROUP_NAME,
        "count_rust_unwrap_unwrap_ff8df1816e9dca00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff8df1816e9dca00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff8df1816e9dca00)]
    fn reference_ff8df1816e9dca00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff8df1816e9dca00"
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
                criterion::BenchmarkId::new(NATIVE_C2D5576849946131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2d5576849946131(regime);
                    bencher.iter(|| native_c2d5576849946131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2D5576849946131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2d5576849946131(regime);
                    bencher.iter(|| rust_c2d5576849946131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2D5576849946131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2d5576849946131(regime);
                    bencher.iter(|| reference_c2d5576849946131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCDB66876EF7B1B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcdb66876ef7b1b0(regime);
                    bencher.iter(|| native_bcdb66876ef7b1b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCDB66876EF7B1B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcdb66876ef7b1b0(regime);
                    bencher.iter(|| rust_bcdb66876ef7b1b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCDB66876EF7B1B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcdb66876ef7b1b0(regime);
                    bencher.iter(|| reference_bcdb66876ef7b1b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09AE32E92A5FAB65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09ae32e92a5fab65(regime);
                    bencher.iter(|| native_09ae32e92a5fab65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09AE32E92A5FAB65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09ae32e92a5fab65(regime);
                    bencher.iter(|| rust_09ae32e92a5fab65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09AE32E92A5FAB65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09ae32e92a5fab65(regime);
                    bencher.iter(|| reference_09ae32e92a5fab65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B5E68651EB1D76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b5e68651eb1d76f(regime);
                    bencher.iter(|| native_3b5e68651eb1d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B5E68651EB1D76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b5e68651eb1d76f(regime);
                    bencher.iter(|| rust_3b5e68651eb1d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B5E68651EB1D76F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b5e68651eb1d76f(regime);
                    bencher.iter(|| reference_3b5e68651eb1d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C836FF7B0F93592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c836ff7b0f93592(regime);
                    bencher.iter(|| native_6c836ff7b0f93592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C836FF7B0F93592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c836ff7b0f93592(regime);
                    bencher.iter(|| rust_6c836ff7b0f93592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C836FF7B0F93592.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c836ff7b0f93592(regime);
                    bencher.iter(|| reference_6c836ff7b0f93592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C226EBAE11D1EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c226ebae11d1eb0(regime);
                    bencher.iter(|| native_9c226ebae11d1eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C226EBAE11D1EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c226ebae11d1eb0(regime);
                    bencher.iter(|| rust_9c226ebae11d1eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C226EBAE11D1EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c226ebae11d1eb0(regime);
                    bencher.iter(|| reference_9c226ebae11d1eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD8DB7EBF40A385B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd8db7ebf40a385b(regime);
                    bencher.iter(|| native_dd8db7ebf40a385b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD8DB7EBF40A385B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd8db7ebf40a385b(regime);
                    bencher.iter(|| rust_dd8db7ebf40a385b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD8DB7EBF40A385B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd8db7ebf40a385b(regime);
                    bencher.iter(|| reference_dd8db7ebf40a385b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A73C1EA74461D08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a73c1ea74461d08(regime);
                    bencher.iter(|| rust_0a73c1ea74461d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A73C1EA74461D08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a73c1ea74461d08(regime);
                    bencher.iter(|| reference_0a73c1ea74461d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9444954645A6E7E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9444954645a6e7e3(regime);
                    bencher.iter(|| native_9444954645a6e7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9444954645A6E7E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9444954645a6e7e3(regime);
                    bencher.iter(|| rust_9444954645a6e7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9444954645A6E7E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9444954645a6e7e3(regime);
                    bencher.iter(|| reference_9444954645a6e7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_577B903CA0480DFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_577b903ca0480dfb(regime);
                    bencher.iter(|| rust_577b903ca0480dfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_577B903CA0480DFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_577b903ca0480dfb(regime);
                    bencher.iter(|| reference_577b903ca0480dfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF41577D7ACCA2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af41577d7acca2fe(regime);
                    bencher.iter(|| native_af41577d7acca2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF41577D7ACCA2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af41577d7acca2fe(regime);
                    bencher.iter(|| rust_af41577d7acca2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF41577D7ACCA2FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af41577d7acca2fe(regime);
                    bencher.iter(|| reference_af41577d7acca2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B403F6EE0E62015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b403f6ee0e62015(regime);
                    bencher.iter(|| rust_8b403f6ee0e62015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B403F6EE0E62015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b403f6ee0e62015(regime);
                    bencher.iter(|| reference_8b403f6ee0e62015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F04B1E546587158.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f04b1e546587158(regime);
                    bencher.iter(|| rust_9f04b1e546587158(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F04B1E546587158.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f04b1e546587158(regime);
                    bencher.iter(|| reference_9f04b1e546587158(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2DC0CA63CC952A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2dc0ca63cc952a8(regime);
                    bencher.iter(|| rust_a2dc0ca63cc952a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2DC0CA63CC952A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2dc0ca63cc952a8(regime);
                    bencher.iter(|| reference_a2dc0ca63cc952a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE68A3D32BE18E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee68a3d32be18e6c(regime);
                    bencher.iter(|| native_ee68a3d32be18e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE68A3D32BE18E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee68a3d32be18e6c(regime);
                    bencher.iter(|| rust_ee68a3d32be18e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE68A3D32BE18E6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee68a3d32be18e6c(regime);
                    bencher.iter(|| reference_ee68a3d32be18e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A08CD77D6AABAAE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a08cd77d6aabaae0(regime);
                    bencher.iter(|| rust_a08cd77d6aabaae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A08CD77D6AABAAE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a08cd77d6aabaae0(regime);
                    bencher.iter(|| reference_a08cd77d6aabaae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF0BB7F31B857550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf0bb7f31b857550(regime);
                    bencher.iter(|| rust_bf0bb7f31b857550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF0BB7F31B857550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf0bb7f31b857550(regime);
                    bencher.iter(|| reference_bf0bb7f31b857550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AAF9248D1BFFFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4aaf9248d1bfffc7(regime);
                    bencher.iter(|| rust_4aaf9248d1bfffc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AAF9248D1BFFFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4aaf9248d1bfffc7(regime);
                    bencher.iter(|| reference_4aaf9248d1bfffc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_525D78652D240C07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_525d78652d240c07(regime);
                    bencher.iter(|| rust_525d78652d240c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_525D78652D240C07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_525d78652d240c07(regime);
                    bencher.iter(|| reference_525d78652d240c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_673BAE01EA2A9BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_673bae01ea2a9bf4(regime);
                    bencher.iter(|| rust_673bae01ea2a9bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_673BAE01EA2A9BF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_673bae01ea2a9bf4(regime);
                    bencher.iter(|| reference_673bae01ea2a9bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69EE85B65E0AC642.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69ee85b65e0ac642(regime);
                    bencher.iter(|| rust_69ee85b65e0ac642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69EE85B65E0AC642.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69ee85b65e0ac642(regime);
                    bencher.iter(|| reference_69ee85b65e0ac642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FAC22F90E5B6665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fac22f90e5b6665(regime);
                    bencher.iter(|| rust_7fac22f90e5b6665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FAC22F90E5B6665.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fac22f90e5b6665(regime);
                    bencher.iter(|| reference_7fac22f90e5b6665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_956F4092BCDEBEDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_956f4092bcdebedc(regime);
                    bencher.iter(|| rust_956f4092bcdebedc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_956F4092BCDEBEDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_956f4092bcdebedc(regime);
                    bencher.iter(|| reference_956f4092bcdebedc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_988218FE164F9F7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_988218fe164f9f7e(regime);
                    bencher.iter(|| rust_988218fe164f9f7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_988218FE164F9F7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_988218fe164f9f7e(regime);
                    bencher.iter(|| reference_988218fe164f9f7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A78EF1ADF694D0B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a78ef1adf694d0b8(regime);
                    bencher.iter(|| rust_a78ef1adf694d0b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A78EF1ADF694D0B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a78ef1adf694d0b8(regime);
                    bencher.iter(|| reference_a78ef1adf694d0b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE476446CF0302B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be476446cf0302b8(regime);
                    bencher.iter(|| rust_be476446cf0302b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE476446CF0302B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be476446cf0302b8(regime);
                    bencher.iter(|| reference_be476446cf0302b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C645BD56CD821372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c645bd56cd821372(regime);
                    bencher.iter(|| rust_c645bd56cd821372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C645BD56CD821372.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c645bd56cd821372(regime);
                    bencher.iter(|| reference_c645bd56cd821372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9408C6B0B89A98F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9408c6b0b89a98f(regime);
                    bencher.iter(|| rust_c9408c6b0b89a98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9408C6B0B89A98F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9408c6b0b89a98f(regime);
                    bencher.iter(|| reference_c9408c6b0b89a98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEEEFD544C552B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_deeefd544c552b0c(regime);
                    bencher.iter(|| rust_deeefd544c552b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEEEFD544C552B0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_deeefd544c552b0c(regime);
                    bencher.iter(|| reference_deeefd544c552b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC6702F12B98EAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec6702f12b98eaa5(regime);
                    bencher.iter(|| rust_ec6702f12b98eaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC6702F12B98EAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec6702f12b98eaa5(regime);
                    bencher.iter(|| reference_ec6702f12b98eaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F82A7770FF258FCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f82a7770ff258fcd(regime);
                    bencher.iter(|| rust_f82a7770ff258fcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F82A7770FF258FCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f82a7770ff258fcd(regime);
                    bencher.iter(|| reference_f82a7770ff258fcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF8DF1816E9DCA00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff8df1816e9dca00(regime);
                    bencher.iter(|| rust_ff8df1816e9dca00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF8DF1816E9DCA00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff8df1816e9dca00(regime);
                    bencher.iter(|| reference_ff8df1816e9dca00(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C2D5576849946131 , RUST_C2D5576849946131 , REFERENCE_C2D5576849946131 , NATIVE_BCDB66876EF7B1B0 , RUST_BCDB66876EF7B1B0 , REFERENCE_BCDB66876EF7B1B0 , NATIVE_09AE32E92A5FAB65 , RUST_09AE32E92A5FAB65 , REFERENCE_09AE32E92A5FAB65 , NATIVE_3B5E68651EB1D76F , RUST_3B5E68651EB1D76F , REFERENCE_3B5E68651EB1D76F , NATIVE_6C836FF7B0F93592 , RUST_6C836FF7B0F93592 , REFERENCE_6C836FF7B0F93592 , NATIVE_9C226EBAE11D1EB0 , RUST_9C226EBAE11D1EB0 , REFERENCE_9C226EBAE11D1EB0 , NATIVE_DD8DB7EBF40A385B , RUST_DD8DB7EBF40A385B , REFERENCE_DD8DB7EBF40A385B , RUST_0A73C1EA74461D08 , REFERENCE_0A73C1EA74461D08 , NATIVE_9444954645A6E7E3 , RUST_9444954645A6E7E3 , REFERENCE_9444954645A6E7E3 , RUST_577B903CA0480DFB , REFERENCE_577B903CA0480DFB , NATIVE_AF41577D7ACCA2FE , RUST_AF41577D7ACCA2FE , REFERENCE_AF41577D7ACCA2FE , RUST_8B403F6EE0E62015 , REFERENCE_8B403F6EE0E62015 , RUST_9F04B1E546587158 , REFERENCE_9F04B1E546587158 , RUST_A2DC0CA63CC952A8 , REFERENCE_A2DC0CA63CC952A8 , NATIVE_EE68A3D32BE18E6C , RUST_EE68A3D32BE18E6C , REFERENCE_EE68A3D32BE18E6C , RUST_A08CD77D6AABAAE0 , REFERENCE_A08CD77D6AABAAE0 , RUST_BF0BB7F31B857550 , REFERENCE_BF0BB7F31B857550 , RUST_4AAF9248D1BFFFC7 , REFERENCE_4AAF9248D1BFFFC7 , RUST_525D78652D240C07 , REFERENCE_525D78652D240C07 , RUST_673BAE01EA2A9BF4 , REFERENCE_673BAE01EA2A9BF4 , RUST_69EE85B65E0AC642 , REFERENCE_69EE85B65E0AC642 , RUST_7FAC22F90E5B6665 , REFERENCE_7FAC22F90E5B6665 , RUST_956F4092BCDEBEDC , REFERENCE_956F4092BCDEBEDC , RUST_988218FE164F9F7E , REFERENCE_988218FE164F9F7E , RUST_A78EF1ADF694D0B8 , REFERENCE_A78EF1ADF694D0B8 , RUST_BE476446CF0302B8 , REFERENCE_BE476446CF0302B8 , RUST_C645BD56CD821372 , REFERENCE_C645BD56CD821372 , RUST_C9408C6B0B89A98F , REFERENCE_C9408C6B0B89A98F , RUST_DEEEFD544C552B0C , REFERENCE_DEEEFD544C552B0C , RUST_EC6702F12B98EAA5 , REFERENCE_EC6702F12B98EAA5 , RUST_F82A7770FF258FCD , REFERENCE_F82A7770FF258FCD , RUST_FF8DF1816E9DCA00 , REFERENCE_FF8DF1816E9DCA00] , } , } ,);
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
