//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_000";
regexity::regex!(Native0, "(\\d+(\\.\\d+){2})", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\d+(\\.\\d+){2})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\d+\\.\\d+(?:\\.\\d+)?)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\d+\\.\\d+(?:\\.\\d+)?)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(([^\" \\t\\n\\x0B\\f\\r]+)?((\"[^\"]+\")?))",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(([^\" \\t\\n\\x0B\\f\\r]+)?((\"[^\"]+\")?))",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(\\[ (?P<attr>[^=><!]+?) (\\s* (?P<op>[><!]?[=]|[><]) \\s* (?P<val>(?:\\/.*?\\/ | [^\\]]+)) )? \\])",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(\\[ (?P<attr>[^=><!]+?) (\\s* (?P<op>[><!]?[=]|[><]) \\s* (?P<val>(?:\\/.*?\\/ | [^\\]]+)) )? \\])",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(<(?:[^<>]+(?:\"[^\"]*\"|'[^']*')?)+>)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(<(?:[^<>]+(?:\"[^\"]*\"|'[^']*')?)+>)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(default-tab=\\w+(,\\w+)?)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(default-tab=\\w+(,\\w+)?)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(<script (?:[^>]+)?language=['\"]?php['\"]?(?:[^>]+)?>)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(<script (?:[^>]+)?language=['\"]?php['\"]?(?:[^>]+)?>)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\d+|\\d+(\\.\\d+)?%)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\d+|\\d+(\\.\\d+)?%)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(app|code|no-files|preview-first|no-attribution|file=([\\w/\\-.]+)?)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(app|code|no-files|preview-first|no-attribution|file=([\\w/\\-.]+)?)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)(endsubmit|endinteractive)(\\s|/\\*.*?\\*/)*;",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?i)(endsubmit|endinteractive)(\\s|/\\*.*?\\*/)*;",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "([^\\%\\.\\@_]+([\\._][^\\%\\.\\@_]+)+)[\\@\\%]",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "([^\\%\\.\\@_]+([\\._][^\\%\\.\\@_]+)+)[\\@\\%]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "([a-z]{2}(-[a-z]{2})?)\\s*(;\\s*q\\s*=\\s*(1|0\\.[0-9]+))?",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "([a-z]{2}(-[a-z]{2})?)\\s*(;\\s*q\\s*=\\s*(1|0\\.[0-9]+))?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "((::)?[a-z0-9][-\\w]*)(::[a-z0-9][-\\w]*)*",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "((::)?[a-z0-9][-\\w]*)(::[a-z0-9][-\\w]*)*",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "((?:<a [^>]+>\\s*)?<img [^>]+>(?:\\s*</a>)?)(.*)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "((?:<a [^>]+>\\s*)?<img [^>]+>(?:\\s*</a>)?)(.*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\[.*\\]):?([0-9]+)?", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\[.*\\]):?([0-9]+)?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(<p(?: [^>]*)?>\\s*)(https?://[^\\s<>\"]+)(\\s*<\\/p>)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(<p(?: [^>]*)?>\\s*)(https?://[^\\s<>\"]+)(\\s*<\\/p>)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "([A-Za-z\\-]+)(?:;q=(\\d(?:\\.\\d+)))?",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "([A-Za-z\\-]+)(?:;q=(\\d(?:\\.\\d+)))?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "([a-z]+)(?:\\(([0-9,]+)\\))?\\s*([a-z]+)?",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "([a-z]+)(?:\\(([0-9,]+)\\))?\\s*([a-z]+)?",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "([a-z]+)(?:\\((\\d+)(?:,(\\d+))?\\))?\\s*(unsigned)?",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "([a-z]+)(?:\\((\\d+)(?:,(\\d+))?\\))?\\s*(unsigned)?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "([^$&.]+)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "([^$&.]+)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([\\w-]+)(?:[^,\\d]+([\\d.]+))?", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([\\w-]+)(?:[^,\\d]+([\\d.]+))?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "([^\\s]+)(?:\\s+(.*))?", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "([^\\s]+)(?:\\s+(.*))?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "([a-z\\s]+)(?:\\(([0-9,]+)\\))?", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "([a-z\\s]+)(?:\\(([0-9,]+)\\))?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "([^<]+)<([^>]+)> ([0-9]+)( [^ ]+)?",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "([^<]+)<([^>]+)> ([0-9]+)( [^ ]+)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(\\d{4})-(\\d{1,2})-(\\d{1,2})(?:\\s+(\\d{1,2}):(\\d{2})(?::(\\d{2}))?)?\\s",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(\\d{4})-(\\d{1,2})-(\\d{1,2})(?:\\s+(\\d{1,2}):(\\d{2})(?::(\\d{2}))?)?\\s",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "([^\\[]*)(\\[(.+)\\])?", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "([^\\[]*)(\\[(.+)\\])?", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "([\\s>])([.0-9a-z_+-]+)@(([0-9a-z-]+\\.)+[0-9a-z]{2,})",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "([\\s>])([.0-9a-z_+-]+)@(([0-9a-z-]+\\.)+[0-9a-z]{2,})",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(\\w*://|www\\.)[a-z0-9]+(-+[a-z0-9]+)*(\\.[a-z0-9]+(-+[a-z0-9]+)*)+(/([^\\s()<>;]+\\w)?/?)?",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(\\w*://|www\\.)[a-z0-9]+(-+[a-z0-9]+)*(\\.[a-z0-9]+(-+[a-z0-9]+)*)+(/([^\\s()<>;]+\\w)?/?)?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "[_-]([Rr]\\d+[AaBb]\\d*(?:-\\d+)?)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[_-]([Rr]\\d+[AaBb]\\d*(?:-\\d+)?)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?i)proc(\\s|/\\*.*?\\*/)*r", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?i)proc(\\s|/\\*.*?\\*/)*r", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2721usize,
        id: "95ac99724b06480d",
        pattern: "(\\d+(\\.\\d+){2})",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Composer.php",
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
        index: 2763usize,
        id: "54003fb7092f00ba",
        pattern: "(\\d+\\.\\d+(?:\\.\\d+)?)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/GPM/Local/Package.php",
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
        index: 587usize,
        id: "698ca841eeadfa43",
        pattern: "(([^\" \\t\\n\\x0B\\f\\r]+)?((\"[^\"]+\")?))",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 2677usize,
        id: "6c0591877678050f",
        pattern: "(\\[ (?P<attr>[^=><!]+?) (\\s* (?P<op>[><!]?[=]|[><]) \\s* (?P<val>(?:\\/.*?\\/ | [^\\]]+)) )? \\])",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Hash.php",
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
        index: 769usize,
        id: "c6cbf73f44db9702",
        pattern: "(<(?:[^<>]+(?:\"[^\"]*\"|'[^']*')?)+>)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Typography.php",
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
        index: 3040usize,
        id: "48651ce7f5d703c8",
        pattern: "(default-tab=\\w+(,\\w+)?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codepen_tag.rb",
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
        index: 811usize,
        id: "ad4829f965686754",
        pattern: "(<script (?:[^>]+)?language=['\"]?php['\"]?(?:[^>]+)?>)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/PHP/DisallowAlternativePHPTagsSniff.php",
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
        index: 2770usize,
        id: "efe6ffe934ad35b0",
        pattern: "(\\d+|\\d+(\\.\\d+)?%)",
        engine: "W3C XML Schema regex",
        url: "https://github.com/InteractiveAdvertisingBureau/vast/blob/e0858cd714474bf17ef61065097456d7643ff838/vast_4.4.xsd",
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
        index: 2999usize,
        id: "d3aee33f610e97ce",
        pattern: "(app|code|no-files|preview-first|no-attribution|file=([\\w/\\-.]+)?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/glitch_tag.rb",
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
        index: 1466usize,
        id: "f85d408167be57e3",
        pattern: "(?i)(endsubmit|endinteractive)(\\s|/\\*.*?\\*/)*;",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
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
        index: 2506usize,
        id: "8be8beb33ae4b84a",
        pattern: "([^\\%\\.\\@_]+([\\._][^\\%\\.\\@_]+)+)[\\@\\%]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 2570usize,
        id: "65abcac7b99462dd",
        pattern: "([a-z]{2}(-[a-z]{2})?)\\s*(;\\s*q\\s*=\\s*(1|0\\.[0-9]+))?",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Guest.php",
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
        index: 538usize,
        id: "baa4cce4b8d8b0cf",
        pattern: "((::)?[a-z0-9][-\\w]*)(::[a-z0-9][-\\w]*)*",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 550usize,
        id: "343b48be204930e9",
        pattern: "((?:<a [^>]+>\\s*)?<img [^>]+>(?:\\s*</a>)?)(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 1313usize,
        id: "dae768d206aece3c",
        pattern: "(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/replit_tag.rb",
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
        index: 2681usize,
        id: "2b7849751912aed4",
        pattern: "(\\[.*\\]):?([0-9]+)?",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/ServeCommand.php",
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
        index: 808usize,
        id: "c29993026d52f84e",
        pattern: "(<p(?: [^>]*)?>\\s*)(https?://[^\\s<>\"]+)(\\s*<\\/p>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-embed.php",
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
        index: 2376usize,
        id: "c37ba3822548fba4",
        pattern: "([A-Za-z\\-]+)(?:;q=(\\d(?:\\.\\d+)))?",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Install/Util.pm",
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
        index: 2564usize,
        id: "70d5d20aa77461bd",
        pattern: "([a-z]+)(?:\\(([0-9,]+)\\))?\\s*([a-z]+)?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/MysqlSchemaDialect.php",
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
        index: 2565usize,
        id: "37d1557e88699306",
        pattern: "([a-z]+)(?:\\((\\d+)(?:,(\\d+))?\\))?\\s*(unsigned)?",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Command/DbDumpCommand.php",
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
        index: 2464usize,
        id: "51e98e770c0dfebf",
        pattern: "([^$&.]+)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/FunctionCommentSniff.php",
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
        index: 2442usize,
        id: "34aff844be561b5b",
        pattern: "([\\w-]+)(?:[^,\\d]+([\\d.]+))?",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/system/classes/sitemanager/HasPreferredLanguage.php",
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
        index: 2526usize,
        id: "490ba501e43885f8",
        pattern: "([^\\s]+)(?:\\s+(.*))?",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/FunctionCommentSniff.php",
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
        index: 2559usize,
        id: "1445b1f0594581a6",
        pattern: "([a-z\\s]+)(?:\\(([0-9,]+)\\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/PostgresSchemaDialect.php",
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
        index: 2853usize,
        id: "f40cb6d41e161e19",
        pattern: "(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 2498usize,
        id: "709fb4a968ec637a",
        pattern: "([^<]+)<([^>]+)> ([0-9]+)( [^ ]+)?",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Git.php",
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
        index: 2791usize,
        id: "18f5a07747dbd3bd",
        pattern: "(\\d{4})-(\\d{1,2})-(\\d{1,2})(?:\\s+(\\d{1,2}):(\\d{2})(?::(\\d{2}))?)?\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 2512usize,
        id: "15a6b960217d1d8d",
        pattern: "([^\\[]*)(\\[(.+)\\])?",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/nav-menu.php",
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
        index: 2429usize,
        id: "9c5d834847aed879",
        pattern: "([\\s>])([.0-9a-z_+-]+)@(([0-9a-z-]+\\.)+[0-9a-z]{2,})",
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
        index: 2849usize,
        id: "23cfe77806f7ccf6",
        pattern: "(\\w*://|www\\.)[a-z0-9]+(-+[a-z0-9]+)*(\\.[a-z0-9]+(-+[a-z0-9]+)*)+(/([^\\s()<>;]+\\w)?/?)?",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/url_helper.php",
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
        index: 6122usize,
        id: "ae8b2137e3dd2a1c",
        pattern: "[_-]([Rr]\\d+[AaBb]\\d*(?:-\\d+)?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 1599usize,
        id: "9b9193f3fd22fd37",
        pattern: "(?i)proc(\\s|/\\*.*?\\*/)*r",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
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
    fn setup_native_95ac99724b06480d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95AC99724B06480D,
        GROUP_NAME,
        "count_pcre_d_d_2_95ac99724b06480d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95ac99724b06480d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95ac99724b06480d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95ac99724b06480d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95ac99724b06480d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95ac99724b06480d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95ac99724b06480d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95ac99724b06480d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95ac99724b06480d)]
    #[bench::space_run(args = (8usize), setup = setup_native_95ac99724b06480d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95ac99724b06480d)]
    #[bench::alternating(args = (10usize), setup = setup_native_95ac99724b06480d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95ac99724b06480d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95ac99724b06480d)]
    fn native_95ac99724b06480d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95ac99724b06480d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95ac99724b06480d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95AC99724B06480D, GROUP_NAME, "count_rust_d_d_2_95ac99724b06480d")]
    #[bench::empty(args = (0usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95ac99724b06480d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95ac99724b06480d)]
    fn rust_95ac99724b06480d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95ac99724b06480d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95ac99724b06480d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95AC99724B06480D,
        GROUP_NAME,
        "count_rust_d_d_2_95ac99724b06480d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95ac99724b06480d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95ac99724b06480d)]
    fn reference_95ac99724b06480d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95ac99724b06480d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54003fb7092f00ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54003FB7092F00BA,
        GROUP_NAME,
        "count_pcre_d_d_d_54003fb7092f00ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54003fb7092f00ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54003fb7092f00ba)]
    fn native_54003fb7092f00ba(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54003fb7092f00ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54003fb7092f00ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54003FB7092F00BA, GROUP_NAME, "count_rust_d_d_d_54003fb7092f00ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54003fb7092f00ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54003fb7092f00ba)]
    fn rust_54003fb7092f00ba(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54003fb7092f00ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54003fb7092f00ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54003FB7092F00BA,
        GROUP_NAME,
        "count_rust_d_d_d_54003fb7092f00ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54003fb7092f00ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54003fb7092f00ba)]
    fn reference_54003fb7092f00ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54003fb7092f00ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_698ca841eeadfa43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_698CA841EEADFA43,
        GROUP_NAME,
        "count_pcre_t_n_x0b_f_698ca841eeadfa43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::space_run(args = (8usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::alternating(args = (10usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_698ca841eeadfa43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_698ca841eeadfa43)]
    fn native_698ca841eeadfa43(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_698ca841eeadfa43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698ca841eeadfa43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698CA841EEADFA43,
        GROUP_NAME,
        "count_rust_t_n_x0b_f_698ca841eeadfa43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698ca841eeadfa43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698ca841eeadfa43)]
    fn rust_698ca841eeadfa43(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698ca841eeadfa43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698ca841eeadfa43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698CA841EEADFA43,
        GROUP_NAME,
        "count_rust_t_n_x0b_f_698ca841eeadfa43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698ca841eeadfa43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698ca841eeadfa43)]
    fn reference_698ca841eeadfa43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698ca841eeadfa43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c0591877678050f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C0591877678050F,
        GROUP_NAME,
        "count_rust_p_attr_s_p_6c0591877678050f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c0591877678050f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c0591877678050f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c0591877678050f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c0591877678050f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c0591877678050f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c0591877678050f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c0591877678050f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c0591877678050f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c0591877678050f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c0591877678050f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c0591877678050f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c0591877678050f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c0591877678050f)]
    fn rust_6c0591877678050f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c0591877678050f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c0591877678050f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C0591877678050F,
        GROUP_NAME,
        "count_rust_p_attr_s_p_6c0591877678050f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c0591877678050f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c0591877678050f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c0591877678050f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c0591877678050f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c0591877678050f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c0591877678050f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c0591877678050f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c0591877678050f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c0591877678050f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c0591877678050f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c0591877678050f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c0591877678050f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c0591877678050f)]
    fn reference_6c0591877678050f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c0591877678050f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6cbf73f44db9702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6CBF73F44DB9702,
        GROUP_NAME,
        "count_pcre_pattern_c6cbf73f44db9702"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6cbf73f44db9702)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6cbf73f44db9702)]
    fn native_c6cbf73f44db9702(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6cbf73f44db9702"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6cbf73f44db9702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6CBF73F44DB9702,
        GROUP_NAME,
        "count_rust_pattern_c6cbf73f44db9702"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6cbf73f44db9702)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6cbf73f44db9702)]
    fn rust_c6cbf73f44db9702(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6cbf73f44db9702"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6cbf73f44db9702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6CBF73F44DB9702,
        GROUP_NAME,
        "count_rust_pattern_c6cbf73f44db9702"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6cbf73f44db9702)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6cbf73f44db9702)]
    fn reference_c6cbf73f44db9702(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6cbf73f44db9702"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48651ce7f5d703c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48651CE7F5D703C8,
        GROUP_NAME,
        "count_pcre_default_tab_w_w_48651ce7f5d703c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48651ce7f5d703c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48651ce7f5d703c8)]
    fn native_48651ce7f5d703c8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48651ce7f5d703c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48651ce7f5d703c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48651CE7F5D703C8,
        GROUP_NAME,
        "count_rust_default_tab_w_w_48651ce7f5d703c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48651ce7f5d703c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48651ce7f5d703c8)]
    fn rust_48651ce7f5d703c8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48651ce7f5d703c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48651ce7f5d703c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48651CE7F5D703C8,
        GROUP_NAME,
        "count_rust_default_tab_w_w_48651ce7f5d703c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48651ce7f5d703c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48651ce7f5d703c8)]
    fn reference_48651ce7f5d703c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48651ce7f5d703c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad4829f965686754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD4829F965686754,
        GROUP_NAME,
        "count_rust_script_language_php_ad4829f965686754"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad4829f965686754)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad4829f965686754)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad4829f965686754)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad4829f965686754)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad4829f965686754)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad4829f965686754)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad4829f965686754)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad4829f965686754)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad4829f965686754)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad4829f965686754)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad4829f965686754)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad4829f965686754)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad4829f965686754)]
    fn rust_ad4829f965686754(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad4829f965686754"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad4829f965686754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD4829F965686754,
        GROUP_NAME,
        "count_rust_script_language_php_ad4829f965686754"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad4829f965686754)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad4829f965686754)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad4829f965686754)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad4829f965686754)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad4829f965686754)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad4829f965686754)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad4829f965686754)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad4829f965686754)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad4829f965686754)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad4829f965686754)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad4829f965686754)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad4829f965686754)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad4829f965686754)]
    fn reference_ad4829f965686754(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad4829f965686754"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efe6ffe934ad35b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFE6FFE934AD35B0,
        GROUP_NAME,
        "count_pcre_d_d_d_efe6ffe934ad35b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efe6ffe934ad35b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efe6ffe934ad35b0)]
    fn native_efe6ffe934ad35b0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efe6ffe934ad35b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efe6ffe934ad35b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EFE6FFE934AD35B0, GROUP_NAME, "count_rust_d_d_d_efe6ffe934ad35b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efe6ffe934ad35b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efe6ffe934ad35b0)]
    fn rust_efe6ffe934ad35b0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efe6ffe934ad35b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efe6ffe934ad35b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFE6FFE934AD35B0,
        GROUP_NAME,
        "count_rust_d_d_d_efe6ffe934ad35b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efe6ffe934ad35b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efe6ffe934ad35b0)]
    fn reference_efe6ffe934ad35b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efe6ffe934ad35b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3aee33f610e97ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3AEE33F610E97CE,
        GROUP_NAME,
        "count_pcre_app_code_no_files_d3aee33f610e97ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3aee33f610e97ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3aee33f610e97ce)]
    fn native_d3aee33f610e97ce(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3aee33f610e97ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3aee33f610e97ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3AEE33F610E97CE,
        GROUP_NAME,
        "count_rust_app_code_no_files_d3aee33f610e97ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3aee33f610e97ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3aee33f610e97ce)]
    fn rust_d3aee33f610e97ce(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3aee33f610e97ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3aee33f610e97ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3AEE33F610E97CE,
        GROUP_NAME,
        "count_rust_app_code_no_files_d3aee33f610e97ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3aee33f610e97ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3aee33f610e97ce)]
    fn reference_d3aee33f610e97ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3aee33f610e97ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f85d408167be57e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F85D408167BE57E3,
        GROUP_NAME,
        "count_pcre_i_endsubmit_endinteractive_s_f85d408167be57e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f85d408167be57e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f85d408167be57e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f85d408167be57e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f85d408167be57e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f85d408167be57e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f85d408167be57e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f85d408167be57e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f85d408167be57e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f85d408167be57e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f85d408167be57e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f85d408167be57e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f85d408167be57e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f85d408167be57e3)]
    fn native_f85d408167be57e3(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f85d408167be57e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f85d408167be57e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F85D408167BE57E3,
        GROUP_NAME,
        "count_rust_i_endsubmit_endinteractive_s_f85d408167be57e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f85d408167be57e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f85d408167be57e3)]
    fn rust_f85d408167be57e3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f85d408167be57e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f85d408167be57e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F85D408167BE57E3,
        GROUP_NAME,
        "count_rust_i_endsubmit_endinteractive_s_f85d408167be57e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f85d408167be57e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f85d408167be57e3)]
    fn reference_f85d408167be57e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f85d408167be57e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8be8beb33ae4b84a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BE8BEB33AE4B84A,
        GROUP_NAME,
        "count_pcre_pattern_8be8beb33ae4b84a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8be8beb33ae4b84a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8be8beb33ae4b84a)]
    fn native_8be8beb33ae4b84a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8be8beb33ae4b84a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8be8beb33ae4b84a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BE8BEB33AE4B84A,
        GROUP_NAME,
        "count_rust_pattern_8be8beb33ae4b84a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8be8beb33ae4b84a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8be8beb33ae4b84a)]
    fn rust_8be8beb33ae4b84a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8be8beb33ae4b84a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8be8beb33ae4b84a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BE8BEB33AE4B84A,
        GROUP_NAME,
        "count_rust_pattern_8be8beb33ae4b84a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8be8beb33ae4b84a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8be8beb33ae4b84a)]
    fn reference_8be8beb33ae4b84a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8be8beb33ae4b84a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65abcac7b99462dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65ABCAC7B99462DD,
        GROUP_NAME,
        "count_pcre_a_z_2_a_65abcac7b99462dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65abcac7b99462dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65abcac7b99462dd)]
    fn native_65abcac7b99462dd(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65abcac7b99462dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65abcac7b99462dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65ABCAC7B99462DD,
        GROUP_NAME,
        "count_rust_a_z_2_a_65abcac7b99462dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65abcac7b99462dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65abcac7b99462dd)]
    fn rust_65abcac7b99462dd(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65abcac7b99462dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65abcac7b99462dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65ABCAC7B99462DD,
        GROUP_NAME,
        "count_rust_a_z_2_a_65abcac7b99462dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65abcac7b99462dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65abcac7b99462dd)]
    fn reference_65abcac7b99462dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65abcac7b99462dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baa4cce4b8d8b0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAA4CCE4B8D8B0CF,
        GROUP_NAME,
        "count_pcre_a_z0_9_w_baa4cce4b8d8b0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baa4cce4b8d8b0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baa4cce4b8d8b0cf)]
    fn native_baa4cce4b8d8b0cf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baa4cce4b8d8b0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baa4cce4b8d8b0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAA4CCE4B8D8B0CF,
        GROUP_NAME,
        "count_rust_a_z0_9_w_baa4cce4b8d8b0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baa4cce4b8d8b0cf)]
    fn rust_baa4cce4b8d8b0cf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baa4cce4b8d8b0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baa4cce4b8d8b0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAA4CCE4B8D8B0CF,
        GROUP_NAME,
        "count_rust_a_z0_9_w_baa4cce4b8d8b0cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baa4cce4b8d8b0cf)]
    fn reference_baa4cce4b8d8b0cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baa4cce4b8d8b0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_343b48be204930e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_343B48BE204930E9,
        GROUP_NAME,
        "count_pcre_a_s_img_s_343b48be204930e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_343b48be204930e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_343b48be204930e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_343b48be204930e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_343b48be204930e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_343b48be204930e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_343b48be204930e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_343b48be204930e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_343b48be204930e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_343b48be204930e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_343b48be204930e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_343b48be204930e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_343b48be204930e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_343b48be204930e9)]
    fn native_343b48be204930e9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_343b48be204930e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343b48be204930e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_343B48BE204930E9,
        GROUP_NAME,
        "count_rust_a_s_img_s_343b48be204930e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_343b48be204930e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343b48be204930e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343b48be204930e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343b48be204930e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343b48be204930e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343b48be204930e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343b48be204930e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343b48be204930e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343b48be204930e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343b48be204930e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343b48be204930e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343b48be204930e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343b48be204930e9)]
    fn rust_343b48be204930e9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343b48be204930e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343b48be204930e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343B48BE204930E9,
        GROUP_NAME,
        "count_rust_a_s_img_s_343b48be204930e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343b48be204930e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343b48be204930e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343b48be204930e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343b48be204930e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343b48be204930e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343b48be204930e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343b48be204930e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343b48be204930e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343b48be204930e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343b48be204930e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343b48be204930e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343b48be204930e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343b48be204930e9)]
    fn reference_343b48be204930e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343b48be204930e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dae768d206aece3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAE768D206AECE3C,
        GROUP_NAME,
        "count_pcre_address_w_2_15_dae768d206aece3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dae768d206aece3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dae768d206aece3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dae768d206aece3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dae768d206aece3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dae768d206aece3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dae768d206aece3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dae768d206aece3c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dae768d206aece3c)]
    #[bench::space_run(args = (8usize), setup = setup_native_dae768d206aece3c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dae768d206aece3c)]
    #[bench::alternating(args = (10usize), setup = setup_native_dae768d206aece3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dae768d206aece3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dae768d206aece3c)]
    fn native_dae768d206aece3c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dae768d206aece3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dae768d206aece3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAE768D206AECE3C,
        GROUP_NAME,
        "count_rust_address_w_2_15_dae768d206aece3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dae768d206aece3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dae768d206aece3c)]
    fn rust_dae768d206aece3c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dae768d206aece3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dae768d206aece3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAE768D206AECE3C,
        GROUP_NAME,
        "count_rust_address_w_2_15_dae768d206aece3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dae768d206aece3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dae768d206aece3c)]
    fn reference_dae768d206aece3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dae768d206aece3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b7849751912aed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2B7849751912AED4, GROUP_NAME, "count_pcre_0_9_2b7849751912aed4")]
    #[bench::empty(args = (0usize), setup = setup_native_2b7849751912aed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b7849751912aed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b7849751912aed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b7849751912aed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b7849751912aed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b7849751912aed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b7849751912aed4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b7849751912aed4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b7849751912aed4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b7849751912aed4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b7849751912aed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b7849751912aed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b7849751912aed4)]
    fn native_2b7849751912aed4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b7849751912aed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b7849751912aed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2B7849751912AED4, GROUP_NAME, "count_rust_0_9_2b7849751912aed4")]
    #[bench::empty(args = (0usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b7849751912aed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b7849751912aed4)]
    fn rust_2b7849751912aed4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b7849751912aed4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b7849751912aed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B7849751912AED4,
        GROUP_NAME,
        "count_rust_0_9_2b7849751912aed4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b7849751912aed4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b7849751912aed4)]
    fn reference_2b7849751912aed4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b7849751912aed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c29993026d52f84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C29993026D52F84E,
        GROUP_NAME,
        "count_rust_p_s_https_s_c29993026d52f84e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c29993026d52f84e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c29993026d52f84e)]
    fn rust_c29993026d52f84e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c29993026d52f84e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c29993026d52f84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C29993026D52F84E,
        GROUP_NAME,
        "count_rust_p_s_https_s_c29993026d52f84e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c29993026d52f84e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c29993026d52f84e)]
    fn reference_c29993026d52f84e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c29993026d52f84e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c37ba3822548fba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C37BA3822548FBA4,
        GROUP_NAME,
        "count_pcre_a_za_z_q_c37ba3822548fba4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c37ba3822548fba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c37ba3822548fba4)]
    fn native_c37ba3822548fba4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c37ba3822548fba4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c37ba3822548fba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C37BA3822548FBA4,
        GROUP_NAME,
        "count_rust_a_za_z_q_c37ba3822548fba4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c37ba3822548fba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c37ba3822548fba4)]
    fn rust_c37ba3822548fba4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c37ba3822548fba4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c37ba3822548fba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C37BA3822548FBA4,
        GROUP_NAME,
        "count_rust_a_za_z_q_c37ba3822548fba4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c37ba3822548fba4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c37ba3822548fba4)]
    fn reference_c37ba3822548fba4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c37ba3822548fba4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70d5d20aa77461bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70D5D20AA77461BD,
        GROUP_NAME,
        "count_pcre_a_z_0_9_70d5d20aa77461bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70d5d20aa77461bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70d5d20aa77461bd)]
    fn native_70d5d20aa77461bd(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70d5d20aa77461bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70d5d20aa77461bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70D5D20AA77461BD,
        GROUP_NAME,
        "count_rust_a_z_0_9_70d5d20aa77461bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70d5d20aa77461bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70d5d20aa77461bd)]
    fn rust_70d5d20aa77461bd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70d5d20aa77461bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70d5d20aa77461bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70D5D20AA77461BD,
        GROUP_NAME,
        "count_rust_a_z_0_9_70d5d20aa77461bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70d5d20aa77461bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70d5d20aa77461bd)]
    fn reference_70d5d20aa77461bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70d5d20aa77461bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37d1557e88699306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37D1557E88699306,
        GROUP_NAME,
        "count_pcre_a_z_d_d_37d1557e88699306"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37d1557e88699306)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37d1557e88699306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37d1557e88699306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37d1557e88699306)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37d1557e88699306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37d1557e88699306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37d1557e88699306)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37d1557e88699306)]
    #[bench::space_run(args = (8usize), setup = setup_native_37d1557e88699306)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37d1557e88699306)]
    #[bench::alternating(args = (10usize), setup = setup_native_37d1557e88699306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37d1557e88699306)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37d1557e88699306)]
    fn native_37d1557e88699306(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37d1557e88699306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37d1557e88699306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37D1557E88699306,
        GROUP_NAME,
        "count_rust_a_z_d_d_37d1557e88699306"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37d1557e88699306)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37d1557e88699306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37d1557e88699306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37d1557e88699306)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37d1557e88699306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37d1557e88699306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37d1557e88699306)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37d1557e88699306)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37d1557e88699306)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37d1557e88699306)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37d1557e88699306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37d1557e88699306)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37d1557e88699306)]
    fn rust_37d1557e88699306(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37d1557e88699306"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37d1557e88699306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37D1557E88699306,
        GROUP_NAME,
        "count_rust_a_z_d_d_37d1557e88699306"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37d1557e88699306)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37d1557e88699306)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37d1557e88699306)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37d1557e88699306)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37d1557e88699306)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37d1557e88699306)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37d1557e88699306)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37d1557e88699306)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37d1557e88699306)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37d1557e88699306)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37d1557e88699306)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37d1557e88699306)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37d1557e88699306)]
    fn reference_37d1557e88699306(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37d1557e88699306"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51e98e770c0dfebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_51E98E770C0DFEBF, GROUP_NAME, "count_pcre_s_s_51e98e770c0dfebf")]
    #[bench::empty(args = (0usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::space_run(args = (8usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::alternating(args = (10usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51e98e770c0dfebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51e98e770c0dfebf)]
    fn native_51e98e770c0dfebf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51e98e770c0dfebf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51e98e770c0dfebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_51E98E770C0DFEBF, GROUP_NAME, "count_rust_s_s_51e98e770c0dfebf")]
    #[bench::empty(args = (0usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51e98e770c0dfebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51e98e770c0dfebf)]
    fn rust_51e98e770c0dfebf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51e98e770c0dfebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51e98e770c0dfebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51E98E770C0DFEBF,
        GROUP_NAME,
        "count_rust_s_s_51e98e770c0dfebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51e98e770c0dfebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51e98e770c0dfebf)]
    fn reference_51e98e770c0dfebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51e98e770c0dfebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34aff844be561b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34AFF844BE561B5B,
        GROUP_NAME,
        "count_pcre_w_d_d_34aff844be561b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34aff844be561b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34aff844be561b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34aff844be561b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34aff844be561b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34aff844be561b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34aff844be561b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34aff844be561b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34aff844be561b5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_34aff844be561b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34aff844be561b5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_34aff844be561b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34aff844be561b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34aff844be561b5b)]
    fn native_34aff844be561b5b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34aff844be561b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34aff844be561b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34AFF844BE561B5B, GROUP_NAME, "count_rust_w_d_d_34aff844be561b5b")]
    #[bench::empty(args = (0usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34aff844be561b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34aff844be561b5b)]
    fn rust_34aff844be561b5b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34aff844be561b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34aff844be561b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34AFF844BE561B5B,
        GROUP_NAME,
        "count_rust_w_d_d_34aff844be561b5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34aff844be561b5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34aff844be561b5b)]
    fn reference_34aff844be561b5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34aff844be561b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_490ba501e43885f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_490BA501E43885F8, GROUP_NAME, "count_pcre_s_s_490ba501e43885f8")]
    #[bench::empty(args = (0usize), setup = setup_native_490ba501e43885f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_490ba501e43885f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_490ba501e43885f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_490ba501e43885f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_490ba501e43885f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_490ba501e43885f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_490ba501e43885f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_490ba501e43885f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_490ba501e43885f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_490ba501e43885f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_490ba501e43885f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_490ba501e43885f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_490ba501e43885f8)]
    fn native_490ba501e43885f8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_490ba501e43885f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_490ba501e43885f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_490BA501E43885F8, GROUP_NAME, "count_rust_s_s_490ba501e43885f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_490ba501e43885f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_490ba501e43885f8)]
    fn rust_490ba501e43885f8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_490ba501e43885f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_490ba501e43885f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_490BA501E43885F8,
        GROUP_NAME,
        "count_rust_s_s_490ba501e43885f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_490ba501e43885f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_490ba501e43885f8)]
    fn reference_490ba501e43885f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_490ba501e43885f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1445b1f0594581a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1445B1F0594581A6,
        GROUP_NAME,
        "count_pcre_a_z_s_0_1445b1f0594581a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1445b1f0594581a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1445b1f0594581a6)]
    fn native_1445b1f0594581a6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1445b1f0594581a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1445b1f0594581a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1445B1F0594581A6,
        GROUP_NAME,
        "count_rust_a_z_s_0_1445b1f0594581a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1445b1f0594581a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1445b1f0594581a6)]
    fn rust_1445b1f0594581a6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1445b1f0594581a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1445b1f0594581a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1445B1F0594581A6,
        GROUP_NAME,
        "count_rust_a_z_s_0_1445b1f0594581a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1445b1f0594581a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1445b1f0594581a6)]
    fn reference_1445b1f0594581a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1445b1f0594581a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f40cb6d41e161e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F40CB6D41E161E19, GROUP_NAME, "count_pcre_w_s_f40cb6d41e161e19")]
    #[bench::empty(args = (0usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::space_run(args = (8usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::alternating(args = (10usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f40cb6d41e161e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f40cb6d41e161e19)]
    fn native_f40cb6d41e161e19(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f40cb6d41e161e19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f40cb6d41e161e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F40CB6D41E161E19, GROUP_NAME, "count_rust_w_s_f40cb6d41e161e19")]
    #[bench::empty(args = (0usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f40cb6d41e161e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f40cb6d41e161e19)]
    fn rust_f40cb6d41e161e19(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f40cb6d41e161e19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f40cb6d41e161e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F40CB6D41E161E19,
        GROUP_NAME,
        "count_rust_w_s_f40cb6d41e161e19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f40cb6d41e161e19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f40cb6d41e161e19)]
    fn reference_f40cb6d41e161e19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f40cb6d41e161e19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_709fb4a968ec637a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_709FB4A968EC637A, GROUP_NAME, "count_pcre_0_9_709fb4a968ec637a")]
    #[bench::empty(args = (0usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::space_run(args = (8usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::alternating(args = (10usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_709fb4a968ec637a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_709fb4a968ec637a)]
    fn native_709fb4a968ec637a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_709fb4a968ec637a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_709fb4a968ec637a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_709FB4A968EC637A, GROUP_NAME, "count_rust_0_9_709fb4a968ec637a")]
    #[bench::empty(args = (0usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_709fb4a968ec637a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_709fb4a968ec637a)]
    fn rust_709fb4a968ec637a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_709fb4a968ec637a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_709fb4a968ec637a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_709FB4A968EC637A,
        GROUP_NAME,
        "count_rust_0_9_709fb4a968ec637a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_709fb4a968ec637a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_709fb4a968ec637a)]
    fn reference_709fb4a968ec637a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_709fb4a968ec637a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18f5a07747dbd3bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18F5A07747DBD3BD,
        GROUP_NAME,
        "count_pcre_d_4_d_1_18f5a07747dbd3bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18f5a07747dbd3bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18f5a07747dbd3bd)]
    fn native_18f5a07747dbd3bd(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18f5a07747dbd3bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18f5a07747dbd3bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18F5A07747DBD3BD,
        GROUP_NAME,
        "count_rust_d_4_d_1_18f5a07747dbd3bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18f5a07747dbd3bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18f5a07747dbd3bd)]
    fn rust_18f5a07747dbd3bd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18f5a07747dbd3bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18f5a07747dbd3bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18F5A07747DBD3BD,
        GROUP_NAME,
        "count_rust_d_4_d_1_18f5a07747dbd3bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18f5a07747dbd3bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18f5a07747dbd3bd)]
    fn reference_18f5a07747dbd3bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18f5a07747dbd3bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15a6b960217d1d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15A6B960217D1D8D,
        GROUP_NAME,
        "count_pcre_pattern_15a6b960217d1d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15a6b960217d1d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15a6b960217d1d8d)]
    fn native_15a6b960217d1d8d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15a6b960217d1d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15a6b960217d1d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15A6B960217D1D8D,
        GROUP_NAME,
        "count_rust_pattern_15a6b960217d1d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15a6b960217d1d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15a6b960217d1d8d)]
    fn rust_15a6b960217d1d8d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15a6b960217d1d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15a6b960217d1d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15A6B960217D1D8D,
        GROUP_NAME,
        "count_rust_pattern_15a6b960217d1d8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15a6b960217d1d8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15a6b960217d1d8d)]
    fn reference_15a6b960217d1d8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15a6b960217d1d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c5d834847aed879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C5D834847AED879,
        GROUP_NAME,
        "count_pcre_s_0_9a_z_9c5d834847aed879"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c5d834847aed879)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c5d834847aed879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c5d834847aed879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c5d834847aed879)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c5d834847aed879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c5d834847aed879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c5d834847aed879)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c5d834847aed879)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c5d834847aed879)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c5d834847aed879)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c5d834847aed879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c5d834847aed879)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c5d834847aed879)]
    fn native_9c5d834847aed879(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c5d834847aed879"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c5d834847aed879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C5D834847AED879,
        GROUP_NAME,
        "count_rust_s_0_9a_z_9c5d834847aed879"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c5d834847aed879)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c5d834847aed879)]
    fn rust_9c5d834847aed879(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c5d834847aed879"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c5d834847aed879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C5D834847AED879,
        GROUP_NAME,
        "count_rust_s_0_9a_z_9c5d834847aed879"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c5d834847aed879)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c5d834847aed879)]
    fn reference_9c5d834847aed879(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c5d834847aed879"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23cfe77806f7ccf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23CFE77806F7CCF6,
        GROUP_NAME,
        "count_pcre_w_www_a_z0_23cfe77806f7ccf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23cfe77806f7ccf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23cfe77806f7ccf6)]
    fn native_23cfe77806f7ccf6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23cfe77806f7ccf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23cfe77806f7ccf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23CFE77806F7CCF6,
        GROUP_NAME,
        "count_rust_w_www_a_z0_23cfe77806f7ccf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23cfe77806f7ccf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23cfe77806f7ccf6)]
    fn rust_23cfe77806f7ccf6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23cfe77806f7ccf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23cfe77806f7ccf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23CFE77806F7CCF6,
        GROUP_NAME,
        "count_rust_w_www_a_z0_23cfe77806f7ccf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23cfe77806f7ccf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23cfe77806f7ccf6)]
    fn reference_23cfe77806f7ccf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23cfe77806f7ccf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae8b2137e3dd2a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE8B2137E3DD2A1C,
        GROUP_NAME,
        "count_pcre_rr_d_aabb_d_ae8b2137e3dd2a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae8b2137e3dd2a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae8b2137e3dd2a1c)]
    fn native_ae8b2137e3dd2a1c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae8b2137e3dd2a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae8b2137e3dd2a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE8B2137E3DD2A1C,
        GROUP_NAME,
        "count_rust_rr_d_aabb_d_ae8b2137e3dd2a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae8b2137e3dd2a1c)]
    fn rust_ae8b2137e3dd2a1c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae8b2137e3dd2a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae8b2137e3dd2a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE8B2137E3DD2A1C,
        GROUP_NAME,
        "count_rust_rr_d_aabb_d_ae8b2137e3dd2a1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae8b2137e3dd2a1c)]
    fn reference_ae8b2137e3dd2a1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae8b2137e3dd2a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b9193f3fd22fd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B9193F3FD22FD37,
        GROUP_NAME,
        "count_rust_i_proc_s_r_9b9193f3fd22fd37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b9193f3fd22fd37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b9193f3fd22fd37)]
    fn rust_9b9193f3fd22fd37(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b9193f3fd22fd37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b9193f3fd22fd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B9193F3FD22FD37,
        GROUP_NAME,
        "count_rust_i_proc_s_r_9b9193f3fd22fd37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b9193f3fd22fd37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b9193f3fd22fd37)]
    fn reference_9b9193f3fd22fd37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b9193f3fd22fd37"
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
                criterion::BenchmarkId::new(NATIVE_95AC99724B06480D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95ac99724b06480d(regime);
                    bencher.iter(|| native_95ac99724b06480d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95AC99724B06480D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95ac99724b06480d(regime);
                    bencher.iter(|| rust_95ac99724b06480d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95AC99724B06480D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95ac99724b06480d(regime);
                    bencher.iter(|| reference_95ac99724b06480d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54003FB7092F00BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54003fb7092f00ba(regime);
                    bencher.iter(|| native_54003fb7092f00ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54003FB7092F00BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54003fb7092f00ba(regime);
                    bencher.iter(|| rust_54003fb7092f00ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54003FB7092F00BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54003fb7092f00ba(regime);
                    bencher.iter(|| reference_54003fb7092f00ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_698CA841EEADFA43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_698ca841eeadfa43(regime);
                    bencher.iter(|| native_698ca841eeadfa43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698CA841EEADFA43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698ca841eeadfa43(regime);
                    bencher.iter(|| rust_698ca841eeadfa43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698CA841EEADFA43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698ca841eeadfa43(regime);
                    bencher.iter(|| reference_698ca841eeadfa43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C0591877678050F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c0591877678050f(regime);
                    bencher.iter(|| rust_6c0591877678050f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C0591877678050F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c0591877678050f(regime);
                    bencher.iter(|| reference_6c0591877678050f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6CBF73F44DB9702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6cbf73f44db9702(regime);
                    bencher.iter(|| native_c6cbf73f44db9702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6CBF73F44DB9702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6cbf73f44db9702(regime);
                    bencher.iter(|| rust_c6cbf73f44db9702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6CBF73F44DB9702.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6cbf73f44db9702(regime);
                    bencher.iter(|| reference_c6cbf73f44db9702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48651CE7F5D703C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48651ce7f5d703c8(regime);
                    bencher.iter(|| native_48651ce7f5d703c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48651CE7F5D703C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48651ce7f5d703c8(regime);
                    bencher.iter(|| rust_48651ce7f5d703c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48651CE7F5D703C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48651ce7f5d703c8(regime);
                    bencher.iter(|| reference_48651ce7f5d703c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD4829F965686754.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad4829f965686754(regime);
                    bencher.iter(|| rust_ad4829f965686754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD4829F965686754.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad4829f965686754(regime);
                    bencher.iter(|| reference_ad4829f965686754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFE6FFE934AD35B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efe6ffe934ad35b0(regime);
                    bencher.iter(|| native_efe6ffe934ad35b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFE6FFE934AD35B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efe6ffe934ad35b0(regime);
                    bencher.iter(|| rust_efe6ffe934ad35b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFE6FFE934AD35B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efe6ffe934ad35b0(regime);
                    bencher.iter(|| reference_efe6ffe934ad35b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3AEE33F610E97CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3aee33f610e97ce(regime);
                    bencher.iter(|| native_d3aee33f610e97ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3AEE33F610E97CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3aee33f610e97ce(regime);
                    bencher.iter(|| rust_d3aee33f610e97ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3AEE33F610E97CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3aee33f610e97ce(regime);
                    bencher.iter(|| reference_d3aee33f610e97ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F85D408167BE57E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f85d408167be57e3(regime);
                    bencher.iter(|| native_f85d408167be57e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F85D408167BE57E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f85d408167be57e3(regime);
                    bencher.iter(|| rust_f85d408167be57e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F85D408167BE57E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f85d408167be57e3(regime);
                    bencher.iter(|| reference_f85d408167be57e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BE8BEB33AE4B84A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8be8beb33ae4b84a(regime);
                    bencher.iter(|| native_8be8beb33ae4b84a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BE8BEB33AE4B84A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8be8beb33ae4b84a(regime);
                    bencher.iter(|| rust_8be8beb33ae4b84a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BE8BEB33AE4B84A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8be8beb33ae4b84a(regime);
                    bencher.iter(|| reference_8be8beb33ae4b84a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65ABCAC7B99462DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65abcac7b99462dd(regime);
                    bencher.iter(|| native_65abcac7b99462dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65ABCAC7B99462DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65abcac7b99462dd(regime);
                    bencher.iter(|| rust_65abcac7b99462dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65ABCAC7B99462DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65abcac7b99462dd(regime);
                    bencher.iter(|| reference_65abcac7b99462dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAA4CCE4B8D8B0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baa4cce4b8d8b0cf(regime);
                    bencher.iter(|| native_baa4cce4b8d8b0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAA4CCE4B8D8B0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baa4cce4b8d8b0cf(regime);
                    bencher.iter(|| rust_baa4cce4b8d8b0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAA4CCE4B8D8B0CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baa4cce4b8d8b0cf(regime);
                    bencher.iter(|| reference_baa4cce4b8d8b0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_343B48BE204930E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_343b48be204930e9(regime);
                    bencher.iter(|| native_343b48be204930e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343B48BE204930E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343b48be204930e9(regime);
                    bencher.iter(|| rust_343b48be204930e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343B48BE204930E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343b48be204930e9(regime);
                    bencher.iter(|| reference_343b48be204930e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAE768D206AECE3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dae768d206aece3c(regime);
                    bencher.iter(|| native_dae768d206aece3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAE768D206AECE3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dae768d206aece3c(regime);
                    bencher.iter(|| rust_dae768d206aece3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAE768D206AECE3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dae768d206aece3c(regime);
                    bencher.iter(|| reference_dae768d206aece3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B7849751912AED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b7849751912aed4(regime);
                    bencher.iter(|| native_2b7849751912aed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B7849751912AED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b7849751912aed4(regime);
                    bencher.iter(|| rust_2b7849751912aed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B7849751912AED4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b7849751912aed4(regime);
                    bencher.iter(|| reference_2b7849751912aed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C29993026D52F84E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c29993026d52f84e(regime);
                    bencher.iter(|| rust_c29993026d52f84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C29993026D52F84E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c29993026d52f84e(regime);
                    bencher.iter(|| reference_c29993026d52f84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C37BA3822548FBA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c37ba3822548fba4(regime);
                    bencher.iter(|| native_c37ba3822548fba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C37BA3822548FBA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c37ba3822548fba4(regime);
                    bencher.iter(|| rust_c37ba3822548fba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C37BA3822548FBA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c37ba3822548fba4(regime);
                    bencher.iter(|| reference_c37ba3822548fba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70D5D20AA77461BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70d5d20aa77461bd(regime);
                    bencher.iter(|| native_70d5d20aa77461bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70D5D20AA77461BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70d5d20aa77461bd(regime);
                    bencher.iter(|| rust_70d5d20aa77461bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70D5D20AA77461BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70d5d20aa77461bd(regime);
                    bencher.iter(|| reference_70d5d20aa77461bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37D1557E88699306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37d1557e88699306(regime);
                    bencher.iter(|| native_37d1557e88699306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37D1557E88699306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37d1557e88699306(regime);
                    bencher.iter(|| rust_37d1557e88699306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37D1557E88699306.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37d1557e88699306(regime);
                    bencher.iter(|| reference_37d1557e88699306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51E98E770C0DFEBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51e98e770c0dfebf(regime);
                    bencher.iter(|| native_51e98e770c0dfebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51E98E770C0DFEBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51e98e770c0dfebf(regime);
                    bencher.iter(|| rust_51e98e770c0dfebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51E98E770C0DFEBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51e98e770c0dfebf(regime);
                    bencher.iter(|| reference_51e98e770c0dfebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34AFF844BE561B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34aff844be561b5b(regime);
                    bencher.iter(|| native_34aff844be561b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34AFF844BE561B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34aff844be561b5b(regime);
                    bencher.iter(|| rust_34aff844be561b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34AFF844BE561B5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34aff844be561b5b(regime);
                    bencher.iter(|| reference_34aff844be561b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_490BA501E43885F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_490ba501e43885f8(regime);
                    bencher.iter(|| native_490ba501e43885f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_490BA501E43885F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_490ba501e43885f8(regime);
                    bencher.iter(|| rust_490ba501e43885f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_490BA501E43885F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_490ba501e43885f8(regime);
                    bencher.iter(|| reference_490ba501e43885f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1445B1F0594581A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1445b1f0594581a6(regime);
                    bencher.iter(|| native_1445b1f0594581a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1445B1F0594581A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1445b1f0594581a6(regime);
                    bencher.iter(|| rust_1445b1f0594581a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1445B1F0594581A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1445b1f0594581a6(regime);
                    bencher.iter(|| reference_1445b1f0594581a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F40CB6D41E161E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f40cb6d41e161e19(regime);
                    bencher.iter(|| native_f40cb6d41e161e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F40CB6D41E161E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f40cb6d41e161e19(regime);
                    bencher.iter(|| rust_f40cb6d41e161e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F40CB6D41E161E19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f40cb6d41e161e19(regime);
                    bencher.iter(|| reference_f40cb6d41e161e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_709FB4A968EC637A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_709fb4a968ec637a(regime);
                    bencher.iter(|| native_709fb4a968ec637a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_709FB4A968EC637A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_709fb4a968ec637a(regime);
                    bencher.iter(|| rust_709fb4a968ec637a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_709FB4A968EC637A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_709fb4a968ec637a(regime);
                    bencher.iter(|| reference_709fb4a968ec637a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18F5A07747DBD3BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18f5a07747dbd3bd(regime);
                    bencher.iter(|| native_18f5a07747dbd3bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18F5A07747DBD3BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18f5a07747dbd3bd(regime);
                    bencher.iter(|| rust_18f5a07747dbd3bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18F5A07747DBD3BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18f5a07747dbd3bd(regime);
                    bencher.iter(|| reference_18f5a07747dbd3bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15A6B960217D1D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15a6b960217d1d8d(regime);
                    bencher.iter(|| native_15a6b960217d1d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15A6B960217D1D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15a6b960217d1d8d(regime);
                    bencher.iter(|| rust_15a6b960217d1d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15A6B960217D1D8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15a6b960217d1d8d(regime);
                    bencher.iter(|| reference_15a6b960217d1d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C5D834847AED879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c5d834847aed879(regime);
                    bencher.iter(|| native_9c5d834847aed879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C5D834847AED879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c5d834847aed879(regime);
                    bencher.iter(|| rust_9c5d834847aed879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C5D834847AED879.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c5d834847aed879(regime);
                    bencher.iter(|| reference_9c5d834847aed879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23CFE77806F7CCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23cfe77806f7ccf6(regime);
                    bencher.iter(|| native_23cfe77806f7ccf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23CFE77806F7CCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23cfe77806f7ccf6(regime);
                    bencher.iter(|| rust_23cfe77806f7ccf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23CFE77806F7CCF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23cfe77806f7ccf6(regime);
                    bencher.iter(|| reference_23cfe77806f7ccf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE8B2137E3DD2A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae8b2137e3dd2a1c(regime);
                    bencher.iter(|| native_ae8b2137e3dd2a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE8B2137E3DD2A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae8b2137e3dd2a1c(regime);
                    bencher.iter(|| rust_ae8b2137e3dd2a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE8B2137E3DD2A1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae8b2137e3dd2a1c(regime);
                    bencher.iter(|| reference_ae8b2137e3dd2a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B9193F3FD22FD37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b9193f3fd22fd37(regime);
                    bencher.iter(|| rust_9b9193f3fd22fd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B9193F3FD22FD37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b9193f3fd22fd37(regime);
                    bencher.iter(|| reference_9b9193f3fd22fd37(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_95AC99724B06480D , RUST_95AC99724B06480D , REFERENCE_95AC99724B06480D , NATIVE_54003FB7092F00BA , RUST_54003FB7092F00BA , REFERENCE_54003FB7092F00BA , NATIVE_698CA841EEADFA43 , RUST_698CA841EEADFA43 , REFERENCE_698CA841EEADFA43 , RUST_6C0591877678050F , REFERENCE_6C0591877678050F , NATIVE_C6CBF73F44DB9702 , RUST_C6CBF73F44DB9702 , REFERENCE_C6CBF73F44DB9702 , NATIVE_48651CE7F5D703C8 , RUST_48651CE7F5D703C8 , REFERENCE_48651CE7F5D703C8 , RUST_AD4829F965686754 , REFERENCE_AD4829F965686754 , NATIVE_EFE6FFE934AD35B0 , RUST_EFE6FFE934AD35B0 , REFERENCE_EFE6FFE934AD35B0 , NATIVE_D3AEE33F610E97CE , RUST_D3AEE33F610E97CE , REFERENCE_D3AEE33F610E97CE , NATIVE_F85D408167BE57E3 , RUST_F85D408167BE57E3 , REFERENCE_F85D408167BE57E3 , NATIVE_8BE8BEB33AE4B84A , RUST_8BE8BEB33AE4B84A , REFERENCE_8BE8BEB33AE4B84A , NATIVE_65ABCAC7B99462DD , RUST_65ABCAC7B99462DD , REFERENCE_65ABCAC7B99462DD , NATIVE_BAA4CCE4B8D8B0CF , RUST_BAA4CCE4B8D8B0CF , REFERENCE_BAA4CCE4B8D8B0CF , NATIVE_343B48BE204930E9 , RUST_343B48BE204930E9 , REFERENCE_343B48BE204930E9 , NATIVE_DAE768D206AECE3C , RUST_DAE768D206AECE3C , REFERENCE_DAE768D206AECE3C , NATIVE_2B7849751912AED4 , RUST_2B7849751912AED4 , REFERENCE_2B7849751912AED4 , RUST_C29993026D52F84E , REFERENCE_C29993026D52F84E , NATIVE_C37BA3822548FBA4 , RUST_C37BA3822548FBA4 , REFERENCE_C37BA3822548FBA4 , NATIVE_70D5D20AA77461BD , RUST_70D5D20AA77461BD , REFERENCE_70D5D20AA77461BD , NATIVE_37D1557E88699306 , RUST_37D1557E88699306 , REFERENCE_37D1557E88699306 , NATIVE_51E98E770C0DFEBF , RUST_51E98E770C0DFEBF , REFERENCE_51E98E770C0DFEBF , NATIVE_34AFF844BE561B5B , RUST_34AFF844BE561B5B , REFERENCE_34AFF844BE561B5B , NATIVE_490BA501E43885F8 , RUST_490BA501E43885F8 , REFERENCE_490BA501E43885F8 , NATIVE_1445B1F0594581A6 , RUST_1445B1F0594581A6 , REFERENCE_1445B1F0594581A6 , NATIVE_F40CB6D41E161E19 , RUST_F40CB6D41E161E19 , REFERENCE_F40CB6D41E161E19 , NATIVE_709FB4A968EC637A , RUST_709FB4A968EC637A , REFERENCE_709FB4A968EC637A , NATIVE_18F5A07747DBD3BD , RUST_18F5A07747DBD3BD , REFERENCE_18F5A07747DBD3BD , NATIVE_15A6B960217D1D8D , RUST_15A6B960217D1D8D , REFERENCE_15A6B960217D1D8D , NATIVE_9C5D834847AED879 , RUST_9C5D834847AED879 , REFERENCE_9C5D834847AED879 , NATIVE_23CFE77806F7CCF6 , RUST_23CFE77806F7CCF6 , REFERENCE_23CFE77806F7CCF6 , NATIVE_AE8B2137E3DD2A1C , RUST_AE8B2137E3DD2A1C , REFERENCE_AE8B2137E3DD2A1C , RUST_9B9193F3FD22FD37 , REFERENCE_9B9193F3FD22FD37] , } , } ,);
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
