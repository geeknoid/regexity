//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_021";
regexity::regex!(
    Native0,
    "raw.githubusercontent.com/.*/.*/(main|master|HEAD)/",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "raw.githubusercontent.com/.*/.*/(main|master|HEAD)/",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)%(?:quote|bquote|superq|nrbquote|nrquote|nrstr|str)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?i)%(?:quote|bquote|superq|nrbquote|nrquote|nrstr|str)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "https://(?:[\\w-]+\\.bolt\\.host|bolt\\.new/~/[\\w-]+)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "https://(?:[\\w-]+\\.bolt\\.host|bolt\\.new/~/[\\w-]+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "https://(?:[\\w-]+\\.hf\\.space|huggingface\\.co/(?:spaces|datasets)/[\\w.-]+/[\\w.-]+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "https://(?:[\\w-]+\\.hf\\.space|huggingface\\.co/(?:spaces|datasets)/[\\w.-]+/[\\w.-]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\(Mobile; (?:ZTE([^;]{1,200})|(OpenC)); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\(Mobile; (?:ZTE([^;]{1,200})|(OpenC)); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "@(?:\\.\\.|.*\\[\\*]|.*\\.\\*|.*\\[.*:.*]|.*\\[.*,.*])",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "@(?:\\.\\.|.*\\[\\*]|.*\\.\\*|.*\\[.*:.*]|.*\\[.*,.*])",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "@(?:\\.\\.|.*\\[.*:.*]|.*\\[.*,.*])",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "@(?:\\.\\.|.*\\[.*:.*]|.*\\[.*,.*])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "Allow:(?: ,|[^\\r\\n]*(?:[^A-Za-z0-9,\\s\\-_]|,,))",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "Allow:(?: ,|[^\\r\\n]*(?:[^A-Za-z0-9,\\s\\-_]|,,))",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "LGE; (?:Media\\/|)([^;]{0,200});[^;]{0,200};[^;]{0,200};?\\); \"?LG NetCast(\\.TV|\\.Media|)-\\d+",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "LGE; (?:Media\\/|)([^;]{0,200});[^;]{0,200};[^;]{0,200};?\\); \"?LG NetCast(\\.TV|\\.Media|)-\\d+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\(Symbian(?:/3|); U; ([^;]{1,200});",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\(Symbian(?:/3|); U; ([^;]{1,200});",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "ArcGISRuntime-(?:Android|iOS)\\/\\d+\\.\\d+(?:\\.\\d+|) \\((Android|iOS) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "ArcGISRuntime-(?:Android|iOS)\\/\\d+\\.\\d+(?:\\.\\d+|) \\((Android|iOS) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "https://(?:twitter\\.com|x\\.com)/\\w{1,15}/status/(?<id>\\d{10,20})",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "https://(?:twitter\\.com|x\\.com)/\\w{1,15}/status/(?<id>\\d{10,20})",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\((?:Mobile|Tablet);.{1,200}Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\((?:Mobile|Tablet);.{1,200}Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/26.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/26.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/18.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/18.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/28.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/28.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/34.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/34.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/18.1 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/18.1 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/32.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/32.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/30.0 Firefox/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\((?:Mobile|Tablet);.{1,200}Gecko/30.0 Firefox/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " (?:0|YY_NULL|YY_NULLPTR) \\s", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " (?:0|YY_NULL|YY_NULLPTR) \\s", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "♨.+\\n.+♨|♨.+\\r.+♨", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "♨.+\\n.+♨|♨.+\\r.+♨", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "☝.+\\n.+☝|☝.+\\r.+☝", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "☝.+\\n.+☝|☝.+\\r.+☝", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?:Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)]|WPDesktop;) ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)([^;\\)]+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?:Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)]|WPDesktop;) ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)([^;\\)]+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?:asus.{0,200}?ASUS|Asus|ASUS|asus)[\\- ;]*((?:Transformer (?:Pad|Prime) |Transformer |Padfone |Nexus[ _]|)[A-Za-z0-9]+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?:asus.{0,200}?ASUS|Asus|ASUS|asus)[\\- ;]*((?:Transformer (?:Pad|Prime) |Transformer |Padfone |Nexus[ _]|)[A-Za-z0-9]+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?:closes?|fix(?:es)?)\\s+(?:https:\\/\\/github\\.com\\/phpstan\\/phpstan\\/issues\\/|phpstan\\/phpstan#)(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?:closes?|fix(?:es)?)\\s+(?:https:\\/\\/github\\.com\\/phpstan\\/phpstan\\/issues\\/|phpstan\\/phpstan#)(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?:\\d{1,2}|100)%", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:\\d{1,2}|100)%", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(?:_|(\\/))([a-z\\d]*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(?:_|(\\/))([a-z\\d]*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:\\[|\\s)([0-9]{4})(?:\\]|\\s)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:\\[|\\s)([0-9]{4})(?:\\]|\\s)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?:not |)\\S+ (\\d+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?:not |)\\S+ (\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:nextval|lastval)\\((`.*`\\.(`.*`))\\)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:nextval|lastval)\\((`.*`\\.(`.*`))\\)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:client|server)-([1-9]|[1-9][0-9]|100)\\..+\\.yml",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:client|server)-([1-9]|[1-9][0-9]|100)\\..+\\.yml",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13684usize,
        id: "2212d75ebc40643d",
        pattern: "raw.githubusercontent.com/.*/.*/(main|master|HEAD)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 1426usize,
        id: "31595041dfb701c7",
        pattern: "(?i)%(?:quote|bquote|superq|nrbquote|nrquote|nrstr|str)",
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
        index: 13373usize,
        id: "72a923e39e65acec",
        pattern: "https://(?:[\\w-]+\\.bolt\\.host|bolt\\.new/~/[\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bolt_tag.rb",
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
        index: 13374usize,
        id: "f9a3f5692602638e",
        pattern: "https://(?:[\\w-]+\\.hf\\.space|huggingface\\.co/(?:spaces|datasets)/[\\w.-]+/[\\w.-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/huggingface_tag.rb",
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
        index: 6509usize,
        id: "15eec2c5754bc15a",
        pattern: "\\(Mobile; (?:ZTE([^;]{1,200})|(OpenC)); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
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
        index: 4522usize,
        id: "2e1756043ad69abf",
        pattern: "@(?:\\.\\.|.*\\[\\*]|.*\\.\\*|.*\\[.*:.*]|.*\\[.*,.*])",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 4521usize,
        id: "6a69a549c5a7b6d5",
        pattern: "@(?:\\.\\.|.*\\[.*:.*]|.*\\[.*,.*])",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 4601usize,
        id: "81b191cb2f486e97",
        pattern: "Allow:(?: ,|[^\\r\\n]*(?:[^A-Za-z0-9,\\s\\-_]|,,))",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2017-9798/CVE-2017-9798.rules",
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
        index: 4928usize,
        id: "c6b29c0674af3ace",
        pattern: "LGE; (?:Media\\/|)([^;]{0,200});[^;]{0,200};[^;]{0,200};?\\); \"?LG NetCast(\\.TV|\\.Media|)-\\d+",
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
        index: 6515usize,
        id: "f5eb626b8a58de1d",
        pattern: "\\(Symbian(?:/3|); U; ([^;]{1,200});",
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
        index: 4632usize,
        id: "2da4beab07de0c7f",
        pattern: "ArcGISRuntime-(?:Android|iOS)\\/\\d+\\.\\d+(?:\\.\\d+|) \\((Android|iOS) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13377usize,
        id: "f243e03ea6a5e8b4",
        pattern: "https://(?:twitter\\.com|x\\.com)/\\w{1,15}/status/(?<id>\\d{10,20})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/tweet_tag.rb",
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
        index: 6375usize,
        id: "cc6d389f182767f1",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Firefox/\\d+\\.\\d+",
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
        index: 6378usize,
        id: "2cd00ad25a3dfc5d",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/26.0 Firefox/\\d+\\.\\d+",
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
        index: 6376usize,
        id: "42417549c3358736",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/18.0 Firefox/\\d+\\.\\d+",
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
        index: 6379usize,
        id: "75215f6a72ecb287",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/28.0 Firefox/\\d+\\.\\d+",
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
        index: 6382usize,
        id: "8fc2072894ff32c0",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/34.0 Firefox/\\d+\\.\\d+",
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
        index: 6377usize,
        id: "df97f537b1a13667",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/18.1 Firefox/\\d+\\.\\d+",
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
        index: 6381usize,
        id: "eca5503a94dec70a",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/32.0 Firefox/\\d+\\.\\d+",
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
        index: 6380usize,
        id: "f3805f2da67d0234",
        pattern: "\\((?:Mobile|Tablet);.{1,200}Gecko/30.0 Firefox/\\d+\\.\\d+",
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
        index: 108usize,
        id: "aa9561bbf4d75342",
        pattern: " (?:0|YY_NULL|YY_NULLPTR) \\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 13993usize,
        id: "92ab2ba42dda3c9b",
        pattern: "♨.+\\n.+♨|♨.+\\r.+♨",
        engine: "Oniguruma",
        url: "https://github.com/simnalamburt/rust-pragmatic-segmenter/blob/2cb44568026a143895c3c8fca2aabfb46ee8c64c/src/list_item_replacer.rs#L95",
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
        index: 13992usize,
        id: "9ac65a86d309604b",
        pattern: "☝.+\\n.+☝|☝.+\\r.+☝",
        engine: "Oniguruma",
        url: "https://github.com/simnalamburt/rust-pragmatic-segmenter/blob/2cb44568026a143895c3c8fca2aabfb46ee8c64c/src/list_item_replacer.rs#L115",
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
        index: 925usize,
        id: "5bc3e99c120102d1",
        pattern: "(?:Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)]|WPDesktop;) ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)([^;\\)]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1083usize,
        id: "df326803020574c9",
        pattern: "(?:asus.{0,200}?ASUS|Asus|ASUS|asus)[\\- ;]*((?:Transformer (?:Pad|Prime) |Transformer |Padfone |Nexus[ _]|)[A-Za-z0-9]+)",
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
        index: 1088usize,
        id: "1c57d491fc81f04a",
        pattern: "(?:closes?|fix(?:es)?)\\s+(?:https:\\/\\/github\\.com\\/phpstan\\/phpstan\\/issues\\/|phpstan\\/phpstan#)(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/changelog-generator/run.php",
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
        index: 1005usize,
        id: "e90a4b1471519d9a",
        pattern: "(?:\\d{1,2}|100)%",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
        index: 1080usize,
        id: "54806fdded8cdb7f",
        pattern: "(?:_|(\\/))([a-z\\d]*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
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
        index: 993usize,
        id: "5915339375561ce0",
        pattern: "(?:\\[|\\s)([0-9]{4})(?:\\]|\\s)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Db/Adapter/Pdo/Mysql.php",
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
        index: 1108usize,
        id: "b5912004579ee4b0",
        pattern: "(?:not |)\\S+ (\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/jenkins/tap-to-junit-xml",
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
        index: 1107usize,
        id: "6722327a8dc5b17f",
        pattern: "(?:nextval|lastval)\\((`.*`\\.(`.*`))\\)",
        engine: "PCRE2",
        url: "https://github.com/mydumper/mydumper/blob/00222bc06d6e4002fd74eacadc93ec23356ae0b6/src/common.c",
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
        index: 1087usize,
        id: "bdd300c5c359247f",
        pattern: "(?:client|server)-([1-9]|[1-9][0-9]|100)\\..+\\.yml",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/i18n/backend/discourse_i18n.rb",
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
    fn setup_native_2212d75ebc40643d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2212D75EBC40643D,
        GROUP_NAME,
        "count_pcre_raw_githubusercontent_com_ma_2212d75ebc40643d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2212d75ebc40643d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2212d75ebc40643d)]
    fn native_2212d75ebc40643d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2212d75ebc40643d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2212d75ebc40643d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2212D75EBC40643D,
        GROUP_NAME,
        "count_rust_raw_githubusercontent_com_ma_2212d75ebc40643d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2212d75ebc40643d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2212d75ebc40643d)]
    fn rust_2212d75ebc40643d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2212d75ebc40643d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2212d75ebc40643d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2212D75EBC40643D,
        GROUP_NAME,
        "count_rust_raw_githubusercontent_com_ma_2212d75ebc40643d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2212d75ebc40643d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2212d75ebc40643d)]
    fn reference_2212d75ebc40643d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2212d75ebc40643d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31595041dfb701c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31595041DFB701C7,
        GROUP_NAME,
        "count_rust_i_quote_bquote_superq_31595041dfb701c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31595041dfb701c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31595041dfb701c7)]
    fn rust_31595041dfb701c7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31595041dfb701c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31595041dfb701c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31595041DFB701C7,
        GROUP_NAME,
        "count_rust_i_quote_bquote_superq_31595041dfb701c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31595041dfb701c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31595041dfb701c7)]
    fn reference_31595041dfb701c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31595041dfb701c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72a923e39e65acec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72A923E39E65ACEC,
        GROUP_NAME,
        "count_rust_https_w_bolt_host_72a923e39e65acec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72a923e39e65acec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72a923e39e65acec)]
    fn rust_72a923e39e65acec(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72a923e39e65acec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72a923e39e65acec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72A923E39E65ACEC,
        GROUP_NAME,
        "count_rust_https_w_bolt_host_72a923e39e65acec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72a923e39e65acec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72a923e39e65acec)]
    fn reference_72a923e39e65acec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72a923e39e65acec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9a3f5692602638e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9A3F5692602638E,
        GROUP_NAME,
        "count_rust_https_w_hf_space_f9a3f5692602638e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9a3f5692602638e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9a3f5692602638e)]
    fn rust_f9a3f5692602638e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9a3f5692602638e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9a3f5692602638e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9A3F5692602638E,
        GROUP_NAME,
        "count_rust_https_w_hf_space_f9a3f5692602638e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9a3f5692602638e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9a3f5692602638e)]
    fn reference_f9a3f5692602638e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9a3f5692602638e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15eec2c5754bc15a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15EEC2C5754BC15A,
        GROUP_NAME,
        "count_pcre_mobile_zte_1_200_15eec2c5754bc15a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::space_run(args = (8usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::alternating(args = (10usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15eec2c5754bc15a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15eec2c5754bc15a)]
    fn native_15eec2c5754bc15a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15eec2c5754bc15a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15eec2c5754bc15a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15EEC2C5754BC15A,
        GROUP_NAME,
        "count_rust_mobile_zte_1_200_15eec2c5754bc15a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15eec2c5754bc15a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15eec2c5754bc15a)]
    fn rust_15eec2c5754bc15a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15eec2c5754bc15a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15eec2c5754bc15a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15EEC2C5754BC15A,
        GROUP_NAME,
        "count_rust_mobile_zte_1_200_15eec2c5754bc15a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15eec2c5754bc15a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15eec2c5754bc15a)]
    fn reference_15eec2c5754bc15a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15eec2c5754bc15a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e1756043ad69abf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E1756043AD69ABF,
        GROUP_NAME,
        "count_rust_pattern_2e1756043ad69abf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e1756043ad69abf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e1756043ad69abf)]
    fn rust_2e1756043ad69abf(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e1756043ad69abf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e1756043ad69abf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E1756043AD69ABF,
        GROUP_NAME,
        "count_rust_pattern_2e1756043ad69abf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e1756043ad69abf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e1756043ad69abf)]
    fn reference_2e1756043ad69abf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e1756043ad69abf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a69a549c5a7b6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A69A549C5A7B6D5,
        GROUP_NAME,
        "count_rust_pattern_6a69a549c5a7b6d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a69a549c5a7b6d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a69a549c5a7b6d5)]
    fn rust_6a69a549c5a7b6d5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a69a549c5a7b6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a69a549c5a7b6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A69A549C5A7B6D5,
        GROUP_NAME,
        "count_rust_pattern_6a69a549c5a7b6d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a69a549c5a7b6d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a69a549c5a7b6d5)]
    fn reference_6a69a549c5a7b6d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a69a549c5a7b6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81b191cb2f486e97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81B191CB2F486E97,
        GROUP_NAME,
        "count_rust_allow_r_n_a_81b191cb2f486e97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81b191cb2f486e97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81b191cb2f486e97)]
    fn rust_81b191cb2f486e97(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81b191cb2f486e97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81b191cb2f486e97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81B191CB2F486E97,
        GROUP_NAME,
        "count_rust_allow_r_n_a_81b191cb2f486e97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81b191cb2f486e97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81b191cb2f486e97)]
    fn reference_81b191cb2f486e97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81b191cb2f486e97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6b29c0674af3ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6B29C0674AF3ACE,
        GROUP_NAME,
        "count_pcre_lge_media_0_200_c6b29c0674af3ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6b29c0674af3ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6b29c0674af3ace)]
    fn native_c6b29c0674af3ace(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6b29c0674af3ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6b29c0674af3ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6B29C0674AF3ACE,
        GROUP_NAME,
        "count_rust_lge_media_0_200_c6b29c0674af3ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6b29c0674af3ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6b29c0674af3ace)]
    fn rust_c6b29c0674af3ace(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6b29c0674af3ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6b29c0674af3ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6B29C0674AF3ACE,
        GROUP_NAME,
        "count_rust_lge_media_0_200_c6b29c0674af3ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6b29c0674af3ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6b29c0674af3ace)]
    fn reference_c6b29c0674af3ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6b29c0674af3ace"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5eb626b8a58de1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5EB626B8A58DE1D,
        GROUP_NAME,
        "count_pcre_symbian_3_u_1_f5eb626b8a58de1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5eb626b8a58de1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5eb626b8a58de1d)]
    fn native_f5eb626b8a58de1d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5eb626b8a58de1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5eb626b8a58de1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5EB626B8A58DE1D,
        GROUP_NAME,
        "count_rust_symbian_3_u_1_f5eb626b8a58de1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5eb626b8a58de1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5eb626b8a58de1d)]
    fn rust_f5eb626b8a58de1d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5eb626b8a58de1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5eb626b8a58de1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5EB626B8A58DE1D,
        GROUP_NAME,
        "count_rust_symbian_3_u_1_f5eb626b8a58de1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5eb626b8a58de1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5eb626b8a58de1d)]
    fn reference_f5eb626b8a58de1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5eb626b8a58de1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2da4beab07de0c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DA4BEAB07DE0C7F,
        GROUP_NAME,
        "count_pcre_arcgisruntime_android_ios_d_2da4beab07de0c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2da4beab07de0c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2da4beab07de0c7f)]
    fn native_2da4beab07de0c7f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2da4beab07de0c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2da4beab07de0c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DA4BEAB07DE0C7F,
        GROUP_NAME,
        "count_rust_arcgisruntime_android_ios_d_2da4beab07de0c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2da4beab07de0c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2da4beab07de0c7f)]
    fn rust_2da4beab07de0c7f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2da4beab07de0c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2da4beab07de0c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DA4BEAB07DE0C7F,
        GROUP_NAME,
        "count_rust_arcgisruntime_android_ios_d_2da4beab07de0c7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2da4beab07de0c7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2da4beab07de0c7f)]
    fn reference_2da4beab07de0c7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2da4beab07de0c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f243e03ea6a5e8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F243E03EA6A5E8B4,
        GROUP_NAME,
        "count_pcre_https_twitter_com_x_f243e03ea6a5e8b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f243e03ea6a5e8b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f243e03ea6a5e8b4)]
    fn native_f243e03ea6a5e8b4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f243e03ea6a5e8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f243e03ea6a5e8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F243E03EA6A5E8B4,
        GROUP_NAME,
        "count_rust_https_twitter_com_x_f243e03ea6a5e8b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f243e03ea6a5e8b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f243e03ea6a5e8b4)]
    fn rust_f243e03ea6a5e8b4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f243e03ea6a5e8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f243e03ea6a5e8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F243E03EA6A5E8B4,
        GROUP_NAME,
        "count_rust_https_twitter_com_x_f243e03ea6a5e8b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f243e03ea6a5e8b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f243e03ea6a5e8b4)]
    fn reference_f243e03ea6a5e8b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f243e03ea6a5e8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc6d389f182767f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC6D389F182767F1,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_cc6d389f182767f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc6d389f182767f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc6d389f182767f1)]
    fn rust_cc6d389f182767f1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc6d389f182767f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc6d389f182767f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC6D389F182767F1,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_cc6d389f182767f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc6d389f182767f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc6d389f182767f1)]
    fn reference_cc6d389f182767f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc6d389f182767f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cd00ad25a3dfc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CD00AD25A3DFC5D,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_2cd00ad25a3dfc5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cd00ad25a3dfc5d)]
    fn rust_2cd00ad25a3dfc5d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cd00ad25a3dfc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cd00ad25a3dfc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CD00AD25A3DFC5D,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_2cd00ad25a3dfc5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cd00ad25a3dfc5d)]
    fn reference_2cd00ad25a3dfc5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cd00ad25a3dfc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42417549c3358736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42417549C3358736,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_42417549c3358736"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42417549c3358736)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42417549c3358736)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42417549c3358736)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42417549c3358736)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42417549c3358736)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42417549c3358736)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42417549c3358736)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42417549c3358736)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42417549c3358736)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42417549c3358736)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42417549c3358736)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42417549c3358736)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42417549c3358736)]
    fn rust_42417549c3358736(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42417549c3358736"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42417549c3358736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42417549C3358736,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_42417549c3358736"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42417549c3358736)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42417549c3358736)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42417549c3358736)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42417549c3358736)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42417549c3358736)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42417549c3358736)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42417549c3358736)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42417549c3358736)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42417549c3358736)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42417549c3358736)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42417549c3358736)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42417549c3358736)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42417549c3358736)]
    fn reference_42417549c3358736(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42417549c3358736"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75215f6a72ecb287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75215F6A72ECB287,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_75215f6a72ecb287"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75215f6a72ecb287)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75215f6a72ecb287)]
    fn rust_75215f6a72ecb287(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75215f6a72ecb287"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75215f6a72ecb287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75215F6A72ECB287,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_75215f6a72ecb287"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75215f6a72ecb287)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75215f6a72ecb287)]
    fn reference_75215f6a72ecb287(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75215f6a72ecb287"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fc2072894ff32c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FC2072894FF32C0,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_8fc2072894ff32c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fc2072894ff32c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fc2072894ff32c0)]
    fn rust_8fc2072894ff32c0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fc2072894ff32c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fc2072894ff32c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FC2072894FF32C0,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_8fc2072894ff32c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fc2072894ff32c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fc2072894ff32c0)]
    fn reference_8fc2072894ff32c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fc2072894ff32c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df97f537b1a13667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF97F537B1A13667,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_df97f537b1a13667"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df97f537b1a13667)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df97f537b1a13667)]
    fn rust_df97f537b1a13667(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df97f537b1a13667"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df97f537b1a13667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF97F537B1A13667,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_df97f537b1a13667"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df97f537b1a13667)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df97f537b1a13667)]
    fn reference_df97f537b1a13667(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df97f537b1a13667"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eca5503a94dec70a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECA5503A94DEC70A,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_eca5503a94dec70a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eca5503a94dec70a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eca5503a94dec70a)]
    fn rust_eca5503a94dec70a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eca5503a94dec70a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eca5503a94dec70a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECA5503A94DEC70A,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_eca5503a94dec70a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eca5503a94dec70a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eca5503a94dec70a)]
    fn reference_eca5503a94dec70a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eca5503a94dec70a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3805f2da67d0234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3805F2DA67D0234,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_f3805f2da67d0234"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3805f2da67d0234)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3805f2da67d0234)]
    fn rust_f3805f2da67d0234(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3805f2da67d0234"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3805f2da67d0234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3805F2DA67D0234,
        GROUP_NAME,
        "count_rust_mobile_tablet_1_200_f3805f2da67d0234"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3805f2da67d0234)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3805f2da67d0234)]
    fn reference_f3805f2da67d0234(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3805f2da67d0234"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa9561bbf4d75342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA9561BBF4D75342,
        GROUP_NAME,
        "count_rust_0_yy_null_yy_aa9561bbf4d75342"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa9561bbf4d75342)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa9561bbf4d75342)]
    fn rust_aa9561bbf4d75342(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa9561bbf4d75342"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa9561bbf4d75342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA9561BBF4D75342,
        GROUP_NAME,
        "count_rust_0_yy_null_yy_aa9561bbf4d75342"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa9561bbf4d75342)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa9561bbf4d75342)]
    fn reference_aa9561bbf4d75342(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa9561bbf4d75342"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92ab2ba42dda3c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_92AB2BA42DDA3C9B, GROUP_NAME, "count_rust_n_r_92ab2ba42dda3c9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92ab2ba42dda3c9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92ab2ba42dda3c9b)]
    fn rust_92ab2ba42dda3c9b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92ab2ba42dda3c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92ab2ba42dda3c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92AB2BA42DDA3C9B,
        GROUP_NAME,
        "count_rust_n_r_92ab2ba42dda3c9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92ab2ba42dda3c9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92ab2ba42dda3c9b)]
    fn reference_92ab2ba42dda3c9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92ab2ba42dda3c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ac65a86d309604b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9AC65A86D309604B, GROUP_NAME, "count_rust_n_r_9ac65a86d309604b")]
    #[bench::empty(args = (0usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ac65a86d309604b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ac65a86d309604b)]
    fn rust_9ac65a86d309604b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ac65a86d309604b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ac65a86d309604b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AC65A86D309604B,
        GROUP_NAME,
        "count_rust_n_r_9ac65a86d309604b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ac65a86d309604b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ac65a86d309604b)]
    fn reference_9ac65a86d309604b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ac65a86d309604b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bc3e99c120102d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BC3E99C120102D1,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_5bc3e99c120102d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bc3e99c120102d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bc3e99c120102d1)]
    fn native_5bc3e99c120102d1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bc3e99c120102d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bc3e99c120102d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BC3E99C120102D1,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_5bc3e99c120102d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bc3e99c120102d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bc3e99c120102d1)]
    fn rust_5bc3e99c120102d1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bc3e99c120102d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bc3e99c120102d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BC3E99C120102D1,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_5bc3e99c120102d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bc3e99c120102d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bc3e99c120102d1)]
    fn reference_5bc3e99c120102d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bc3e99c120102d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df326803020574c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF326803020574C9,
        GROUP_NAME,
        "count_pcre_asus_0_200_asus_df326803020574c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df326803020574c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df326803020574c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df326803020574c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df326803020574c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df326803020574c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df326803020574c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df326803020574c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df326803020574c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_df326803020574c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df326803020574c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_df326803020574c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df326803020574c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df326803020574c9)]
    fn native_df326803020574c9(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df326803020574c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df326803020574c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF326803020574C9,
        GROUP_NAME,
        "count_rust_asus_0_200_asus_df326803020574c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df326803020574c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df326803020574c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df326803020574c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df326803020574c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df326803020574c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df326803020574c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df326803020574c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df326803020574c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df326803020574c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df326803020574c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df326803020574c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df326803020574c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df326803020574c9)]
    fn rust_df326803020574c9(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df326803020574c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df326803020574c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF326803020574C9,
        GROUP_NAME,
        "count_rust_asus_0_200_asus_df326803020574c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df326803020574c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df326803020574c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df326803020574c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df326803020574c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df326803020574c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df326803020574c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df326803020574c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df326803020574c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df326803020574c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df326803020574c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df326803020574c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df326803020574c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df326803020574c9)]
    fn reference_df326803020574c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df326803020574c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c57d491fc81f04a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C57D491FC81F04A,
        GROUP_NAME,
        "count_pcre_closes_fix_es_s_1c57d491fc81f04a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c57d491fc81f04a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c57d491fc81f04a)]
    fn native_1c57d491fc81f04a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c57d491fc81f04a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c57d491fc81f04a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C57D491FC81F04A,
        GROUP_NAME,
        "count_rust_closes_fix_es_s_1c57d491fc81f04a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c57d491fc81f04a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c57d491fc81f04a)]
    fn rust_1c57d491fc81f04a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c57d491fc81f04a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c57d491fc81f04a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C57D491FC81F04A,
        GROUP_NAME,
        "count_rust_closes_fix_es_s_1c57d491fc81f04a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c57d491fc81f04a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c57d491fc81f04a)]
    fn reference_1c57d491fc81f04a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c57d491fc81f04a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e90a4b1471519d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E90A4B1471519D9A,
        GROUP_NAME,
        "count_rust_d_1_2_100_e90a4b1471519d9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e90a4b1471519d9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e90a4b1471519d9a)]
    fn rust_e90a4b1471519d9a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e90a4b1471519d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e90a4b1471519d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E90A4B1471519D9A,
        GROUP_NAME,
        "count_rust_d_1_2_100_e90a4b1471519d9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e90a4b1471519d9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e90a4b1471519d9a)]
    fn reference_e90a4b1471519d9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e90a4b1471519d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54806fdded8cdb7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54806FDDED8CDB7F,
        GROUP_NAME,
        "count_pcre_a_z_d_54806fdded8cdb7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54806fdded8cdb7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54806fdded8cdb7f)]
    fn native_54806fdded8cdb7f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54806fdded8cdb7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54806fdded8cdb7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54806FDDED8CDB7F, GROUP_NAME, "count_rust_a_z_d_54806fdded8cdb7f")]
    #[bench::empty(args = (0usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54806fdded8cdb7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54806fdded8cdb7f)]
    fn rust_54806fdded8cdb7f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54806fdded8cdb7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54806fdded8cdb7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54806FDDED8CDB7F,
        GROUP_NAME,
        "count_rust_a_z_d_54806fdded8cdb7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54806fdded8cdb7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54806fdded8cdb7f)]
    fn reference_54806fdded8cdb7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54806fdded8cdb7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5915339375561ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5915339375561CE0,
        GROUP_NAME,
        "count_pcre_s_0_9_4_5915339375561ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5915339375561ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5915339375561ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5915339375561ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5915339375561ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5915339375561ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5915339375561ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5915339375561ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5915339375561ce0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5915339375561ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5915339375561ce0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5915339375561ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5915339375561ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5915339375561ce0)]
    fn native_5915339375561ce0(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5915339375561ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5915339375561ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5915339375561CE0,
        GROUP_NAME,
        "count_rust_s_0_9_4_5915339375561ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5915339375561ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5915339375561ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5915339375561ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5915339375561ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5915339375561ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5915339375561ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5915339375561ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5915339375561ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5915339375561ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5915339375561ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5915339375561ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5915339375561ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5915339375561ce0)]
    fn rust_5915339375561ce0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5915339375561ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5915339375561ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5915339375561CE0,
        GROUP_NAME,
        "count_rust_s_0_9_4_5915339375561ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5915339375561ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5915339375561ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5915339375561ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5915339375561ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5915339375561ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5915339375561ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5915339375561ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5915339375561ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5915339375561ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5915339375561ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5915339375561ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5915339375561ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5915339375561ce0)]
    fn reference_5915339375561ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5915339375561ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5912004579ee4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5912004579EE4B0,
        GROUP_NAME,
        "count_pcre_not_s_d_b5912004579ee4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5912004579ee4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5912004579ee4b0)]
    fn native_b5912004579ee4b0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5912004579ee4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5912004579ee4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5912004579EE4B0,
        GROUP_NAME,
        "count_rust_not_s_d_b5912004579ee4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5912004579ee4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5912004579ee4b0)]
    fn rust_b5912004579ee4b0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5912004579ee4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5912004579ee4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5912004579EE4B0,
        GROUP_NAME,
        "count_rust_not_s_d_b5912004579ee4b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5912004579ee4b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5912004579ee4b0)]
    fn reference_b5912004579ee4b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5912004579ee4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6722327a8dc5b17f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6722327A8DC5B17F,
        GROUP_NAME,
        "count_pcre_nextval_lastval_6722327a8dc5b17f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6722327a8dc5b17f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6722327a8dc5b17f)]
    fn native_6722327a8dc5b17f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6722327a8dc5b17f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6722327a8dc5b17f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6722327A8DC5B17F,
        GROUP_NAME,
        "count_rust_nextval_lastval_6722327a8dc5b17f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6722327a8dc5b17f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6722327a8dc5b17f)]
    fn rust_6722327a8dc5b17f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6722327a8dc5b17f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6722327a8dc5b17f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6722327A8DC5B17F,
        GROUP_NAME,
        "count_rust_nextval_lastval_6722327a8dc5b17f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6722327a8dc5b17f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6722327a8dc5b17f)]
    fn reference_6722327a8dc5b17f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6722327a8dc5b17f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdd300c5c359247f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDD300C5C359247F,
        GROUP_NAME,
        "count_rust_client_server_1_9_bdd300c5c359247f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdd300c5c359247f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdd300c5c359247f)]
    fn rust_bdd300c5c359247f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdd300c5c359247f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdd300c5c359247f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDD300C5C359247F,
        GROUP_NAME,
        "count_rust_client_server_1_9_bdd300c5c359247f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdd300c5c359247f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdd300c5c359247f)]
    fn reference_bdd300c5c359247f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdd300c5c359247f"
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
                criterion::BenchmarkId::new(NATIVE_2212D75EBC40643D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2212d75ebc40643d(regime);
                    bencher.iter(|| native_2212d75ebc40643d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2212D75EBC40643D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2212d75ebc40643d(regime);
                    bencher.iter(|| rust_2212d75ebc40643d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2212D75EBC40643D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2212d75ebc40643d(regime);
                    bencher.iter(|| reference_2212d75ebc40643d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31595041DFB701C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31595041dfb701c7(regime);
                    bencher.iter(|| rust_31595041dfb701c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31595041DFB701C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31595041dfb701c7(regime);
                    bencher.iter(|| reference_31595041dfb701c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72A923E39E65ACEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72a923e39e65acec(regime);
                    bencher.iter(|| rust_72a923e39e65acec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72A923E39E65ACEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72a923e39e65acec(regime);
                    bencher.iter(|| reference_72a923e39e65acec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9A3F5692602638E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9a3f5692602638e(regime);
                    bencher.iter(|| rust_f9a3f5692602638e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9A3F5692602638E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9a3f5692602638e(regime);
                    bencher.iter(|| reference_f9a3f5692602638e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15EEC2C5754BC15A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15eec2c5754bc15a(regime);
                    bencher.iter(|| native_15eec2c5754bc15a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15EEC2C5754BC15A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15eec2c5754bc15a(regime);
                    bencher.iter(|| rust_15eec2c5754bc15a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15EEC2C5754BC15A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15eec2c5754bc15a(regime);
                    bencher.iter(|| reference_15eec2c5754bc15a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E1756043AD69ABF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e1756043ad69abf(regime);
                    bencher.iter(|| rust_2e1756043ad69abf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E1756043AD69ABF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e1756043ad69abf(regime);
                    bencher.iter(|| reference_2e1756043ad69abf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A69A549C5A7B6D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a69a549c5a7b6d5(regime);
                    bencher.iter(|| rust_6a69a549c5a7b6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A69A549C5A7B6D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a69a549c5a7b6d5(regime);
                    bencher.iter(|| reference_6a69a549c5a7b6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81B191CB2F486E97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81b191cb2f486e97(regime);
                    bencher.iter(|| rust_81b191cb2f486e97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81B191CB2F486E97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81b191cb2f486e97(regime);
                    bencher.iter(|| reference_81b191cb2f486e97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6B29C0674AF3ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6b29c0674af3ace(regime);
                    bencher.iter(|| native_c6b29c0674af3ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6B29C0674AF3ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6b29c0674af3ace(regime);
                    bencher.iter(|| rust_c6b29c0674af3ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6B29C0674AF3ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6b29c0674af3ace(regime);
                    bencher.iter(|| reference_c6b29c0674af3ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5EB626B8A58DE1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5eb626b8a58de1d(regime);
                    bencher.iter(|| native_f5eb626b8a58de1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5EB626B8A58DE1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5eb626b8a58de1d(regime);
                    bencher.iter(|| rust_f5eb626b8a58de1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5EB626B8A58DE1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5eb626b8a58de1d(regime);
                    bencher.iter(|| reference_f5eb626b8a58de1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DA4BEAB07DE0C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2da4beab07de0c7f(regime);
                    bencher.iter(|| native_2da4beab07de0c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DA4BEAB07DE0C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2da4beab07de0c7f(regime);
                    bencher.iter(|| rust_2da4beab07de0c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DA4BEAB07DE0C7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2da4beab07de0c7f(regime);
                    bencher.iter(|| reference_2da4beab07de0c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F243E03EA6A5E8B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f243e03ea6a5e8b4(regime);
                    bencher.iter(|| native_f243e03ea6a5e8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F243E03EA6A5E8B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f243e03ea6a5e8b4(regime);
                    bencher.iter(|| rust_f243e03ea6a5e8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F243E03EA6A5E8B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f243e03ea6a5e8b4(regime);
                    bencher.iter(|| reference_f243e03ea6a5e8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC6D389F182767F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc6d389f182767f1(regime);
                    bencher.iter(|| rust_cc6d389f182767f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC6D389F182767F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc6d389f182767f1(regime);
                    bencher.iter(|| reference_cc6d389f182767f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CD00AD25A3DFC5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cd00ad25a3dfc5d(regime);
                    bencher.iter(|| rust_2cd00ad25a3dfc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CD00AD25A3DFC5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cd00ad25a3dfc5d(regime);
                    bencher.iter(|| reference_2cd00ad25a3dfc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42417549C3358736.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42417549c3358736(regime);
                    bencher.iter(|| rust_42417549c3358736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42417549C3358736.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42417549c3358736(regime);
                    bencher.iter(|| reference_42417549c3358736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75215F6A72ECB287.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75215f6a72ecb287(regime);
                    bencher.iter(|| rust_75215f6a72ecb287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75215F6A72ECB287.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75215f6a72ecb287(regime);
                    bencher.iter(|| reference_75215f6a72ecb287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FC2072894FF32C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fc2072894ff32c0(regime);
                    bencher.iter(|| rust_8fc2072894ff32c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FC2072894FF32C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fc2072894ff32c0(regime);
                    bencher.iter(|| reference_8fc2072894ff32c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF97F537B1A13667.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df97f537b1a13667(regime);
                    bencher.iter(|| rust_df97f537b1a13667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF97F537B1A13667.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df97f537b1a13667(regime);
                    bencher.iter(|| reference_df97f537b1a13667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECA5503A94DEC70A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eca5503a94dec70a(regime);
                    bencher.iter(|| rust_eca5503a94dec70a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECA5503A94DEC70A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eca5503a94dec70a(regime);
                    bencher.iter(|| reference_eca5503a94dec70a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3805F2DA67D0234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3805f2da67d0234(regime);
                    bencher.iter(|| rust_f3805f2da67d0234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3805F2DA67D0234.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3805f2da67d0234(regime);
                    bencher.iter(|| reference_f3805f2da67d0234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA9561BBF4D75342.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa9561bbf4d75342(regime);
                    bencher.iter(|| rust_aa9561bbf4d75342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA9561BBF4D75342.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa9561bbf4d75342(regime);
                    bencher.iter(|| reference_aa9561bbf4d75342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92AB2BA42DDA3C9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92ab2ba42dda3c9b(regime);
                    bencher.iter(|| rust_92ab2ba42dda3c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92AB2BA42DDA3C9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92ab2ba42dda3c9b(regime);
                    bencher.iter(|| reference_92ab2ba42dda3c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AC65A86D309604B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ac65a86d309604b(regime);
                    bencher.iter(|| rust_9ac65a86d309604b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AC65A86D309604B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ac65a86d309604b(regime);
                    bencher.iter(|| reference_9ac65a86d309604b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BC3E99C120102D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bc3e99c120102d1(regime);
                    bencher.iter(|| native_5bc3e99c120102d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BC3E99C120102D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bc3e99c120102d1(regime);
                    bencher.iter(|| rust_5bc3e99c120102d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BC3E99C120102D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bc3e99c120102d1(regime);
                    bencher.iter(|| reference_5bc3e99c120102d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF326803020574C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df326803020574c9(regime);
                    bencher.iter(|| native_df326803020574c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF326803020574C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df326803020574c9(regime);
                    bencher.iter(|| rust_df326803020574c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF326803020574C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df326803020574c9(regime);
                    bencher.iter(|| reference_df326803020574c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C57D491FC81F04A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c57d491fc81f04a(regime);
                    bencher.iter(|| native_1c57d491fc81f04a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C57D491FC81F04A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c57d491fc81f04a(regime);
                    bencher.iter(|| rust_1c57d491fc81f04a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C57D491FC81F04A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c57d491fc81f04a(regime);
                    bencher.iter(|| reference_1c57d491fc81f04a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E90A4B1471519D9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e90a4b1471519d9a(regime);
                    bencher.iter(|| rust_e90a4b1471519d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E90A4B1471519D9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e90a4b1471519d9a(regime);
                    bencher.iter(|| reference_e90a4b1471519d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54806FDDED8CDB7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54806fdded8cdb7f(regime);
                    bencher.iter(|| native_54806fdded8cdb7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54806FDDED8CDB7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54806fdded8cdb7f(regime);
                    bencher.iter(|| rust_54806fdded8cdb7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54806FDDED8CDB7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54806fdded8cdb7f(regime);
                    bencher.iter(|| reference_54806fdded8cdb7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5915339375561CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5915339375561ce0(regime);
                    bencher.iter(|| native_5915339375561ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5915339375561CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5915339375561ce0(regime);
                    bencher.iter(|| rust_5915339375561ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5915339375561CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5915339375561ce0(regime);
                    bencher.iter(|| reference_5915339375561ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5912004579EE4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5912004579ee4b0(regime);
                    bencher.iter(|| native_b5912004579ee4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5912004579EE4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5912004579ee4b0(regime);
                    bencher.iter(|| rust_b5912004579ee4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5912004579EE4B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5912004579ee4b0(regime);
                    bencher.iter(|| reference_b5912004579ee4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6722327A8DC5B17F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6722327a8dc5b17f(regime);
                    bencher.iter(|| native_6722327a8dc5b17f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6722327A8DC5B17F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6722327a8dc5b17f(regime);
                    bencher.iter(|| rust_6722327a8dc5b17f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6722327A8DC5B17F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6722327a8dc5b17f(regime);
                    bencher.iter(|| reference_6722327a8dc5b17f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDD300C5C359247F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdd300c5c359247f(regime);
                    bencher.iter(|| rust_bdd300c5c359247f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDD300C5C359247F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdd300c5c359247f(regime);
                    bencher.iter(|| reference_bdd300c5c359247f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2212D75EBC40643D , RUST_2212D75EBC40643D , REFERENCE_2212D75EBC40643D , RUST_31595041DFB701C7 , REFERENCE_31595041DFB701C7 , RUST_72A923E39E65ACEC , REFERENCE_72A923E39E65ACEC , RUST_F9A3F5692602638E , REFERENCE_F9A3F5692602638E , NATIVE_15EEC2C5754BC15A , RUST_15EEC2C5754BC15A , REFERENCE_15EEC2C5754BC15A , RUST_2E1756043AD69ABF , REFERENCE_2E1756043AD69ABF , RUST_6A69A549C5A7B6D5 , REFERENCE_6A69A549C5A7B6D5 , RUST_81B191CB2F486E97 , REFERENCE_81B191CB2F486E97 , NATIVE_C6B29C0674AF3ACE , RUST_C6B29C0674AF3ACE , REFERENCE_C6B29C0674AF3ACE , NATIVE_F5EB626B8A58DE1D , RUST_F5EB626B8A58DE1D , REFERENCE_F5EB626B8A58DE1D , NATIVE_2DA4BEAB07DE0C7F , RUST_2DA4BEAB07DE0C7F , REFERENCE_2DA4BEAB07DE0C7F , NATIVE_F243E03EA6A5E8B4 , RUST_F243E03EA6A5E8B4 , REFERENCE_F243E03EA6A5E8B4 , RUST_CC6D389F182767F1 , REFERENCE_CC6D389F182767F1 , RUST_2CD00AD25A3DFC5D , REFERENCE_2CD00AD25A3DFC5D , RUST_42417549C3358736 , REFERENCE_42417549C3358736 , RUST_75215F6A72ECB287 , REFERENCE_75215F6A72ECB287 , RUST_8FC2072894FF32C0 , REFERENCE_8FC2072894FF32C0 , RUST_DF97F537B1A13667 , REFERENCE_DF97F537B1A13667 , RUST_ECA5503A94DEC70A , REFERENCE_ECA5503A94DEC70A , RUST_F3805F2DA67D0234 , REFERENCE_F3805F2DA67D0234 , RUST_AA9561BBF4D75342 , REFERENCE_AA9561BBF4D75342 , RUST_92AB2BA42DDA3C9B , REFERENCE_92AB2BA42DDA3C9B , RUST_9AC65A86D309604B , REFERENCE_9AC65A86D309604B , NATIVE_5BC3E99C120102D1 , RUST_5BC3E99C120102D1 , REFERENCE_5BC3E99C120102D1 , NATIVE_DF326803020574C9 , RUST_DF326803020574C9 , REFERENCE_DF326803020574C9 , NATIVE_1C57D491FC81F04A , RUST_1C57D491FC81F04A , REFERENCE_1C57D491FC81F04A , RUST_E90A4B1471519D9A , REFERENCE_E90A4B1471519D9A , NATIVE_54806FDDED8CDB7F , RUST_54806FDDED8CDB7F , REFERENCE_54806FDDED8CDB7F , NATIVE_5915339375561CE0 , RUST_5915339375561CE0 , REFERENCE_5915339375561CE0 , NATIVE_B5912004579EE4B0 , RUST_B5912004579EE4B0 , REFERENCE_B5912004579EE4B0 , NATIVE_6722327A8DC5B17F , RUST_6722327A8DC5B17F , REFERENCE_6722327A8DC5B17F , RUST_BDD300C5C359247F , REFERENCE_BDD300C5C359247F] , } , } ,);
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
