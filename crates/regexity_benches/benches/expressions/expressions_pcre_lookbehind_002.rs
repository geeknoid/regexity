//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookbehind_002";
regexity::regex!(Native0, "(?<=^/maps/d/)\\w+$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native4, "(?<=^|;)get([^;]+?)Attribute(;|$)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?<=^|[\\s(])starts with(?=[\\s(])|(?<=^|[\\s(])ends with(?=[\\s(])|(?<=^|[\\s(])contains(?=[\\s(])|(?<=^|[\\s(])matches(?=[\\s(])|(?<=^|[\\s(])not in(?=[\\s(])|(?<=^|[\\s(])not(?=[\\s(])|(?<=^|[\\s(])xor(?=[\\s(])|(?<=^|[\\s(])and(?=[\\s(])|\\=\\=\\=|\\!\\=\\=|(?<=^|[\\s(])or(?=[\\s(])|\\|\\||&&|\\=\\=|\\!\\=|\\>\\=|\\<\\=|(?<=^|[\\s(])in(?=[\\s(])|\\.\\.|\\*\\*|\\<\\<|\\>\\>|\\!|\\||\\^|&|\\<|\\>|\\+|\\-|~|\\*|\\/|%",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?<=^|\\s|,|\\(|\\[|\\{)(nil)(?=(\\s|,|\\)|\\]|\\}|\\^))",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?<=^|\\s|,|\\(|\\[|\\{)(true|false)(?=(\\s|,|\\)|\\]|\\}|\\^))",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?<=^|\\s|\\(|\\[|\\{)(if(-[-\\p{Ll}\\?]*)?|when(-[-\\p{Ll}]*)?|for(-[-\\p{Ll}]*)?|cond|do|let(-[-\\p{Ll}\\?]*)?|binding|loop|recur|fn|throw[\\p{Ll}\\-]*|try|catch|finally|([\\p{Ll}]*case))(?=(\\s|\\)|\\]|\\}))",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?<=^|\\s|\\(|\\[|\\{)(declare-?|(in-)?ns|import|use|require|load|compile|(def(?!ault)[\\p{Ll}\\-]*))(?=(\\s|\\)|\\]|\\}))",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?<=^|\\s|\\(|\\[|\\{):[\\w\\#\\.\\-\\_\\:\\+\\=\\>\\<\\/\\!\\?\\*]+(?=(\\s|\\)|\\]|\\}|\\,))",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?<=Your ticket has been (?:approved|rejected) by \\{ eval \\{ )\\$Approval->OwnerObj->Name",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<=active|action)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<={).*?(?=})", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<host>[!-~]{1,255}) (?<ident>[!-~]{1,48}) (?<pid>[!-~]{1,128}) (?<msgid>[!-~]{1,32}) (?<extradata>(?:\\-|(?:\\[.*?(?<!\\\\)\\])))(?: (?<message>.+))?\\z",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)(?<![A-Za-z0-9_])(\\$|£|€|RM|MYR|USD|EUR|GBP)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)(?<!\\w)(RM|\\$|£|€|USD|EUR|GBP|MYR)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:\\s+(juta|bilion|trilion|ribu|million|billion|trillion|thousand))?\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+(?:trilion|triliun)\\b",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+miliar\\b",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+juta\\b",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+ribu\\b",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)T\\b",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)M\\b",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)K\\b",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)B\\b",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:[KMBT])?\\b",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)(?<=\\bsubmit|\\binteractive|\\bi)(\\s|/\\*.*?\\*/)*;",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, ":(?<!::)([a-zA-Z]\\w*)|([^:]+|.)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "[\\x80-\\xFF]|(?<!\\\\)\\\\(?:\\\\\\\\)*+(?-i:X|[pP][\\{CLMNPSZ]|x\\{[A-Fa-f0-9]{3})",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\?|((?<!:):[a-z0-9_]+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\b(?<!['’`])[a-z]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1277usize,
        id: "3d3c4d810aec2cce",
        pattern: "(?<=^/maps/d/)\\w+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^/maps/d/)\\w+$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1281usize,
        id: "4fc2dee1e6daf189",
        pattern: "(?<=^[\\s\\d\\p]*)\\bV\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 13: \\p{]} is not a recognized Unicode property"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^[\\s\\d\\p]*)\\bV\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1280usize,
        id: "7b11c1e1ff620a94",
        pattern: "(?<=^[\\s\\d\\p]*)\\bI\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 13: \\p{]} is not a recognized Unicode property"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^[\\s\\d\\p]*)\\bI\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1279usize,
        id: "ebe3a0e23f589893",
        pattern: "(?<=^[\\s\\d\\p]*)\\bD\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 13: \\p{]} is not a recognized Unicode property"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^[\\s\\d\\p]*)\\bD\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1285usize,
        id: "feadfc703d331ead",
        pattern: "(?<=^|;)get([^;]+?)Attribute(;|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Eloquent/Concerns/HasAttributes.php",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|;)get([^;]+?)Attribute(;|$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1286usize,
        id: "158b8d3b6472bbcc",
        pattern: "(?<=^|[\\s(])starts with(?=[\\s(])|(?<=^|[\\s(])ends with(?=[\\s(])|(?<=^|[\\s(])contains(?=[\\s(])|(?<=^|[\\s(])matches(?=[\\s(])|(?<=^|[\\s(])not in(?=[\\s(])|(?<=^|[\\s(])not(?=[\\s(])|(?<=^|[\\s(])xor(?=[\\s(])|(?<=^|[\\s(])and(?=[\\s(])|\\=\\=\\=|\\!\\=\\=|(?<=^|[\\s(])or(?=[\\s(])|\\|\\||&&|\\=\\=|\\!\\=|\\>\\=|\\<\\=|(?<=^|[\\s(])in(?=[\\s(])|\\.\\.|\\*\\*|\\<\\<|\\>\\>|\\!|\\||\\^|&|\\<|\\>|\\+|\\-|~|\\*|\\/|%",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/ExpressionLanguage/Lexer.php",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|[\\s(])starts with(?=[\\s(])|(?<=^|[\\s(])ends with(?=[\\s(])|(?<=^|[\\s(])contains(?=[\\s(])|(?<=^|[\\s(])matches(?=[\\s(])|(?<=^|[\\s(])not in(?=[\\s(])|(?<=^|[\\s(])not(?=[\\s(])|(?<=^|[\\s(])xor(?=[\\s(])|(?<=^|[\\s(])and(?=[\\s(])|\\=\\=\\=|\\!\\=\\=|(?<=^|[\\s(])or(?=[\\s(])|\\|\\||&&|\\=\\=|\\!\\=|\\>\\=|\\<\\=|(?<=^|[\\s(])in(?=[\\s(])|\\.\\.|\\*\\*|\\<\\<|\\>\\>|\\!|\\||\\^|&|\\<|\\>|\\+|\\-|~|\\*|\\/|%\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1292usize,
        id: "d9fe9a39ba4e8d07",
        pattern: "(?<=^|\\s|,|\\(|\\[|\\{)(nil)(?=(\\s|,|\\)|\\]|\\}|\\^))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\s|,|\\(|\\[|\\{)(nil)(?=(\\s|,|\\)|\\]|\\}|\\^))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1293usize,
        id: "6ec5ecd3b3635b89",
        pattern: "(?<=^|\\s|,|\\(|\\[|\\{)(true|false)(?=(\\s|,|\\)|\\]|\\}|\\^))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\s|,|\\(|\\[|\\{)(true|false)(?=(\\s|,|\\)|\\]|\\}|\\^))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1295usize,
        id: "955e4be8e42999df",
        pattern: "(?<=^|\\s|\\(|\\[|\\{)(if(-[-\\p{Ll}\\?]*)?|when(-[-\\p{Ll}]*)?|for(-[-\\p{Ll}]*)?|cond|do|let(-[-\\p{Ll}\\?]*)?|binding|loop|recur|fn|throw[\\p{Ll}\\-]*|try|catch|finally|([\\p{Ll}]*case))(?=(\\s|\\)|\\]|\\}))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\s|\\(|\\[|\\{)(if(-[-\\p{Ll}\\?]*)?|when(-[-\\p{Ll}]*)?|for(-[-\\p{Ll}]*)?|cond|do|let(-[-\\p{Ll}\\?]*)?|binding|loop|recur|fn|throw[\\p{Ll}\\-]*|try|catch|finally|([\\p{Ll}]*case))(?=(\\s|\\)|\\]|\\}))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1294usize,
        id: "c4c8cd060b6ee379",
        pattern: "(?<=^|\\s|\\(|\\[|\\{)(declare-?|(in-)?ns|import|use|require|load|compile|(def(?!ault)[\\p{Ll}\\-]*))(?=(\\s|\\)|\\]|\\}))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\s|\\(|\\[|\\{)(declare-?|(in-)?ns|import|use|require|load|compile|(def(?!ault)[\\p{Ll}\\-]*))(?=(\\s|\\)|\\]|\\}))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1296usize,
        id: "31023ea74f253671",
        pattern: "(?<=^|\\s|\\(|\\[|\\{):[\\w\\#\\.\\-\\_\\:\\+\\=\\>\\<\\/\\!\\?\\*]+(?=(\\s|\\)|\\]|\\}|\\,))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\s|\\(|\\[|\\{):[\\w\\#\\.\\-\\_\\:\\+\\=\\>\\<\\/\\!\\?\\*]+(?=(\\s|\\)|\\]|\\}|\\,))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1236usize,
        id: "f0ea26f368712197",
        pattern: "(?<=Your ticket has been (?:approved|rejected) by \\{ eval \\{ )\\$Approval->OwnerObj->Name",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Migrate/Incremental.pm",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=Your ticket has been (?:approved|rejected) by \\{ eval \\{ )\\$Approval->OwnerObj->Name\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1297usize,
        id: "65bea4b212e253a8",
        pattern: "(?<=active|action)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/tools/releaser/lib/releaser.rb",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=active|action)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1305usize,
        id: "7ac01ebf92bdf42a",
        pattern: "(?<={).*?(?=})",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/ResourceRegistrar.php",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<={).*?(?=})\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1325usize,
        id: "84be7cb3c0cd4d4a",
        pattern: "(?<host>[!-~]{1,255}) (?<ident>[!-~]{1,48}) (?<pid>[!-~]{1,128}) (?<msgid>[!-~]{1,32}) (?<extradata>(?:\\-|(?:\\[.*?(?<!\\\\)\\])))(?: (?<message>.+))?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<host>[!-~]{1,255}) (?<ident>[!-~]{1,48}) (?<pid>[!-~]{1,128}) (?<msgid>[!-~]{1,32}) (?<extradata>(?:\\-|(?:\\[.*?(?<!\\\\)\\])))(?: (?<message>.+))?\\z\n                                                                                                                      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 14827usize,
        id: "df6782832211a862",
        pattern: "(?i)(?<![A-Za-z0-9_])(\\$|£|€|RM|MYR|USD|EUR|GBP)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L546",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<![A-Za-z0-9_])(\\$|£|€|RM|MYR|USD|EUR|GBP)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 14780usize,
        id: "c5cca417b59dc4b2",
        pattern: "(?i)(?<!\\w)(RM|\\$|£|€|USD|EUR|GBP|MYR)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:\\s+(juta|bilion|trilion|ribu|million|billion|trillion|thousand))?\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L88",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|\\$|£|€|USD|EUR|GBP|MYR)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:\\s+(juta|bilion|trilion|ribu|million|billion|trillion|thousand))?\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 14772usize,
        id: "b857b461149abc8b",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+(?:trilion|triliun)\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L66",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+(?:trilion|triliun)\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 14774usize,
        id: "4b242c4c143a84e3",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+miliar\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L72",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+miliar\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 14776usize,
        id: "7689c40378c42283",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+juta\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L78",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+juta\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 14777usize,
        id: "d0c475d9fb8e6cd9",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+ribu\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L81",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)\\s+ribu\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 14771usize,
        id: "1f1b88b7cf0854df",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)T\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L63",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)T\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 14775usize,
        id: "467395b75449c9a4",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)M\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L75",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)M\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 14770usize,
        id: "5942efb75f5cc2f6",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)K\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L60",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)K\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 14773usize,
        id: "a54f62b789e5c969",
        pattern: "(?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)B\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L69",
        dialect: "pcre",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|\\$|£|€|USD|EUR|GBP|MYR|IDR)(?:\\s?)(\\d+(?:\\.\\d+)?)B\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 14828usize,
        id: "5126a892cdeb50eb",
        pattern: "(?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L589",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 14820usize,
        id: "e61a3ecca2822bcc",
        pattern: "(?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:[KMBT])?\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L117",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<!\\w)(RM|Rp|USD|EUR|GBP|MYR|IDR|\\$|£|€)(?:\\s?)([\\d,]+(?:[\\.,]\\d{1,2})?)(?:[KMBT])?\\b\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1451usize,
        id: "b76d9bb6afb971a6",
        pattern: "(?i)(?<=\\bsubmit|\\binteractive|\\bi)(\\s|/\\*.*?\\*/)*;",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?<=\\bsubmit|\\binteractive|\\bi)(\\s|/\\*.*?\\*/)*;\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 3712usize,
        id: "a37a5b557c6cf480",
        pattern: ":(?<!::)([a-zA-Z]\\w*)|([^:]+|.)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/arel/visitors/to_sql.rb",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    :(?<!::)([a-zA-Z]\\w*)|([^:]+|.)\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 5843usize,
        id: "197cab165b0cfbbe",
        pattern: "[\\x80-\\xFF]|(?<!\\\\)\\\\(?:\\\\\\\\)*+(?-i:X|[pP][\\{CLMNPSZ]|x\\{[A-Fa-f0-9]{3})",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/RouteCompiler.php",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\x80-\\xFF]|(?<!\\\\)\\\\(?:\\\\\\\\)*+(?-i:X|[pP][\\{CLMNPSZ]|x\\{[A-Fa-f0-9]{3})\n                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 6940usize,
        id: "075328ae6ed9d56e",
        pattern: "\\?|((?<!:):[a-z0-9_]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Profiling/Twig/DoctrineExtension.php",
        dialect: "pcre",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\?|((?<!:):[a-z0-9_]+)\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7616usize,
        id: "57e7565eee990bdc",
        pattern: "\\b(?<!['’`])[a-z]",
        engine: "Ruby Onigmo",
        url: "https://github.com/github-linguist/linguist/blob/8c837ad4158385a01d394238e185592f6687ac20/samples/Ruby/inflector.rb",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\b(?<!['’`])[a-z]\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_3d3c4d810aec2cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D3C4D810AEC2CCE,
        GROUP_NAME,
        "count_pcre_maps_d_w_3d3c4d810aec2cce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d3c4d810aec2cce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d3c4d810aec2cce)]
    fn native_3d3c4d810aec2cce(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d3c4d810aec2cce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_feadfc703d331ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEADFC703D331EAD,
        GROUP_NAME,
        "count_pcre_get_attribute_feadfc703d331ead"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_feadfc703d331ead)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_feadfc703d331ead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_feadfc703d331ead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_feadfc703d331ead)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_feadfc703d331ead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_feadfc703d331ead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_feadfc703d331ead)]
    #[bench::zero_run(args = (7usize), setup = setup_native_feadfc703d331ead)]
    #[bench::space_run(args = (8usize), setup = setup_native_feadfc703d331ead)]
    #[bench::newline_run(args = (9usize), setup = setup_native_feadfc703d331ead)]
    #[bench::alternating(args = (10usize), setup = setup_native_feadfc703d331ead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_feadfc703d331ead)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_feadfc703d331ead)]
    fn native_feadfc703d331ead(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_feadfc703d331ead"
        );
        std::hint::black_box(result)
    }
    fn setup_native_158b8d3b6472bbcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_158B8D3B6472BBCC,
        GROUP_NAME,
        "count_pcre_s_starts_with_s_158b8d3b6472bbcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_158b8d3b6472bbcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_158b8d3b6472bbcc)]
    fn native_158b8d3b6472bbcc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_158b8d3b6472bbcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9fe9a39ba4e8d07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9FE9A39BA4E8D07,
        GROUP_NAME,
        "count_pcre_s_nil_s_d9fe9a39ba4e8d07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9fe9a39ba4e8d07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9fe9a39ba4e8d07)]
    fn native_d9fe9a39ba4e8d07(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9fe9a39ba4e8d07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ec5ecd3b3635b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EC5ECD3B3635B89,
        GROUP_NAME,
        "count_pcre_s_true_false_s_6ec5ecd3b3635b89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ec5ecd3b3635b89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ec5ecd3b3635b89)]
    fn native_6ec5ecd3b3635b89(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ec5ecd3b3635b89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_955e4be8e42999df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_955E4BE8E42999DF,
        GROUP_NAME,
        "count_pcre_s_if_p_ll_955e4be8e42999df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_955e4be8e42999df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_955e4be8e42999df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_955e4be8e42999df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_955e4be8e42999df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_955e4be8e42999df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_955e4be8e42999df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_955e4be8e42999df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_955e4be8e42999df)]
    #[bench::space_run(args = (8usize), setup = setup_native_955e4be8e42999df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_955e4be8e42999df)]
    #[bench::alternating(args = (10usize), setup = setup_native_955e4be8e42999df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_955e4be8e42999df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_955e4be8e42999df)]
    fn native_955e4be8e42999df(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_955e4be8e42999df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4c8cd060b6ee379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4C8CD060B6EE379,
        GROUP_NAME,
        "count_pcre_s_declare_in_ns_c4c8cd060b6ee379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4c8cd060b6ee379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4c8cd060b6ee379)]
    fn native_c4c8cd060b6ee379(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4c8cd060b6ee379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31023ea74f253671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31023EA74F253671,
        GROUP_NAME,
        "count_pcre_s_w_s_31023ea74f253671"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31023ea74f253671)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31023ea74f253671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31023ea74f253671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31023ea74f253671)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31023ea74f253671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31023ea74f253671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31023ea74f253671)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31023ea74f253671)]
    #[bench::space_run(args = (8usize), setup = setup_native_31023ea74f253671)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31023ea74f253671)]
    #[bench::alternating(args = (10usize), setup = setup_native_31023ea74f253671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31023ea74f253671)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31023ea74f253671)]
    fn native_31023ea74f253671(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31023ea74f253671"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0ea26f368712197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0EA26F368712197,
        GROUP_NAME,
        "count_pcre_your_ticket_has_been_f0ea26f368712197"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0ea26f368712197)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0ea26f368712197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0ea26f368712197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0ea26f368712197)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0ea26f368712197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0ea26f368712197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0ea26f368712197)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0ea26f368712197)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0ea26f368712197)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0ea26f368712197)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0ea26f368712197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0ea26f368712197)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0ea26f368712197)]
    fn native_f0ea26f368712197(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0ea26f368712197"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65bea4b212e253a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65BEA4B212E253A8,
        GROUP_NAME,
        "count_pcre_active_action_65bea4b212e253a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65bea4b212e253a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65bea4b212e253a8)]
    fn native_65bea4b212e253a8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65bea4b212e253a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ac01ebf92bdf42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7AC01EBF92BDF42A,
        GROUP_NAME,
        "count_pcre_pattern_7ac01ebf92bdf42a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ac01ebf92bdf42a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ac01ebf92bdf42a)]
    fn native_7ac01ebf92bdf42a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ac01ebf92bdf42a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84be7cb3c0cd4d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84BE7CB3C0CD4D4A,
        GROUP_NAME,
        "count_pcre_host_1_255_ident_84be7cb3c0cd4d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84be7cb3c0cd4d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84be7cb3c0cd4d4a)]
    fn native_84be7cb3c0cd4d4a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84be7cb3c0cd4d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df6782832211a862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF6782832211A862,
        GROUP_NAME,
        "count_pcre_i_a_za_z0_df6782832211a862"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df6782832211a862)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df6782832211a862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df6782832211a862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df6782832211a862)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df6782832211a862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df6782832211a862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df6782832211a862)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df6782832211a862)]
    #[bench::space_run(args = (8usize), setup = setup_native_df6782832211a862)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df6782832211a862)]
    #[bench::alternating(args = (10usize), setup = setup_native_df6782832211a862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df6782832211a862)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df6782832211a862)]
    fn native_df6782832211a862(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df6782832211a862"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5cca417b59dc4b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5CCA417B59DC4B2,
        GROUP_NAME,
        "count_pcre_i_w_rm_usd_c5cca417b59dc4b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5cca417b59dc4b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5cca417b59dc4b2)]
    fn native_c5cca417b59dc4b2(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5cca417b59dc4b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b857b461149abc8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B857B461149ABC8B,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_b857b461149abc8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b857b461149abc8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b857b461149abc8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b857b461149abc8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b857b461149abc8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b857b461149abc8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b857b461149abc8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b857b461149abc8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b857b461149abc8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b857b461149abc8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b857b461149abc8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b857b461149abc8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b857b461149abc8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b857b461149abc8b)]
    fn native_b857b461149abc8b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b857b461149abc8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b242c4c143a84e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B242C4C143A84E3,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_4b242c4c143a84e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b242c4c143a84e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b242c4c143a84e3)]
    fn native_4b242c4c143a84e3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b242c4c143a84e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7689c40378c42283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7689C40378C42283,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_7689c40378c42283"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7689c40378c42283)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7689c40378c42283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7689c40378c42283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7689c40378c42283)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7689c40378c42283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7689c40378c42283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7689c40378c42283)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7689c40378c42283)]
    #[bench::space_run(args = (8usize), setup = setup_native_7689c40378c42283)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7689c40378c42283)]
    #[bench::alternating(args = (10usize), setup = setup_native_7689c40378c42283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7689c40378c42283)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7689c40378c42283)]
    fn native_7689c40378c42283(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7689c40378c42283"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0c475d9fb8e6cd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0C475D9FB8E6CD9,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_d0c475d9fb8e6cd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0c475d9fb8e6cd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0c475d9fb8e6cd9)]
    fn native_d0c475d9fb8e6cd9(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0c475d9fb8e6cd9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f1b88b7cf0854df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F1B88B7CF0854DF,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_1f1b88b7cf0854df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f1b88b7cf0854df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f1b88b7cf0854df)]
    fn native_1f1b88b7cf0854df(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f1b88b7cf0854df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_467395b75449c9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_467395B75449C9A4,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_467395b75449c9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_467395b75449c9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_467395b75449c9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_467395b75449c9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_467395b75449c9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_467395b75449c9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_467395b75449c9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_467395b75449c9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_467395b75449c9a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_467395b75449c9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_467395b75449c9a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_467395b75449c9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_467395b75449c9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_467395b75449c9a4)]
    fn native_467395b75449c9a4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_467395b75449c9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5942efb75f5cc2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5942EFB75F5CC2F6,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_5942efb75f5cc2f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5942efb75f5cc2f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5942efb75f5cc2f6)]
    fn native_5942efb75f5cc2f6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5942efb75f5cc2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a54f62b789e5c969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A54F62B789E5C969,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_a54f62b789e5c969"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::space_run(args = (8usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::alternating(args = (10usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a54f62b789e5c969)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a54f62b789e5c969)]
    fn native_a54f62b789e5c969(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a54f62b789e5c969"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5126a892cdeb50eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5126A892CDEB50EB,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_5126a892cdeb50eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5126a892cdeb50eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5126a892cdeb50eb)]
    fn native_5126a892cdeb50eb(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5126a892cdeb50eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e61a3ecca2822bcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E61A3ECCA2822BCC,
        GROUP_NAME,
        "count_pcre_i_w_rm_rp_e61a3ecca2822bcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e61a3ecca2822bcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e61a3ecca2822bcc)]
    fn native_e61a3ecca2822bcc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e61a3ecca2822bcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b76d9bb6afb971a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B76D9BB6AFB971A6,
        GROUP_NAME,
        "count_pcre_i_bsubmit_binteractive_bi_b76d9bb6afb971a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b76d9bb6afb971a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b76d9bb6afb971a6)]
    fn native_b76d9bb6afb971a6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b76d9bb6afb971a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a37a5b557c6cf480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A37A5B557C6CF480,
        GROUP_NAME,
        "count_pcre_a_za_z_w_a37a5b557c6cf480"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::space_run(args = (8usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::alternating(args = (10usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a37a5b557c6cf480)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a37a5b557c6cf480)]
    fn native_a37a5b557c6cf480(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a37a5b557c6cf480"
        );
        std::hint::black_box(result)
    }
    fn setup_native_197cab165b0cfbbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_197CAB165B0CFBBE,
        GROUP_NAME,
        "count_pcre_x80_xff_i_x_197cab165b0cfbbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::space_run(args = (8usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::alternating(args = (10usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_197cab165b0cfbbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_197cab165b0cfbbe)]
    fn native_197cab165b0cfbbe(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_197cab165b0cfbbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_075328ae6ed9d56e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_075328AE6ED9D56E,
        GROUP_NAME,
        "count_pcre_a_z0_9_075328ae6ed9d56e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::space_run(args = (8usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::alternating(args = (10usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_075328ae6ed9d56e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_075328ae6ed9d56e)]
    fn native_075328ae6ed9d56e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_075328ae6ed9d56e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57e7565eee990bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57E7565EEE990BDC,
        GROUP_NAME,
        "count_pcre_b_a_z_57e7565eee990bdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57e7565eee990bdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57e7565eee990bdc)]
    fn native_57e7565eee990bdc(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57e7565eee990bdc"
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
                criterion::BenchmarkId::new(NATIVE_3D3C4D810AEC2CCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d3c4d810aec2cce(regime);
                    bencher.iter(|| native_3d3c4d810aec2cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FEADFC703D331EAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_feadfc703d331ead(regime);
                    bencher.iter(|| native_feadfc703d331ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_158B8D3B6472BBCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_158b8d3b6472bbcc(regime);
                    bencher.iter(|| native_158b8d3b6472bbcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9FE9A39BA4E8D07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9fe9a39ba4e8d07(regime);
                    bencher.iter(|| native_d9fe9a39ba4e8d07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EC5ECD3B3635B89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ec5ecd3b3635b89(regime);
                    bencher.iter(|| native_6ec5ecd3b3635b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_955E4BE8E42999DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_955e4be8e42999df(regime);
                    bencher.iter(|| native_955e4be8e42999df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4C8CD060B6EE379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4c8cd060b6ee379(regime);
                    bencher.iter(|| native_c4c8cd060b6ee379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31023EA74F253671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31023ea74f253671(regime);
                    bencher.iter(|| native_31023ea74f253671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0EA26F368712197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0ea26f368712197(regime);
                    bencher.iter(|| native_f0ea26f368712197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65BEA4B212E253A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65bea4b212e253a8(regime);
                    bencher.iter(|| native_65bea4b212e253a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AC01EBF92BDF42A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ac01ebf92bdf42a(regime);
                    bencher.iter(|| native_7ac01ebf92bdf42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84BE7CB3C0CD4D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84be7cb3c0cd4d4a(regime);
                    bencher.iter(|| native_84be7cb3c0cd4d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF6782832211A862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df6782832211a862(regime);
                    bencher.iter(|| native_df6782832211a862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5CCA417B59DC4B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5cca417b59dc4b2(regime);
                    bencher.iter(|| native_c5cca417b59dc4b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B857B461149ABC8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b857b461149abc8b(regime);
                    bencher.iter(|| native_b857b461149abc8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B242C4C143A84E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b242c4c143a84e3(regime);
                    bencher.iter(|| native_4b242c4c143a84e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7689C40378C42283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7689c40378c42283(regime);
                    bencher.iter(|| native_7689c40378c42283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0C475D9FB8E6CD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0c475d9fb8e6cd9(regime);
                    bencher.iter(|| native_d0c475d9fb8e6cd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F1B88B7CF0854DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f1b88b7cf0854df(regime);
                    bencher.iter(|| native_1f1b88b7cf0854df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_467395B75449C9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_467395b75449c9a4(regime);
                    bencher.iter(|| native_467395b75449c9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5942EFB75F5CC2F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5942efb75f5cc2f6(regime);
                    bencher.iter(|| native_5942efb75f5cc2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A54F62B789E5C969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a54f62b789e5c969(regime);
                    bencher.iter(|| native_a54f62b789e5c969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5126A892CDEB50EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5126a892cdeb50eb(regime);
                    bencher.iter(|| native_5126a892cdeb50eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E61A3ECCA2822BCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e61a3ecca2822bcc(regime);
                    bencher.iter(|| native_e61a3ecca2822bcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B76D9BB6AFB971A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b76d9bb6afb971a6(regime);
                    bencher.iter(|| native_b76d9bb6afb971a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A37A5B557C6CF480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a37a5b557c6cf480(regime);
                    bencher.iter(|| native_a37a5b557c6cf480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_197CAB165B0CFBBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_197cab165b0cfbbe(regime);
                    bencher.iter(|| native_197cab165b0cfbbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_075328AE6ED9D56E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_075328ae6ed9d56e(regime);
                    bencher.iter(|| native_075328ae6ed9d56e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57E7565EEE990BDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57e7565eee990bdc(regime);
                    bencher.iter(|| native_57e7565eee990bdc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3D3C4D810AEC2CCE , NATIVE_FEADFC703D331EAD , NATIVE_158B8D3B6472BBCC , NATIVE_D9FE9A39BA4E8D07 , NATIVE_6EC5ECD3B3635B89 , NATIVE_955E4BE8E42999DF , NATIVE_C4C8CD060B6EE379 , NATIVE_31023EA74F253671 , NATIVE_F0EA26F368712197 , NATIVE_65BEA4B212E253A8 , NATIVE_7AC01EBF92BDF42A , NATIVE_84BE7CB3C0CD4D4A , NATIVE_DF6782832211A862 , NATIVE_C5CCA417B59DC4B2 , NATIVE_B857B461149ABC8B , NATIVE_4B242C4C143A84E3 , NATIVE_7689C40378C42283 , NATIVE_D0C475D9FB8E6CD9 , NATIVE_1F1B88B7CF0854DF , NATIVE_467395B75449C9A4 , NATIVE_5942EFB75F5CC2F6 , NATIVE_A54F62B789E5C969 , NATIVE_5126A892CDEB50EB , NATIVE_E61A3ECCA2822BCC , NATIVE_B76D9BB6AFB971A6 , NATIVE_A37A5B557C6CF480 , NATIVE_197CAB165B0CFBBE , NATIVE_075328AE6ED9D56E , NATIVE_57E7565EEE990BDC] , } , } ,);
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
