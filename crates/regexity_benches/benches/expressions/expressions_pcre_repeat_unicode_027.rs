//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_027";
regexity::regex!(Native0, "width=\"[^\"]*\"", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "width=\"[^\"]*\"", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<[\\s]*script", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<[\\s]*script", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "<\\s*x[-:]([\\w\\-:.]*)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "<\\s*x[-:]([\\w\\-:.]*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "<\\/\\s*x[-\\:][\\w\\-\\:\\.]*\\s*>",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<\\/\\s*x[-\\:][\\w\\-\\:\\.]*\\s*>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(.*Mac OS [89].*\\)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(.*Mac OS [89].*\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\(.*Win(?:dows[ -])NT.*\\)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\(.*Win(?:dows[ -])NT.*\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<\\/\\s*x[\\-\\:]slot[^>]*>", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<\\/\\s*x[\\-\\:]slot[^>]*>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(.*680[x0]0.*\\)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(.*680[x0]0.*\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "permissionId\\s*>[^<]+?\\x27", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "permissionId\\s*>[^<]+?\\x27", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ">\\s*ERROR:\\s+(.+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ">\\s*ERROR:\\s+(.+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, ">\\s*WARN:\\s+(.+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, ">\\s*WARN:\\s+(.+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\{\\{<\\s*tab\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/tab\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\{\\{<\\s*tab\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/tab\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\{\\{<\\s*collapsible\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/collapsible\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\{\\{<\\s*collapsible\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/collapsible\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\{\\{<\\s*icon\\s+name=\"([^\"]+)\"\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\{\\{<\\s*icon\\s+name=\"([^\"]+)\"\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\{\\{<\\s*glossary-tooltip\\s+text=\"([^\"]*)\"\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\{\\{<\\s*glossary-tooltip\\s+text=\"([^\"]*)\"\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\{\\{<\\s*alert\\s+type=\"disclaimer\"\\s*/>\\}\\}",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\{\\{<\\s*alert\\s+type=\"disclaimer\"\\s*/>\\}\\}",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "<meta[\\s]*http-equiv[^>]*?content[\\s]*=[\\s]*[\"\\']?\\d+;[\\s]*URL[\\s]*=[\\s]*([^\"\\']*?)[\"\\']?>",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "<meta[\\s]*http-equiv[^>]*?content[\\s]*=[\\s]*[\"\\']?\\d+;[\\s]*URL[\\s]*=[\\s]*([^\"\\']*?)[\"\\']?>",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "#\\s*vim:\\s*(?<token>.+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "#\\s*vim:\\s*(?<token>.+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "score\\s*=\\s*(\\d+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "score\\s*=\\s*(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "ALTER TABLE .* ADD CONSTRAINT.*", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "ALTER TABLE .* ADD CONSTRAINT.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\$\\[\\s*\\+\\s*", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\$\\[\\s*\\+\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "charset\\s*=\\s*\"?([a-z0-9\\-\\.\\_]+)\"?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "charset\\s*=\\s*\"?([a-z0-9\\-\\.\\_]+)\"?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\{\\{<\\s*maintained-versions\\s*/?\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\{\\{<\\s*maintained-versions\\s*/?\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    " at \\S*Exporter\\S*.pm line \\d+.*\\n",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    " at \\S*Exporter\\S*.pm line \\d+.*\\n",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "oleObject\".*Target=.*.http.*.xlx\"",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "oleObject\".*Target=.*.http.*.xlx\"",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "oleObject\".*Target=.*.http.*.ppt\"",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "oleObject\".*Target=.*.http.*.ppt\"",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "oleObject\".*Target=.*.http.*.doc\"",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "oleObject\".*Target=.*.http.*.doc\"",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "data\\-snippet\\s*=\\s*\"([^\"]+)\"",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "data\\-snippet\\s*=\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "data\\-component\\s*=\\s*\"([^\"]+)\"",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "data\\-component\\s*=\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "data\\-ajax\\s*=\\s*\"([^\"]+)\"", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "data\\-ajax\\s*=\\s*\"([^\"]+)\"", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\{\\{<\\s*history\\s*>\\}\\}(.*?)\\{\\{<\\s*/history\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\{\\{<\\s*history\\s*>\\}\\}(.*?)\\{\\{<\\s*/history\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13909usize,
        id: "985789bf6be93a80",
        pattern: "width=\"[^\"]*\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/journey/gtg/transition_table.rb",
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
        index: 4303usize,
        id: "d05d2a00c98208a5",
        pattern: "<[\\s]*script",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 4340usize,
        id: "38cbc48d6d8081fc",
        pattern: "<\\s*x[-:]([\\w\\-:.]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Exceptions/Renderer/Mappers/BladeMapper.php",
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
        index: 4325usize,
        id: "d1de7aac78d03e03",
        pattern: "<\\/\\s*x[-\\:][\\w\\-\\:\\.]*\\s*>",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/ComponentTagCompiler.php",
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
        index: 6443usize,
        id: "a1d3ec6b2939d580",
        pattern: "\\(.*Mac OS [89].*\\)",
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
        index: 6470usize,
        id: "86d4f850c7d472d6",
        pattern: "\\(.*Win(?:dows[ -])NT.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4326usize,
        id: "d0726c6b3608d5be",
        pattern: "<\\/\\s*x[\\-\\:]slot[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/ComponentTagCompiler.php",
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
        index: 6412usize,
        id: "fa0af33e60fba3e8",
        pattern: "\\(.*680[x0]0.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 13636usize,
        id: "b73bbd949bd1e5b1",
        pattern: "permissionId\\s*>[^<]+?\\x27",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2016-2386/cve-2016-2386.rules",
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
        index: 4511usize,
        id: "40d5e56f98bcceee",
        pattern: ">\\s*ERROR:\\s+(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 4512usize,
        id: "77f2fa8b31998f08",
        pattern: ">\\s*WARN:\\s+(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 8522usize,
        id: "06f50dd9881ba5e9",
        pattern: "\\{\\{<\\s*tab\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/tab\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8517usize,
        id: "7a6fb7d1a56af427",
        pattern: "\\{\\{<\\s*collapsible\\s+title=\"([^\"]+)\"\\s*>\\}\\}(.*?)\\{\\{<\\s*/collapsible\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8520usize,
        id: "bdf88f5f26ad5436",
        pattern: "\\{\\{<\\s*icon\\s+name=\"([^\"]+)\"\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8518usize,
        id: "85ed540578948200",
        pattern: "\\{\\{<\\s*glossary-tooltip\\s+text=\"([^\"]*)\"\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8516usize,
        id: "64e6a5725fb3e506",
        pattern: "\\{\\{<\\s*alert\\s+type=\"disclaimer\"\\s*/>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 4423usize,
        id: "2daabdb682304b35",
        pattern: "<meta[\\s]*http-equiv[^>]*?content[\\s]*=[\\s]*[\"\\']?\\d+;[\\s]*URL[\\s]*=[\\s]*([^\"\\']*?)[\"\\']?>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 332usize,
        id: "475bdf3a9c54088e",
        pattern: "#\\s*vim:\\s*(?<token>.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/magic_comment.rb",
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
        index: 13720usize,
        id: "7993b3f83ea4f8da",
        pattern: "score\\s*=\\s*(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/xmfa.pm",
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
        index: 4587usize,
        id: "0af6e1f44b481861",
        pattern: "ALTER TABLE .* ADD CONSTRAINT.*",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/Migration/AddColumnRule.php",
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
        index: 6299usize,
        id: "1151fc9da48b27dd",
        pattern: "\\$\\[\\s*\\+\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 6780usize,
        id: "0fcaf0c054664953",
        pattern: "\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 13144usize,
        id: "860ba6e42b371188",
        pattern: "charset\\s*=\\s*\"?([a-z0-9\\-\\.\\_]+)\"?",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 8521usize,
        id: "d26ec6891bad9130",
        pattern: "\\{\\{<\\s*maintained-versions\\s*/?\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 220usize,
        id: "15f9b396d339897d",
        pattern: " at \\S*Exporter\\S*.pm line \\d+.*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Exporter/Heavy.pm",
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
        index: 13598usize,
        id: "1bee6914537a003e",
        pattern: "oleObject\".*Target=.*.http.*.xlx\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_Suspicious_OLE_target.yar",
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
        index: 13597usize,
        id: "8cd3f55b3c07b4ae",
        pattern: "oleObject\".*Target=.*.http.*.ppt\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_Suspicious_OLE_target.yar",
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
        index: 13596usize,
        id: "f7f174bb4337deb0",
        pattern: "oleObject\".*Target=.*.http.*.doc\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_Suspicious_OLE_target.yar",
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
        index: 13190usize,
        id: "566d4f233186b59c",
        pattern: "data\\-snippet\\s*=\\s*\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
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
        index: 13188usize,
        id: "83c152ffddf3667a",
        pattern: "data\\-component\\s*=\\s*\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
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
        index: 13187usize,
        id: "a6f224e0b7061b43",
        pattern: "data\\-ajax\\s*=\\s*\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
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
        index: 8519usize,
        id: "8437475a6b5377b0",
        pattern: "\\{\\{<\\s*history\\s*>\\}\\}(.*?)\\{\\{<\\s*/history\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
    fn setup_rust_985789bf6be93a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_985789BF6BE93A80, GROUP_NAME, "count_rust_width_985789bf6be93a80")]
    #[bench::empty(args = (0usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_985789bf6be93a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_985789bf6be93a80)]
    fn rust_985789bf6be93a80(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_985789bf6be93a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_985789bf6be93a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_985789BF6BE93A80,
        GROUP_NAME,
        "count_rust_width_985789bf6be93a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_985789bf6be93a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_985789bf6be93a80)]
    fn reference_985789bf6be93a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_985789bf6be93a80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d05d2a00c98208a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D05D2A00C98208A5,
        GROUP_NAME,
        "count_rust_s_script_d05d2a00c98208a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d05d2a00c98208a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d05d2a00c98208a5)]
    fn rust_d05d2a00c98208a5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d05d2a00c98208a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d05d2a00c98208a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D05D2A00C98208A5,
        GROUP_NAME,
        "count_rust_s_script_d05d2a00c98208a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d05d2a00c98208a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d05d2a00c98208a5)]
    fn reference_d05d2a00c98208a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d05d2a00c98208a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38cbc48d6d8081fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38CBC48D6D8081FC,
        GROUP_NAME,
        "count_pcre_s_x_w_38cbc48d6d8081fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38cbc48d6d8081fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38cbc48d6d8081fc)]
    fn native_38cbc48d6d8081fc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38cbc48d6d8081fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38cbc48d6d8081fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_38CBC48D6D8081FC, GROUP_NAME, "count_rust_s_x_w_38cbc48d6d8081fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38cbc48d6d8081fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38cbc48d6d8081fc)]
    fn rust_38cbc48d6d8081fc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38cbc48d6d8081fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38cbc48d6d8081fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38CBC48D6D8081FC,
        GROUP_NAME,
        "count_rust_s_x_w_38cbc48d6d8081fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38cbc48d6d8081fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38cbc48d6d8081fc)]
    fn reference_38cbc48d6d8081fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38cbc48d6d8081fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1de7aac78d03e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1DE7AAC78D03E03,
        GROUP_NAME,
        "count_rust_s_x_w_s_d1de7aac78d03e03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1de7aac78d03e03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1de7aac78d03e03)]
    fn rust_d1de7aac78d03e03(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1de7aac78d03e03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1de7aac78d03e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1DE7AAC78D03E03,
        GROUP_NAME,
        "count_rust_s_x_w_s_d1de7aac78d03e03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1de7aac78d03e03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1de7aac78d03e03)]
    fn reference_d1de7aac78d03e03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1de7aac78d03e03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1d3ec6b2939d580(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1D3EC6B2939D580,
        GROUP_NAME,
        "count_rust_mac_os_89_a1d3ec6b2939d580"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1d3ec6b2939d580)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1d3ec6b2939d580)]
    fn rust_a1d3ec6b2939d580(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1d3ec6b2939d580"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1d3ec6b2939d580(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1D3EC6B2939D580,
        GROUP_NAME,
        "count_rust_mac_os_89_a1d3ec6b2939d580"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1d3ec6b2939d580)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1d3ec6b2939d580)]
    fn reference_a1d3ec6b2939d580(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1d3ec6b2939d580"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86d4f850c7d472d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86D4F850C7D472D6,
        GROUP_NAME,
        "count_rust_win_dows_nt_86d4f850c7d472d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86d4f850c7d472d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86d4f850c7d472d6)]
    fn rust_86d4f850c7d472d6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86d4f850c7d472d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86d4f850c7d472d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86D4F850C7D472D6,
        GROUP_NAME,
        "count_rust_win_dows_nt_86d4f850c7d472d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86d4f850c7d472d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86d4f850c7d472d6)]
    fn reference_86d4f850c7d472d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86d4f850c7d472d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0726c6b3608d5be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0726C6B3608D5BE,
        GROUP_NAME,
        "count_rust_s_x_slot_d0726c6b3608d5be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0726c6b3608d5be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0726c6b3608d5be)]
    fn rust_d0726c6b3608d5be(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0726c6b3608d5be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0726c6b3608d5be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0726C6B3608D5BE,
        GROUP_NAME,
        "count_rust_s_x_slot_d0726c6b3608d5be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0726c6b3608d5be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0726c6b3608d5be)]
    fn reference_d0726c6b3608d5be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0726c6b3608d5be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa0af33e60fba3e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA0AF33E60FBA3E8,
        GROUP_NAME,
        "count_rust_680_x0_0_fa0af33e60fba3e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa0af33e60fba3e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa0af33e60fba3e8)]
    fn rust_fa0af33e60fba3e8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa0af33e60fba3e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa0af33e60fba3e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA0AF33E60FBA3E8,
        GROUP_NAME,
        "count_rust_680_x0_0_fa0af33e60fba3e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa0af33e60fba3e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa0af33e60fba3e8)]
    fn reference_fa0af33e60fba3e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa0af33e60fba3e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b73bbd949bd1e5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B73BBD949BD1E5B1,
        GROUP_NAME,
        "count_rust_permissionid_s_x27_b73bbd949bd1e5b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b73bbd949bd1e5b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b73bbd949bd1e5b1)]
    fn rust_b73bbd949bd1e5b1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b73bbd949bd1e5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b73bbd949bd1e5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B73BBD949BD1E5B1,
        GROUP_NAME,
        "count_rust_permissionid_s_x27_b73bbd949bd1e5b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b73bbd949bd1e5b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b73bbd949bd1e5b1)]
    fn reference_b73bbd949bd1e5b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b73bbd949bd1e5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40d5e56f98bcceee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40D5E56F98BCCEEE,
        GROUP_NAME,
        "count_pcre_s_error_s_40d5e56f98bcceee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::space_run(args = (8usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::alternating(args = (10usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40d5e56f98bcceee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40d5e56f98bcceee)]
    fn native_40d5e56f98bcceee(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40d5e56f98bcceee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40d5e56f98bcceee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40D5E56F98BCCEEE,
        GROUP_NAME,
        "count_rust_s_error_s_40d5e56f98bcceee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40d5e56f98bcceee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40d5e56f98bcceee)]
    fn rust_40d5e56f98bcceee(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40d5e56f98bcceee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40d5e56f98bcceee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40D5E56F98BCCEEE,
        GROUP_NAME,
        "count_rust_s_error_s_40d5e56f98bcceee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40d5e56f98bcceee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40d5e56f98bcceee)]
    fn reference_40d5e56f98bcceee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40d5e56f98bcceee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77f2fa8b31998f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77F2FA8B31998F08,
        GROUP_NAME,
        "count_pcre_s_warn_s_77f2fa8b31998f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77f2fa8b31998f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77f2fa8b31998f08)]
    fn native_77f2fa8b31998f08(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77f2fa8b31998f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77f2fa8b31998f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77F2FA8B31998F08,
        GROUP_NAME,
        "count_rust_s_warn_s_77f2fa8b31998f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77f2fa8b31998f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77f2fa8b31998f08)]
    fn rust_77f2fa8b31998f08(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77f2fa8b31998f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77f2fa8b31998f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77F2FA8B31998F08,
        GROUP_NAME,
        "count_rust_s_warn_s_77f2fa8b31998f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77f2fa8b31998f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77f2fa8b31998f08)]
    fn reference_77f2fa8b31998f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77f2fa8b31998f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06f50dd9881ba5e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06F50DD9881BA5E9,
        GROUP_NAME,
        "count_pcre_s_tab_s_title_06f50dd9881ba5e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06f50dd9881ba5e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06f50dd9881ba5e9)]
    fn native_06f50dd9881ba5e9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06f50dd9881ba5e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06f50dd9881ba5e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06F50DD9881BA5E9,
        GROUP_NAME,
        "count_rust_s_tab_s_title_06f50dd9881ba5e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06f50dd9881ba5e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06f50dd9881ba5e9)]
    fn rust_06f50dd9881ba5e9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06f50dd9881ba5e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06f50dd9881ba5e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06F50DD9881BA5E9,
        GROUP_NAME,
        "count_rust_s_tab_s_title_06f50dd9881ba5e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06f50dd9881ba5e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06f50dd9881ba5e9)]
    fn reference_06f50dd9881ba5e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06f50dd9881ba5e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a6fb7d1a56af427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A6FB7D1A56AF427,
        GROUP_NAME,
        "count_pcre_s_collapsible_s_title_7a6fb7d1a56af427"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a6fb7d1a56af427)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a6fb7d1a56af427)]
    fn native_7a6fb7d1a56af427(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a6fb7d1a56af427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a6fb7d1a56af427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A6FB7D1A56AF427,
        GROUP_NAME,
        "count_rust_s_collapsible_s_title_7a6fb7d1a56af427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a6fb7d1a56af427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a6fb7d1a56af427)]
    fn rust_7a6fb7d1a56af427(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a6fb7d1a56af427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a6fb7d1a56af427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A6FB7D1A56AF427,
        GROUP_NAME,
        "count_rust_s_collapsible_s_title_7a6fb7d1a56af427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a6fb7d1a56af427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a6fb7d1a56af427)]
    fn reference_7a6fb7d1a56af427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a6fb7d1a56af427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdf88f5f26ad5436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDF88F5F26AD5436,
        GROUP_NAME,
        "count_rust_s_icon_s_name_bdf88f5f26ad5436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdf88f5f26ad5436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdf88f5f26ad5436)]
    fn rust_bdf88f5f26ad5436(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdf88f5f26ad5436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdf88f5f26ad5436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDF88F5F26AD5436,
        GROUP_NAME,
        "count_rust_s_icon_s_name_bdf88f5f26ad5436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdf88f5f26ad5436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdf88f5f26ad5436)]
    fn reference_bdf88f5f26ad5436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdf88f5f26ad5436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85ed540578948200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85ED540578948200,
        GROUP_NAME,
        "count_rust_s_glossary_tooltip_s_85ed540578948200"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85ed540578948200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85ed540578948200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85ed540578948200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85ed540578948200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85ed540578948200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85ed540578948200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85ed540578948200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85ed540578948200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85ed540578948200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85ed540578948200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85ed540578948200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85ed540578948200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85ed540578948200)]
    fn rust_85ed540578948200(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85ed540578948200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85ed540578948200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85ED540578948200,
        GROUP_NAME,
        "count_rust_s_glossary_tooltip_s_85ed540578948200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85ed540578948200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85ed540578948200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85ed540578948200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85ed540578948200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85ed540578948200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85ed540578948200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85ed540578948200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85ed540578948200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85ed540578948200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85ed540578948200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85ed540578948200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85ed540578948200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85ed540578948200)]
    fn reference_85ed540578948200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85ed540578948200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64e6a5725fb3e506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64E6A5725FB3E506,
        GROUP_NAME,
        "count_rust_s_alert_s_type_64e6a5725fb3e506"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64e6a5725fb3e506)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64e6a5725fb3e506)]
    fn rust_64e6a5725fb3e506(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64e6a5725fb3e506"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64e6a5725fb3e506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64E6A5725FB3E506,
        GROUP_NAME,
        "count_rust_s_alert_s_type_64e6a5725fb3e506"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64e6a5725fb3e506)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64e6a5725fb3e506)]
    fn reference_64e6a5725fb3e506(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64e6a5725fb3e506"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2daabdb682304b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DAABDB682304B35,
        GROUP_NAME,
        "count_pcre_meta_s_http_equiv_2daabdb682304b35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2daabdb682304b35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2daabdb682304b35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2daabdb682304b35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2daabdb682304b35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2daabdb682304b35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2daabdb682304b35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2daabdb682304b35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2daabdb682304b35)]
    #[bench::space_run(args = (8usize), setup = setup_native_2daabdb682304b35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2daabdb682304b35)]
    #[bench::alternating(args = (10usize), setup = setup_native_2daabdb682304b35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2daabdb682304b35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2daabdb682304b35)]
    fn native_2daabdb682304b35(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2daabdb682304b35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2daabdb682304b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DAABDB682304B35,
        GROUP_NAME,
        "count_rust_meta_s_http_equiv_2daabdb682304b35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2daabdb682304b35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2daabdb682304b35)]
    fn rust_2daabdb682304b35(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2daabdb682304b35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2daabdb682304b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DAABDB682304B35,
        GROUP_NAME,
        "count_rust_meta_s_http_equiv_2daabdb682304b35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2daabdb682304b35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2daabdb682304b35)]
    fn reference_2daabdb682304b35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2daabdb682304b35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_475bdf3a9c54088e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_475BDF3A9C54088E,
        GROUP_NAME,
        "count_pcre_s_vim_s_token_475bdf3a9c54088e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::space_run(args = (8usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::alternating(args = (10usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_475bdf3a9c54088e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_475bdf3a9c54088e)]
    fn native_475bdf3a9c54088e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_475bdf3a9c54088e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_475bdf3a9c54088e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_475BDF3A9C54088E,
        GROUP_NAME,
        "count_rust_s_vim_s_token_475bdf3a9c54088e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_475bdf3a9c54088e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_475bdf3a9c54088e)]
    fn rust_475bdf3a9c54088e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_475bdf3a9c54088e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_475bdf3a9c54088e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_475BDF3A9C54088E,
        GROUP_NAME,
        "count_rust_s_vim_s_token_475bdf3a9c54088e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_475bdf3a9c54088e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_475bdf3a9c54088e)]
    fn reference_475bdf3a9c54088e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_475bdf3a9c54088e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7993b3f83ea4f8da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7993B3F83EA4F8DA,
        GROUP_NAME,
        "count_pcre_score_s_s_d_7993b3f83ea4f8da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::space_run(args = (8usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::alternating(args = (10usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7993b3f83ea4f8da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7993b3f83ea4f8da)]
    fn native_7993b3f83ea4f8da(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7993b3f83ea4f8da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7993b3f83ea4f8da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7993B3F83EA4F8DA,
        GROUP_NAME,
        "count_rust_score_s_s_d_7993b3f83ea4f8da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7993b3f83ea4f8da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7993b3f83ea4f8da)]
    fn rust_7993b3f83ea4f8da(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7993b3f83ea4f8da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7993b3f83ea4f8da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7993B3F83EA4F8DA,
        GROUP_NAME,
        "count_rust_score_s_s_d_7993b3f83ea4f8da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7993b3f83ea4f8da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7993b3f83ea4f8da)]
    fn reference_7993b3f83ea4f8da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7993b3f83ea4f8da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0af6e1f44b481861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AF6E1F44B481861,
        GROUP_NAME,
        "count_rust_alter_table_add_constraint_0af6e1f44b481861"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0af6e1f44b481861)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0af6e1f44b481861)]
    fn rust_0af6e1f44b481861(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0af6e1f44b481861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0af6e1f44b481861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AF6E1F44B481861,
        GROUP_NAME,
        "count_rust_alter_table_add_constraint_0af6e1f44b481861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0af6e1f44b481861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0af6e1f44b481861)]
    fn reference_0af6e1f44b481861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0af6e1f44b481861"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1151fc9da48b27dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1151FC9DA48B27DD, GROUP_NAME, "count_rust_s_s_1151fc9da48b27dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1151fc9da48b27dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1151fc9da48b27dd)]
    fn rust_1151fc9da48b27dd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1151fc9da48b27dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1151fc9da48b27dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1151FC9DA48B27DD,
        GROUP_NAME,
        "count_rust_s_s_1151fc9da48b27dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1151fc9da48b27dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1151fc9da48b27dd)]
    fn reference_1151fc9da48b27dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1151fc9da48b27dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fcaf0c054664953(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FCAF0C054664953,
        GROUP_NAME,
        "count_rust_version_s_s_0fcaf0c054664953"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fcaf0c054664953)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fcaf0c054664953)]
    fn rust_0fcaf0c054664953(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fcaf0c054664953"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fcaf0c054664953(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FCAF0C054664953,
        GROUP_NAME,
        "count_rust_version_s_s_0fcaf0c054664953"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fcaf0c054664953)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fcaf0c054664953)]
    fn reference_0fcaf0c054664953(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fcaf0c054664953"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_860ba6e42b371188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_860BA6E42B371188,
        GROUP_NAME,
        "count_rust_charset_s_s_a_860ba6e42b371188"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::space_run(args = (8usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::alternating(args = (10usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_860ba6e42b371188)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_860ba6e42b371188)]
    fn rust_860ba6e42b371188(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_860ba6e42b371188"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_860ba6e42b371188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_860BA6E42B371188,
        GROUP_NAME,
        "count_rust_charset_s_s_a_860ba6e42b371188"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_860ba6e42b371188)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_860ba6e42b371188)]
    fn reference_860ba6e42b371188(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_860ba6e42b371188"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d26ec6891bad9130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D26EC6891BAD9130,
        GROUP_NAME,
        "count_rust_s_maintained_versions_s_d26ec6891bad9130"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d26ec6891bad9130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d26ec6891bad9130)]
    fn rust_d26ec6891bad9130(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d26ec6891bad9130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d26ec6891bad9130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D26EC6891BAD9130,
        GROUP_NAME,
        "count_rust_s_maintained_versions_s_d26ec6891bad9130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d26ec6891bad9130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d26ec6891bad9130)]
    fn reference_d26ec6891bad9130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d26ec6891bad9130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15f9b396d339897d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15F9B396D339897D,
        GROUP_NAME,
        "count_rust_at_s_exporter_s_15f9b396d339897d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15f9b396d339897d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15f9b396d339897d)]
    fn rust_15f9b396d339897d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15f9b396d339897d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15f9b396d339897d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15F9B396D339897D,
        GROUP_NAME,
        "count_rust_at_s_exporter_s_15f9b396d339897d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15f9b396d339897d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15f9b396d339897d)]
    fn reference_15f9b396d339897d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15f9b396d339897d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bee6914537a003e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BEE6914537A003E,
        GROUP_NAME,
        "count_rust_oleobject_target_http_xlx_1bee6914537a003e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bee6914537a003e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bee6914537a003e)]
    fn rust_1bee6914537a003e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bee6914537a003e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bee6914537a003e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BEE6914537A003E,
        GROUP_NAME,
        "count_rust_oleobject_target_http_xlx_1bee6914537a003e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bee6914537a003e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bee6914537a003e)]
    fn reference_1bee6914537a003e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bee6914537a003e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cd3f55b3c07b4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CD3F55B3C07B4AE,
        GROUP_NAME,
        "count_rust_oleobject_target_http_ppt_8cd3f55b3c07b4ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cd3f55b3c07b4ae)]
    fn rust_8cd3f55b3c07b4ae(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cd3f55b3c07b4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cd3f55b3c07b4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CD3F55B3C07B4AE,
        GROUP_NAME,
        "count_rust_oleobject_target_http_ppt_8cd3f55b3c07b4ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cd3f55b3c07b4ae)]
    fn reference_8cd3f55b3c07b4ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cd3f55b3c07b4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7f174bb4337deb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7F174BB4337DEB0,
        GROUP_NAME,
        "count_rust_oleobject_target_http_doc_f7f174bb4337deb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7f174bb4337deb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7f174bb4337deb0)]
    fn rust_f7f174bb4337deb0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7f174bb4337deb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7f174bb4337deb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7F174BB4337DEB0,
        GROUP_NAME,
        "count_rust_oleobject_target_http_doc_f7f174bb4337deb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7f174bb4337deb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7f174bb4337deb0)]
    fn reference_f7f174bb4337deb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7f174bb4337deb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_566d4f233186b59c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_566D4F233186B59C,
        GROUP_NAME,
        "count_rust_data_snippet_s_s_566d4f233186b59c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_566d4f233186b59c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_566d4f233186b59c)]
    fn rust_566d4f233186b59c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_566d4f233186b59c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_566d4f233186b59c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_566D4F233186B59C,
        GROUP_NAME,
        "count_rust_data_snippet_s_s_566d4f233186b59c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_566d4f233186b59c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_566d4f233186b59c)]
    fn reference_566d4f233186b59c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_566d4f233186b59c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83c152ffddf3667a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83C152FFDDF3667A,
        GROUP_NAME,
        "count_rust_data_component_s_s_83c152ffddf3667a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83c152ffddf3667a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83c152ffddf3667a)]
    fn rust_83c152ffddf3667a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83c152ffddf3667a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83c152ffddf3667a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83C152FFDDF3667A,
        GROUP_NAME,
        "count_rust_data_component_s_s_83c152ffddf3667a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83c152ffddf3667a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83c152ffddf3667a)]
    fn reference_83c152ffddf3667a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83c152ffddf3667a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6f224e0b7061b43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6F224E0B7061B43,
        GROUP_NAME,
        "count_rust_data_ajax_s_s_a6f224e0b7061b43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6f224e0b7061b43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6f224e0b7061b43)]
    fn rust_a6f224e0b7061b43(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6f224e0b7061b43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6f224e0b7061b43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6F224E0B7061B43,
        GROUP_NAME,
        "count_rust_data_ajax_s_s_a6f224e0b7061b43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6f224e0b7061b43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6f224e0b7061b43)]
    fn reference_a6f224e0b7061b43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6f224e0b7061b43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8437475a6b5377b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8437475A6B5377B0,
        GROUP_NAME,
        "count_rust_s_history_s_s_8437475a6b5377b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8437475a6b5377b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8437475a6b5377b0)]
    fn rust_8437475a6b5377b0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8437475a6b5377b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8437475a6b5377b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8437475A6B5377B0,
        GROUP_NAME,
        "count_rust_s_history_s_s_8437475a6b5377b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8437475a6b5377b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8437475a6b5377b0)]
    fn reference_8437475a6b5377b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8437475a6b5377b0"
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
                criterion::BenchmarkId::new(RUST_985789BF6BE93A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_985789bf6be93a80(regime);
                    bencher.iter(|| rust_985789bf6be93a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_985789BF6BE93A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_985789bf6be93a80(regime);
                    bencher.iter(|| reference_985789bf6be93a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D05D2A00C98208A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d05d2a00c98208a5(regime);
                    bencher.iter(|| rust_d05d2a00c98208a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D05D2A00C98208A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d05d2a00c98208a5(regime);
                    bencher.iter(|| reference_d05d2a00c98208a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38CBC48D6D8081FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38cbc48d6d8081fc(regime);
                    bencher.iter(|| native_38cbc48d6d8081fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38CBC48D6D8081FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38cbc48d6d8081fc(regime);
                    bencher.iter(|| rust_38cbc48d6d8081fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38CBC48D6D8081FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38cbc48d6d8081fc(regime);
                    bencher.iter(|| reference_38cbc48d6d8081fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1DE7AAC78D03E03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1de7aac78d03e03(regime);
                    bencher.iter(|| rust_d1de7aac78d03e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1DE7AAC78D03E03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1de7aac78d03e03(regime);
                    bencher.iter(|| reference_d1de7aac78d03e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1D3EC6B2939D580.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1d3ec6b2939d580(regime);
                    bencher.iter(|| rust_a1d3ec6b2939d580(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1D3EC6B2939D580.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1d3ec6b2939d580(regime);
                    bencher.iter(|| reference_a1d3ec6b2939d580(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86D4F850C7D472D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86d4f850c7d472d6(regime);
                    bencher.iter(|| rust_86d4f850c7d472d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86D4F850C7D472D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86d4f850c7d472d6(regime);
                    bencher.iter(|| reference_86d4f850c7d472d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0726C6B3608D5BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0726c6b3608d5be(regime);
                    bencher.iter(|| rust_d0726c6b3608d5be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0726C6B3608D5BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0726c6b3608d5be(regime);
                    bencher.iter(|| reference_d0726c6b3608d5be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA0AF33E60FBA3E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa0af33e60fba3e8(regime);
                    bencher.iter(|| rust_fa0af33e60fba3e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA0AF33E60FBA3E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa0af33e60fba3e8(regime);
                    bencher.iter(|| reference_fa0af33e60fba3e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B73BBD949BD1E5B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b73bbd949bd1e5b1(regime);
                    bencher.iter(|| rust_b73bbd949bd1e5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B73BBD949BD1E5B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b73bbd949bd1e5b1(regime);
                    bencher.iter(|| reference_b73bbd949bd1e5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40D5E56F98BCCEEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40d5e56f98bcceee(regime);
                    bencher.iter(|| native_40d5e56f98bcceee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40D5E56F98BCCEEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40d5e56f98bcceee(regime);
                    bencher.iter(|| rust_40d5e56f98bcceee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40D5E56F98BCCEEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40d5e56f98bcceee(regime);
                    bencher.iter(|| reference_40d5e56f98bcceee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77F2FA8B31998F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77f2fa8b31998f08(regime);
                    bencher.iter(|| native_77f2fa8b31998f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77F2FA8B31998F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77f2fa8b31998f08(regime);
                    bencher.iter(|| rust_77f2fa8b31998f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77F2FA8B31998F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77f2fa8b31998f08(regime);
                    bencher.iter(|| reference_77f2fa8b31998f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06F50DD9881BA5E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06f50dd9881ba5e9(regime);
                    bencher.iter(|| native_06f50dd9881ba5e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06F50DD9881BA5E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06f50dd9881ba5e9(regime);
                    bencher.iter(|| rust_06f50dd9881ba5e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06F50DD9881BA5E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06f50dd9881ba5e9(regime);
                    bencher.iter(|| reference_06f50dd9881ba5e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A6FB7D1A56AF427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a6fb7d1a56af427(regime);
                    bencher.iter(|| native_7a6fb7d1a56af427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A6FB7D1A56AF427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a6fb7d1a56af427(regime);
                    bencher.iter(|| rust_7a6fb7d1a56af427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A6FB7D1A56AF427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a6fb7d1a56af427(regime);
                    bencher.iter(|| reference_7a6fb7d1a56af427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDF88F5F26AD5436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdf88f5f26ad5436(regime);
                    bencher.iter(|| rust_bdf88f5f26ad5436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDF88F5F26AD5436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdf88f5f26ad5436(regime);
                    bencher.iter(|| reference_bdf88f5f26ad5436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85ED540578948200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85ed540578948200(regime);
                    bencher.iter(|| rust_85ed540578948200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85ED540578948200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85ed540578948200(regime);
                    bencher.iter(|| reference_85ed540578948200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64E6A5725FB3E506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64e6a5725fb3e506(regime);
                    bencher.iter(|| rust_64e6a5725fb3e506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64E6A5725FB3E506.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64e6a5725fb3e506(regime);
                    bencher.iter(|| reference_64e6a5725fb3e506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DAABDB682304B35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2daabdb682304b35(regime);
                    bencher.iter(|| native_2daabdb682304b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DAABDB682304B35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2daabdb682304b35(regime);
                    bencher.iter(|| rust_2daabdb682304b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DAABDB682304B35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2daabdb682304b35(regime);
                    bencher.iter(|| reference_2daabdb682304b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_475BDF3A9C54088E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_475bdf3a9c54088e(regime);
                    bencher.iter(|| native_475bdf3a9c54088e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_475BDF3A9C54088E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_475bdf3a9c54088e(regime);
                    bencher.iter(|| rust_475bdf3a9c54088e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_475BDF3A9C54088E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_475bdf3a9c54088e(regime);
                    bencher.iter(|| reference_475bdf3a9c54088e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7993B3F83EA4F8DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7993b3f83ea4f8da(regime);
                    bencher.iter(|| native_7993b3f83ea4f8da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7993B3F83EA4F8DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7993b3f83ea4f8da(regime);
                    bencher.iter(|| rust_7993b3f83ea4f8da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7993B3F83EA4F8DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7993b3f83ea4f8da(regime);
                    bencher.iter(|| reference_7993b3f83ea4f8da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AF6E1F44B481861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0af6e1f44b481861(regime);
                    bencher.iter(|| rust_0af6e1f44b481861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AF6E1F44B481861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0af6e1f44b481861(regime);
                    bencher.iter(|| reference_0af6e1f44b481861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1151FC9DA48B27DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1151fc9da48b27dd(regime);
                    bencher.iter(|| rust_1151fc9da48b27dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1151FC9DA48B27DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1151fc9da48b27dd(regime);
                    bencher.iter(|| reference_1151fc9da48b27dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FCAF0C054664953.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fcaf0c054664953(regime);
                    bencher.iter(|| rust_0fcaf0c054664953(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FCAF0C054664953.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fcaf0c054664953(regime);
                    bencher.iter(|| reference_0fcaf0c054664953(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_860BA6E42B371188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_860ba6e42b371188(regime);
                    bencher.iter(|| rust_860ba6e42b371188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_860BA6E42B371188.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_860ba6e42b371188(regime);
                    bencher.iter(|| reference_860ba6e42b371188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D26EC6891BAD9130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d26ec6891bad9130(regime);
                    bencher.iter(|| rust_d26ec6891bad9130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D26EC6891BAD9130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d26ec6891bad9130(regime);
                    bencher.iter(|| reference_d26ec6891bad9130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15F9B396D339897D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15f9b396d339897d(regime);
                    bencher.iter(|| rust_15f9b396d339897d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15F9B396D339897D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15f9b396d339897d(regime);
                    bencher.iter(|| reference_15f9b396d339897d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BEE6914537A003E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bee6914537a003e(regime);
                    bencher.iter(|| rust_1bee6914537a003e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BEE6914537A003E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bee6914537a003e(regime);
                    bencher.iter(|| reference_1bee6914537a003e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CD3F55B3C07B4AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cd3f55b3c07b4ae(regime);
                    bencher.iter(|| rust_8cd3f55b3c07b4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CD3F55B3C07B4AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cd3f55b3c07b4ae(regime);
                    bencher.iter(|| reference_8cd3f55b3c07b4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7F174BB4337DEB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7f174bb4337deb0(regime);
                    bencher.iter(|| rust_f7f174bb4337deb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7F174BB4337DEB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7f174bb4337deb0(regime);
                    bencher.iter(|| reference_f7f174bb4337deb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_566D4F233186B59C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_566d4f233186b59c(regime);
                    bencher.iter(|| rust_566d4f233186b59c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_566D4F233186B59C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_566d4f233186b59c(regime);
                    bencher.iter(|| reference_566d4f233186b59c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83C152FFDDF3667A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83c152ffddf3667a(regime);
                    bencher.iter(|| rust_83c152ffddf3667a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83C152FFDDF3667A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83c152ffddf3667a(regime);
                    bencher.iter(|| reference_83c152ffddf3667a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6F224E0B7061B43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6f224e0b7061b43(regime);
                    bencher.iter(|| rust_a6f224e0b7061b43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6F224E0B7061B43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6f224e0b7061b43(regime);
                    bencher.iter(|| reference_a6f224e0b7061b43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8437475A6B5377B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8437475a6b5377b0(regime);
                    bencher.iter(|| rust_8437475a6b5377b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8437475A6B5377B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8437475a6b5377b0(regime);
                    bencher.iter(|| reference_8437475a6b5377b0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_985789BF6BE93A80 , REFERENCE_985789BF6BE93A80 , RUST_D05D2A00C98208A5 , REFERENCE_D05D2A00C98208A5 , NATIVE_38CBC48D6D8081FC , RUST_38CBC48D6D8081FC , REFERENCE_38CBC48D6D8081FC , RUST_D1DE7AAC78D03E03 , REFERENCE_D1DE7AAC78D03E03 , RUST_A1D3EC6B2939D580 , REFERENCE_A1D3EC6B2939D580 , RUST_86D4F850C7D472D6 , REFERENCE_86D4F850C7D472D6 , RUST_D0726C6B3608D5BE , REFERENCE_D0726C6B3608D5BE , RUST_FA0AF33E60FBA3E8 , REFERENCE_FA0AF33E60FBA3E8 , RUST_B73BBD949BD1E5B1 , REFERENCE_B73BBD949BD1E5B1 , NATIVE_40D5E56F98BCCEEE , RUST_40D5E56F98BCCEEE , REFERENCE_40D5E56F98BCCEEE , NATIVE_77F2FA8B31998F08 , RUST_77F2FA8B31998F08 , REFERENCE_77F2FA8B31998F08 , NATIVE_06F50DD9881BA5E9 , RUST_06F50DD9881BA5E9 , REFERENCE_06F50DD9881BA5E9 , NATIVE_7A6FB7D1A56AF427 , RUST_7A6FB7D1A56AF427 , REFERENCE_7A6FB7D1A56AF427 , RUST_BDF88F5F26AD5436 , REFERENCE_BDF88F5F26AD5436 , RUST_85ED540578948200 , REFERENCE_85ED540578948200 , RUST_64E6A5725FB3E506 , REFERENCE_64E6A5725FB3E506 , NATIVE_2DAABDB682304B35 , RUST_2DAABDB682304B35 , REFERENCE_2DAABDB682304B35 , NATIVE_475BDF3A9C54088E , RUST_475BDF3A9C54088E , REFERENCE_475BDF3A9C54088E , NATIVE_7993B3F83EA4F8DA , RUST_7993B3F83EA4F8DA , REFERENCE_7993B3F83EA4F8DA , RUST_0AF6E1F44B481861 , REFERENCE_0AF6E1F44B481861 , RUST_1151FC9DA48B27DD , REFERENCE_1151FC9DA48B27DD , RUST_0FCAF0C054664953 , REFERENCE_0FCAF0C054664953 , RUST_860BA6E42B371188 , REFERENCE_860BA6E42B371188 , RUST_D26EC6891BAD9130 , REFERENCE_D26EC6891BAD9130 , RUST_15F9B396D339897D , REFERENCE_15F9B396D339897D , RUST_1BEE6914537A003E , REFERENCE_1BEE6914537A003E , RUST_8CD3F55B3C07B4AE , REFERENCE_8CD3F55B3C07B4AE , RUST_F7F174BB4337DEB0 , REFERENCE_F7F174BB4337DEB0 , RUST_566D4F233186B59C , REFERENCE_566D4F233186B59C , RUST_83C152FFDDF3667A , REFERENCE_83C152FFDDF3667A , RUST_A6F224E0B7061B43 , REFERENCE_A6F224E0B7061B43 , RUST_8437475A6B5377B0 , REFERENCE_8437475A6B5377B0] , } , } ,);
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
