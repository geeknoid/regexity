//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_008";
regexity::regex!(Native0, "\\b\\d+\\.\\d+(?i:e\\d+)?\\b", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\b\\d+\\.\\d+(?i:e\\d+)?\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\b([a-z]\\w*\\.)*([A-Z]\\w*)\\b", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\b([a-z]\\w*\\.)*([A-Z]\\w*)\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\b\\d*\\.\\d+([eE][\\-+]?\\d+)?\\b",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\b\\d*\\.\\d+([eE][\\-+]?\\d+)?\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\b(?:(export)\\s+)?(type)\\s+([^=]+)\\s*(=)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\b(?:(export)\\s+)?(type)\\s+([^=]+)\\s*(=)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\b(?:(local)\\s*)?(function)\\s*([a-zA-Z_]\\w*(?:[.:]([a-zA-Z_]\\w*))*)?\\s*(\\<[\\w\\s\\,]*\\>)?\\s*\\(",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\b(?:(local)\\s*)?(function)\\s*([a-zA-Z_]\\w*(?:[.:]([a-zA-Z_]\\w*))*)?\\s*(\\<[\\w\\s\\,]*\\>)?\\s*\\(",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\bstatus=(\\w+)(?:\\s+\\(([^)]*)\\))?",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\bstatus=(\\w+)(?:\\s+\\(([^)]*)\\))?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?xi)\n\n\t\t\t\t# normal stuff, capture 1\n\t\t\t\t \\b(bigint|bigserial|bit|boolean|box|bytea|cidr|circle|date|double\\sprecision|inet|int|integer|line|lseg|macaddr|money|oid|path|point|polygon|real|serial|smallint|sysdate|text)\\b\n\n\t\t\t\t# numeric suffix, capture 2 + 3i\n\t\t\t\t|\\b(bit\\svarying|character\\s(?:varying)?|tinyint|var\\schar|float|interval)\\((\\d+)\\)\n\n\t\t\t\t# optional numeric suffix, capture 4 + 5i\n\t\t\t\t|\\b(char|number|varchar\\d?)\\b(?:\\((\\d+)\\))?\n\n\t\t\t\t# special case, capture 6 + 7i + 8i\n\t\t\t\t|\\b(numeric|decimal)\\b(?:\\((\\d+),(\\d+)\\))?\n\n\t\t\t\t# special case, captures 9, 10i, 11\n\t\t\t\t|\\b(times?)\\b(?:\\((\\d+)\\))?(\\swith(?:out)?\\stime\\szone\\b)?\n\n\t\t\t\t# special case, captures 12, 13, 14i, 15\n\t\t\t\t|\\b(timestamp)(?:(s|tz))?\\b(?:\\((\\d+)\\))?(\\s(with|without)\\stime\\szone\\b)?",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?xi)\n\n\t\t\t\t# normal stuff, capture 1\n\t\t\t\t \\b(bigint|bigserial|bit|boolean|box|bytea|cidr|circle|date|double\\sprecision|inet|int|integer|line|lseg|macaddr|money|oid|path|point|polygon|real|serial|smallint|sysdate|text)\\b\n\n\t\t\t\t# numeric suffix, capture 2 + 3i\n\t\t\t\t|\\b(bit\\svarying|character\\s(?:varying)?|tinyint|var\\schar|float|interval)\\((\\d+)\\)\n\n\t\t\t\t# optional numeric suffix, capture 4 + 5i\n\t\t\t\t|\\b(char|number|varchar\\d?)\\b(?:\\((\\d+)\\))?\n\n\t\t\t\t# special case, capture 6 + 7i + 8i\n\t\t\t\t|\\b(numeric|decimal)\\b(?:\\((\\d+),(\\d+)\\))?\n\n\t\t\t\t# special case, captures 9, 10i, 11\n\t\t\t\t|\\b(times?)\\b(?:\\((\\d+)\\))?(\\swith(?:out)?\\stime\\szone\\b)?\n\n\t\t\t\t# special case, captures 12, 13, 14i, 15\n\t\t\t\t|\\b(timestamp)(?:(s|tz))?\\b(?:\\((\\d+)\\))?(\\s(with|without)\\stime\\szone\\b)?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\b(?:0[xX][0-9A-Fa-f]+|0?\\d+(?:\\.\\d+)?(?:[eE]-?\\d+)?)\\b",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\b(?:0[xX][0-9A-Fa-f]+|0?\\d+(?:\\.\\d+)?(?:[eE]-?\\d+)?)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( [\\S\\s]*? ) \\))?",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( [\\S\\s]*? ) \\))?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)proc(\\s|/\\*.*?\\*/)*(sql|fedsql)\\b[^;]*;",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?i)proc(\\s|/\\*.*?\\*/)*(sql|fedsql)\\b[^;]*;",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(:\\d+(-\\d+)?)+$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(:\\d+(-\\d+)?)+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\[[^\\]]+\\])+$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\[[^\\]]+\\])+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(.*-----BEGIN CERTIFICATE-----.*-----END CERTIFICATE-----){50}$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(.*-----BEGIN CERTIFICATE-----.*-----END CERTIFICATE-----){50}$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\.\\d+){1,10}$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\.\\d+){1,10}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i:\\s*(drop)\\s+(table)\\s+(\\w+)(\\s+cascade)?\\b)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i:\\s*(drop)\\s+(table)\\s+(\\w+)(\\s+cascade)?\\b)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\s*(!?=|<>|\\sIS(?:\\s+NOT)?\\s)\\s*$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\s*(!?=|<>|\\sIS(?:\\s+NOT)?\\s)\\s*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\s*-\\s*T\\d+(?:\\.\\d+)?$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\s*-\\s*T\\d+(?:\\.\\d+)?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(^[^:]+:\\/\\/)?(\\[[^\\]]+\\]|[^:]+)(?::(\\d+$))?",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(^[^:]+:\\/\\/)?(\\[[^\\]]+\\]|[^:]+)(?::(\\d+$))?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\.[^.]+)?\\.haml\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\.[^.]+)?\\.haml\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(\\[\\w+\\s\\w+\\s\\d+\\s[\\d:]+\\s\\d{4}\\]\\s)?:(\\d+)\\s(?:(?:\\w+$)|(?:\\[.*))",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(\\[\\w+\\s\\w+\\s\\d+\\s[\\d:]+\\s\\d{4}\\]\\s)?:(\\d+)\\s(?:(?:\\w+$)|(?:\\[.*))",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?<scheme>https?://)?(?<host>.+?)(?<port>:\\d+)?$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?<scheme>https?://)?(?<host>.+?)(?<port>:\\d+)?$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(g)?cc(-\\d+(\\.\\d)?)?$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(g)?cc(-\\d+(\\.\\d)?)?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[+-]?\\d*\\.?\\d+([eE]?[+-]?\\d+)?[df]?\\b",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "[+-]?\\d*\\.?\\d+([eE]?[+-]?\\d+)?[df]?\\b",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "m?(\\d{6}_?\\d{6})(\\D.*)?$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "m?(\\d{6}_?\\d{6})(\\D.*)?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\w\\+\\+(-\\d+(\\.\\d)?)?$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\w\\+\\+(-\\d+(\\.\\d)?)?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "T(\\d+(?:\\.\\d+)?)(?:\"|$)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "T(\\d+(?:\\.\\d+)?)(?:\"|$)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "https://player\\.mux\\.com/(?<video_id>[a-zA-Z0-9_-]+)(?:\\?[\\w=&-]+)?$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "https://player\\.mux\\.com/(?<video_id>[a-zA-Z0-9_-]+)(?:\\?[\\w=&-]+)?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "/systems/([^/]+)/([^/]+)?actions.inc$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "/systems/([^/]+)/([^/]+)?actions.inc$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "/systems/(.*)/([^/]+)?actions.inc$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "/systems/(.*)/([^/]+)?actions.inc$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\.(css|less|sass|scss|styl|stylus|pcss|postcss)(\\?[^\\.]*)?$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\.(css|less|sass|scss|styl|stylus|pcss|postcss)(\\?[^\\.]*)?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    " \\A \\#! \\s* (?:/\\S+/)? perl \\b (.*) \\z ",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    " \\A \\#! \\s* (?:/\\S+/)? perl \\b (.*) \\z ",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\*[ \\t]*+@deprecated[ \\t]*+(.*?)\\r?+\\n[ \\t]*+\\*(?:[ \\t]*+@|/$)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\*[ \\t]*+@deprecated[ \\t]*+(.*?)\\r?+\\n[ \\t]*+\\*(?:[ \\t]*+@|/$)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7848usize,
        id: "0690921d658237c3",
        pattern: "\\b\\d+\\.\\d+(?i:e\\d+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 7657usize,
        id: "0149ad6e9823c29b",
        pattern: "\\b([a-z]\\w*\\.)*([A-Z]\\w*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 7841usize,
        id: "2c7e40c8a4c50226",
        pattern: "\\b\\d*\\.\\d+([eE][\\-+]?\\d+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7585usize,
        id: "e022c7a077246fce",
        pattern: "\\b(?:(export)\\s+)?(type)\\s+([^=]+)\\s*(=)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7586usize,
        id: "2f16b717d53948ba",
        pattern: "\\b(?:(local)\\s*)?(function)\\s*([a-zA-Z_]\\w*(?:[.:]([a-zA-Z_]\\w*))*)?\\s*(\\<[\\w\\s\\,]*\\>)?\\s*\\(",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7986usize,
        id: "f18704a271ccfb59",
        pattern: "\\bstatus=(\\w+)(?:\\s+\\(([^)]*)\\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/MailLogTool.php",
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
        index: 1780usize,
        id: "fe09d0706501b2b6",
        pattern: "(?xi)\n\n\t\t\t\t# normal stuff, capture 1\n\t\t\t\t \\b(bigint|bigserial|bit|boolean|box|bytea|cidr|circle|date|double\\sprecision|inet|int|integer|line|lseg|macaddr|money|oid|path|point|polygon|real|serial|smallint|sysdate|text)\\b\n\n\t\t\t\t# numeric suffix, capture 2 + 3i\n\t\t\t\t|\\b(bit\\svarying|character\\s(?:varying)?|tinyint|var\\schar|float|interval)\\((\\d+)\\)\n\n\t\t\t\t# optional numeric suffix, capture 4 + 5i\n\t\t\t\t|\\b(char|number|varchar\\d?)\\b(?:\\((\\d+)\\))?\n\n\t\t\t\t# special case, capture 6 + 7i + 8i\n\t\t\t\t|\\b(numeric|decimal)\\b(?:\\((\\d+),(\\d+)\\))?\n\n\t\t\t\t# special case, captures 9, 10i, 11\n\t\t\t\t|\\b(times?)\\b(?:\\((\\d+)\\))?(\\swith(?:out)?\\stime\\szone\\b)?\n\n\t\t\t\t# special case, captures 12, 13, 14i, 15\n\t\t\t\t|\\b(timestamp)(?:(s|tz))?\\b(?:\\((\\d+)\\))?(\\s(with|without)\\stime\\szone\\b)?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 7588usize,
        id: "ef7934773b7b0b0c",
        pattern: "\\b(?:0[xX][0-9A-Fa-f]+|0?\\d+(?:\\.\\d+)?(?:[eE]-?\\d+)?)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 7274usize,
        id: "bed961fcbb33b312",
        pattern: "\\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( [\\S\\s]*? ) \\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/BladeCompiler.php",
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
        index: 1596usize,
        id: "17801db503d21927",
        pattern: "(?i)proc(\\s|/\\*.*?\\*/)*(sql|fedsql)\\b[^;]*;",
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
        index: 763usize,
        id: "919a1d6b568afea8",
        pattern: "(:\\d+(-\\d+)?)+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/test_unit/runner.rb",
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
        index: 2685usize,
        id: "ec07777d98130e4d",
        pattern: "(\\[[^\\]]+\\])+$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Concerns/CompilesJsonPaths.php",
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
        index: 662usize,
        id: "69860e2eed56ba47",
        pattern: "(.*-----BEGIN CERTIFICATE-----.*-----END CERTIFICATE-----){50}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 2627usize,
        id: "61d43cc4a289b923",
        pattern: "(\\.\\d+){1,10}$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Form/FormProtector.php",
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
        index: 1609usize,
        id: "f3ef82109866f5a7",
        pattern: "(?i:\\s*(drop)\\s+(table)\\s+(\\w+)(\\s+cascade)?\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 8169usize,
        id: "b9de100b51b166c7",
        pattern: "\\s*(!?=|<>|\\sIS(?:\\s+NOT)?\\s)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_query_builder.php",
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
        index: 8225usize,
        id: "2b78f90377b54cc1",
        pattern: "\\s*-\\s*T\\d+(?:\\.\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/TrendingWidget.php",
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
        index: 2902usize,
        id: "a45f04b04a4b5ee1",
        pattern: "(^[^:]+:\\/\\/)?(\\[[^\\]]+\\]|[^:]+)(?::(\\d+$))?",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/url.rb",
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
        index: 2621usize,
        id: "d2b734137ab56188",
        pattern: "(\\.[^.]+)?\\.haml\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/haml_lint/linter/template_format.rb",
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
        index: 2689usize,
        id: "7b38966480b2f8dc",
        pattern: "(\\[\\w+\\s\\w+\\s\\d+\\s[\\d:]+\\s\\d{4}\\]\\s)?:(\\d+)\\s(?:(?:\\w+$)|(?:\\[.*))",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/ServeCommand.php",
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
        index: 1358usize,
        id: "c627bab69f7fba20",
        pattern: "(?<scheme>https?://)?(?<host>.+?)(?<port>:\\d+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/config/initializers/0_application_config.rb",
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
        index: 3059usize,
        id: "645100549540fb80",
        pattern: "(g)?cc(-\\d+(\\.\\d)?)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 5409usize,
        id: "f2296cb35887bcc2",
        pattern: "[+-]?\\d*\\.?\\d+([eE]?[+-]?\\d+)?[df]?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 13533usize,
        id: "463b07077d69a0a0",
        pattern: "m?(\\d{6}_?\\d{6})(\\D.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 8399usize,
        id: "1ddb834727b98b6e",
        pattern: "\\w\\+\\+(-\\d+(\\.\\d)?)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 5182usize,
        id: "3bd67caa60405393",
        pattern: "T(\\d+(?:\\.\\d+)?)(?:\"|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/TrendingWidget.php",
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
        index: 13404usize,
        id: "75c021cf3900d649",
        pattern: "https://player\\.mux\\.com/(?<video_id>[a-zA-Z0-9_-]+)(?:\\?[\\w=&-]+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/mux_tag.rb",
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
        index: 3663usize,
        id: "ab205a6a7d32f0a2",
        pattern: "/systems/([^/]+)/([^/]+)?actions.inc$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/MySource/Sniffs/Channels/IncludeSystemSniff.php",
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
        index: 3662usize,
        id: "904f4943ee56645a",
        pattern: "/systems/(.*)/([^/]+)?actions.inc$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/MySource/Sniffs/Channels/IncludeOwnSystemSniff.php",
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
        index: 6639usize,
        id: "2445398c8ed88f99",
        pattern: "\\.(css|less|sass|scss|styl|stylus|pcss|postcss)(\\?[^\\.]*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Vite.php",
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
        index: 194usize,
        id: "9056a7a758f0ec78",
        pattern: " \\A \\#! \\s* (?:/\\S+/)? perl \\b (.*) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/ExtUtils/Helpers/Unix.pm",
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
        index: 6559usize,
        id: "a0247b4105bfde55",
        pattern: "\\*[ \\t]*+@deprecated[ \\t]*+(.*?)\\r?+\\n[ \\t]*+\\*(?:[ \\t]*+@|/$)",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Framework/MockObject/Generator/DoubledMethod.php",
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
    fn setup_rust_0690921d658237c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0690921D658237C3,
        GROUP_NAME,
        "count_rust_b_d_d_i_0690921d658237c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0690921d658237c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0690921d658237c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0690921d658237c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0690921d658237c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0690921d658237c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0690921d658237c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0690921d658237c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0690921d658237c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0690921d658237c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0690921d658237c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0690921d658237c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0690921d658237c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0690921d658237c3)]
    fn rust_0690921d658237c3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0690921d658237c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0690921d658237c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0690921D658237C3,
        GROUP_NAME,
        "count_rust_b_d_d_i_0690921d658237c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0690921d658237c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0690921d658237c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0690921d658237c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0690921d658237c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0690921d658237c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0690921d658237c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0690921d658237c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0690921d658237c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0690921d658237c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0690921d658237c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0690921d658237c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0690921d658237c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0690921d658237c3)]
    fn reference_0690921d658237c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0690921d658237c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0149ad6e9823c29b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0149AD6E9823C29B,
        GROUP_NAME,
        "count_rust_b_a_z_w_0149ad6e9823c29b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0149ad6e9823c29b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0149ad6e9823c29b)]
    fn rust_0149ad6e9823c29b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0149ad6e9823c29b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0149ad6e9823c29b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0149AD6E9823C29B,
        GROUP_NAME,
        "count_rust_b_a_z_w_0149ad6e9823c29b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0149ad6e9823c29b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0149ad6e9823c29b)]
    fn reference_0149ad6e9823c29b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0149ad6e9823c29b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c7e40c8a4c50226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C7E40C8A4C50226,
        GROUP_NAME,
        "count_pcre_b_d_d_ee_2c7e40c8a4c50226"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c7e40c8a4c50226)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c7e40c8a4c50226)]
    fn native_2c7e40c8a4c50226(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c7e40c8a4c50226"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c7e40c8a4c50226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C7E40C8A4C50226,
        GROUP_NAME,
        "count_rust_b_d_d_ee_2c7e40c8a4c50226"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c7e40c8a4c50226)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c7e40c8a4c50226)]
    fn rust_2c7e40c8a4c50226(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c7e40c8a4c50226"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c7e40c8a4c50226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C7E40C8A4C50226,
        GROUP_NAME,
        "count_rust_b_d_d_ee_2c7e40c8a4c50226"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c7e40c8a4c50226)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c7e40c8a4c50226)]
    fn reference_2c7e40c8a4c50226(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c7e40c8a4c50226"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e022c7a077246fce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E022C7A077246FCE,
        GROUP_NAME,
        "count_rust_b_export_s_type_e022c7a077246fce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e022c7a077246fce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e022c7a077246fce)]
    fn rust_e022c7a077246fce(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e022c7a077246fce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e022c7a077246fce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E022C7A077246FCE,
        GROUP_NAME,
        "count_rust_b_export_s_type_e022c7a077246fce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e022c7a077246fce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e022c7a077246fce)]
    fn reference_e022c7a077246fce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e022c7a077246fce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f16b717d53948ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F16B717D53948BA,
        GROUP_NAME,
        "count_pcre_b_local_s_function_2f16b717d53948ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f16b717d53948ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f16b717d53948ba)]
    fn native_2f16b717d53948ba(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f16b717d53948ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f16b717d53948ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F16B717D53948BA,
        GROUP_NAME,
        "count_rust_b_local_s_function_2f16b717d53948ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f16b717d53948ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f16b717d53948ba)]
    fn rust_2f16b717d53948ba(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f16b717d53948ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f16b717d53948ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F16B717D53948BA,
        GROUP_NAME,
        "count_rust_b_local_s_function_2f16b717d53948ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f16b717d53948ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f16b717d53948ba)]
    fn reference_2f16b717d53948ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f16b717d53948ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f18704a271ccfb59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F18704A271CCFB59,
        GROUP_NAME,
        "count_pcre_bstatus_w_s_f18704a271ccfb59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::space_run(args = (8usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::alternating(args = (10usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f18704a271ccfb59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f18704a271ccfb59)]
    fn native_f18704a271ccfb59(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f18704a271ccfb59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f18704a271ccfb59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F18704A271CCFB59,
        GROUP_NAME,
        "count_rust_bstatus_w_s_f18704a271ccfb59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f18704a271ccfb59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f18704a271ccfb59)]
    fn rust_f18704a271ccfb59(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f18704a271ccfb59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f18704a271ccfb59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F18704A271CCFB59,
        GROUP_NAME,
        "count_rust_bstatus_w_s_f18704a271ccfb59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f18704a271ccfb59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f18704a271ccfb59)]
    fn reference_f18704a271ccfb59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f18704a271ccfb59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe09d0706501b2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE09D0706501B2B6,
        GROUP_NAME,
        "count_pcre_xi_normal_stuff_capture_fe09d0706501b2b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe09d0706501b2b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe09d0706501b2b6)]
    fn native_fe09d0706501b2b6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe09d0706501b2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe09d0706501b2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE09D0706501B2B6,
        GROUP_NAME,
        "count_rust_xi_normal_stuff_capture_fe09d0706501b2b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe09d0706501b2b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe09d0706501b2b6)]
    fn rust_fe09d0706501b2b6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe09d0706501b2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe09d0706501b2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE09D0706501B2B6,
        GROUP_NAME,
        "count_rust_xi_normal_stuff_capture_fe09d0706501b2b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe09d0706501b2b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe09d0706501b2b6)]
    fn reference_fe09d0706501b2b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe09d0706501b2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef7934773b7b0b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF7934773B7B0B0C,
        GROUP_NAME,
        "count_rust_b_0_xx_0_ef7934773b7b0b0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef7934773b7b0b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef7934773b7b0b0c)]
    fn rust_ef7934773b7b0b0c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef7934773b7b0b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef7934773b7b0b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF7934773B7B0B0C,
        GROUP_NAME,
        "count_rust_b_0_xx_0_ef7934773b7b0b0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef7934773b7b0b0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef7934773b7b0b0c)]
    fn reference_ef7934773b7b0b0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef7934773b7b0b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bed961fcbb33b312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BED961FCBB33B312,
        GROUP_NAME,
        "count_pcre_b_w_w_t_bed961fcbb33b312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::space_run(args = (8usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::alternating(args = (10usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bed961fcbb33b312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bed961fcbb33b312)]
    fn native_bed961fcbb33b312(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bed961fcbb33b312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bed961fcbb33b312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BED961FCBB33B312,
        GROUP_NAME,
        "count_rust_b_w_w_t_bed961fcbb33b312"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bed961fcbb33b312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bed961fcbb33b312)]
    fn rust_bed961fcbb33b312(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bed961fcbb33b312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bed961fcbb33b312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BED961FCBB33B312,
        GROUP_NAME,
        "count_rust_b_w_w_t_bed961fcbb33b312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bed961fcbb33b312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bed961fcbb33b312)]
    fn reference_bed961fcbb33b312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bed961fcbb33b312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17801db503d21927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17801DB503D21927,
        GROUP_NAME,
        "count_rust_i_proc_s_sql_17801db503d21927"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17801db503d21927)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17801db503d21927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17801db503d21927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17801db503d21927)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17801db503d21927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17801db503d21927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17801db503d21927)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17801db503d21927)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17801db503d21927)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17801db503d21927)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17801db503d21927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17801db503d21927)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17801db503d21927)]
    fn rust_17801db503d21927(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17801db503d21927"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17801db503d21927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17801DB503D21927,
        GROUP_NAME,
        "count_rust_i_proc_s_sql_17801db503d21927"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17801db503d21927)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17801db503d21927)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17801db503d21927)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17801db503d21927)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17801db503d21927)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17801db503d21927)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17801db503d21927)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17801db503d21927)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17801db503d21927)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17801db503d21927)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17801db503d21927)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17801db503d21927)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17801db503d21927)]
    fn reference_17801db503d21927(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17801db503d21927"
        );
        std::hint::black_box(result)
    }
    fn setup_native_919a1d6b568afea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_919A1D6B568AFEA8, GROUP_NAME, "count_pcre_d_d_919a1d6b568afea8")]
    #[bench::empty(args = (0usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::space_run(args = (8usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::alternating(args = (10usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_919a1d6b568afea8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_919a1d6b568afea8)]
    fn native_919a1d6b568afea8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_919a1d6b568afea8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_919a1d6b568afea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_919A1D6B568AFEA8, GROUP_NAME, "count_rust_d_d_919a1d6b568afea8")]
    #[bench::empty(args = (0usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_919a1d6b568afea8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_919a1d6b568afea8)]
    fn rust_919a1d6b568afea8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_919a1d6b568afea8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_919a1d6b568afea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_919A1D6B568AFEA8,
        GROUP_NAME,
        "count_rust_d_d_919a1d6b568afea8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_919a1d6b568afea8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_919a1d6b568afea8)]
    fn reference_919a1d6b568afea8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_919a1d6b568afea8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec07777d98130e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC07777D98130E4D,
        GROUP_NAME,
        "count_pcre_pattern_ec07777d98130e4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec07777d98130e4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec07777d98130e4d)]
    fn native_ec07777d98130e4d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec07777d98130e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec07777d98130e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC07777D98130E4D,
        GROUP_NAME,
        "count_rust_pattern_ec07777d98130e4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec07777d98130e4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec07777d98130e4d)]
    fn rust_ec07777d98130e4d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec07777d98130e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec07777d98130e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC07777D98130E4D,
        GROUP_NAME,
        "count_rust_pattern_ec07777d98130e4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec07777d98130e4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec07777d98130e4d)]
    fn reference_ec07777d98130e4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec07777d98130e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69860e2eed56ba47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69860E2EED56BA47,
        GROUP_NAME,
        "count_pcre_begin_certificate_end_certif_69860e2eed56ba47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::space_run(args = (8usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::alternating(args = (10usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69860e2eed56ba47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69860e2eed56ba47)]
    fn native_69860e2eed56ba47(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69860e2eed56ba47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69860e2eed56ba47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69860E2EED56BA47,
        GROUP_NAME,
        "count_rust_begin_certificate_end_certif_69860e2eed56ba47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69860e2eed56ba47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69860e2eed56ba47)]
    fn rust_69860e2eed56ba47(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69860e2eed56ba47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69860e2eed56ba47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69860E2EED56BA47,
        GROUP_NAME,
        "count_rust_begin_certificate_end_certif_69860e2eed56ba47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69860e2eed56ba47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69860e2eed56ba47)]
    fn reference_69860e2eed56ba47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69860e2eed56ba47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61d43cc4a289b923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61D43CC4A289B923,
        GROUP_NAME,
        "count_pcre_d_1_10_61d43cc4a289b923"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::space_run(args = (8usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::alternating(args = (10usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61d43cc4a289b923)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61d43cc4a289b923)]
    fn native_61d43cc4a289b923(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61d43cc4a289b923"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61d43cc4a289b923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61D43CC4A289B923,
        GROUP_NAME,
        "count_rust_d_1_10_61d43cc4a289b923"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61d43cc4a289b923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61d43cc4a289b923)]
    fn rust_61d43cc4a289b923(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61d43cc4a289b923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61d43cc4a289b923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61D43CC4A289B923,
        GROUP_NAME,
        "count_rust_d_1_10_61d43cc4a289b923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61d43cc4a289b923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61d43cc4a289b923)]
    fn reference_61d43cc4a289b923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61d43cc4a289b923"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3ef82109866f5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3EF82109866F5A7,
        GROUP_NAME,
        "count_pcre_i_s_drop_s_f3ef82109866f5a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3ef82109866f5a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3ef82109866f5a7)]
    fn native_f3ef82109866f5a7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3ef82109866f5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3ef82109866f5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3EF82109866F5A7,
        GROUP_NAME,
        "count_rust_i_s_drop_s_f3ef82109866f5a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3ef82109866f5a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3ef82109866f5a7)]
    fn rust_f3ef82109866f5a7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3ef82109866f5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3ef82109866f5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3EF82109866F5A7,
        GROUP_NAME,
        "count_rust_i_s_drop_s_f3ef82109866f5a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3ef82109866f5a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3ef82109866f5a7)]
    fn reference_f3ef82109866f5a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3ef82109866f5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9de100b51b166c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9DE100B51B166C7,
        GROUP_NAME,
        "count_pcre_s_sis_s_not_b9de100b51b166c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9de100b51b166c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9de100b51b166c7)]
    fn native_b9de100b51b166c7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9de100b51b166c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9de100b51b166c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9DE100B51B166C7,
        GROUP_NAME,
        "count_rust_s_sis_s_not_b9de100b51b166c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9de100b51b166c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9de100b51b166c7)]
    fn rust_b9de100b51b166c7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9de100b51b166c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9de100b51b166c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9DE100B51B166C7,
        GROUP_NAME,
        "count_rust_s_sis_s_not_b9de100b51b166c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9de100b51b166c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9de100b51b166c7)]
    fn reference_b9de100b51b166c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9de100b51b166c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b78f90377b54cc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B78F90377B54CC1,
        GROUP_NAME,
        "count_pcre_s_s_t_d_2b78f90377b54cc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b78f90377b54cc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b78f90377b54cc1)]
    fn native_2b78f90377b54cc1(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b78f90377b54cc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b78f90377b54cc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B78F90377B54CC1,
        GROUP_NAME,
        "count_rust_s_s_t_d_2b78f90377b54cc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b78f90377b54cc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b78f90377b54cc1)]
    fn rust_2b78f90377b54cc1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b78f90377b54cc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b78f90377b54cc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B78F90377B54CC1,
        GROUP_NAME,
        "count_rust_s_s_t_d_2b78f90377b54cc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b78f90377b54cc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b78f90377b54cc1)]
    fn reference_2b78f90377b54cc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b78f90377b54cc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a45f04b04a4b5ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A45F04B04A4B5EE1, GROUP_NAME, "count_pcre_d_a45f04b04a4b5ee1")]
    #[bench::empty(args = (0usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a45f04b04a4b5ee1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a45f04b04a4b5ee1)]
    fn native_a45f04b04a4b5ee1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a45f04b04a4b5ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a45f04b04a4b5ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A45F04B04A4B5EE1, GROUP_NAME, "count_rust_d_a45f04b04a4b5ee1")]
    #[bench::empty(args = (0usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a45f04b04a4b5ee1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a45f04b04a4b5ee1)]
    fn rust_a45f04b04a4b5ee1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a45f04b04a4b5ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a45f04b04a4b5ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A45F04B04A4B5EE1,
        GROUP_NAME,
        "count_rust_d_a45f04b04a4b5ee1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a45f04b04a4b5ee1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a45f04b04a4b5ee1)]
    fn reference_a45f04b04a4b5ee1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a45f04b04a4b5ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2b734137ab56188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2B734137AB56188,
        GROUP_NAME,
        "count_pcre_haml_z_d2b734137ab56188"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2b734137ab56188)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2b734137ab56188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2b734137ab56188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2b734137ab56188)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2b734137ab56188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2b734137ab56188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2b734137ab56188)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2b734137ab56188)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2b734137ab56188)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2b734137ab56188)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2b734137ab56188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2b734137ab56188)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2b734137ab56188)]
    fn native_d2b734137ab56188(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2b734137ab56188"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2b734137ab56188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2B734137AB56188,
        GROUP_NAME,
        "count_rust_haml_z_d2b734137ab56188"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2b734137ab56188)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2b734137ab56188)]
    fn rust_d2b734137ab56188(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2b734137ab56188"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2b734137ab56188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2B734137AB56188,
        GROUP_NAME,
        "count_rust_haml_z_d2b734137ab56188"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2b734137ab56188)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2b734137ab56188)]
    fn reference_d2b734137ab56188(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2b734137ab56188"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b38966480b2f8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B38966480B2F8DC,
        GROUP_NAME,
        "count_pcre_w_s_w_s_7b38966480b2f8dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b38966480b2f8dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b38966480b2f8dc)]
    fn native_7b38966480b2f8dc(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b38966480b2f8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b38966480b2f8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B38966480B2F8DC,
        GROUP_NAME,
        "count_rust_w_s_w_s_7b38966480b2f8dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b38966480b2f8dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b38966480b2f8dc)]
    fn rust_7b38966480b2f8dc(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b38966480b2f8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b38966480b2f8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B38966480B2F8DC,
        GROUP_NAME,
        "count_rust_w_s_w_s_7b38966480b2f8dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b38966480b2f8dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b38966480b2f8dc)]
    fn reference_7b38966480b2f8dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b38966480b2f8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c627bab69f7fba20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C627BAB69F7FBA20,
        GROUP_NAME,
        "count_pcre_scheme_https_host_port_c627bab69f7fba20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::space_run(args = (8usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::alternating(args = (10usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c627bab69f7fba20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c627bab69f7fba20)]
    fn native_c627bab69f7fba20(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c627bab69f7fba20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c627bab69f7fba20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C627BAB69F7FBA20,
        GROUP_NAME,
        "count_rust_scheme_https_host_port_c627bab69f7fba20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c627bab69f7fba20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c627bab69f7fba20)]
    fn rust_c627bab69f7fba20(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c627bab69f7fba20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c627bab69f7fba20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C627BAB69F7FBA20,
        GROUP_NAME,
        "count_rust_scheme_https_host_port_c627bab69f7fba20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c627bab69f7fba20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c627bab69f7fba20)]
    fn reference_c627bab69f7fba20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c627bab69f7fba20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_645100549540fb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_645100549540FB80,
        GROUP_NAME,
        "count_pcre_g_cc_d_d_645100549540fb80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_645100549540fb80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_645100549540fb80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_645100549540fb80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_645100549540fb80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_645100549540fb80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_645100549540fb80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_645100549540fb80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_645100549540fb80)]
    #[bench::space_run(args = (8usize), setup = setup_native_645100549540fb80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_645100549540fb80)]
    #[bench::alternating(args = (10usize), setup = setup_native_645100549540fb80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_645100549540fb80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_645100549540fb80)]
    fn native_645100549540fb80(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_645100549540fb80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_645100549540fb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_645100549540FB80,
        GROUP_NAME,
        "count_rust_g_cc_d_d_645100549540fb80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_645100549540fb80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_645100549540fb80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_645100549540fb80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_645100549540fb80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_645100549540fb80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_645100549540fb80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_645100549540fb80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_645100549540fb80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_645100549540fb80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_645100549540fb80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_645100549540fb80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_645100549540fb80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_645100549540fb80)]
    fn rust_645100549540fb80(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_645100549540fb80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_645100549540fb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_645100549540FB80,
        GROUP_NAME,
        "count_rust_g_cc_d_d_645100549540fb80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_645100549540fb80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_645100549540fb80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_645100549540fb80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_645100549540fb80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_645100549540fb80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_645100549540fb80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_645100549540fb80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_645100549540fb80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_645100549540fb80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_645100549540fb80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_645100549540fb80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_645100549540fb80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_645100549540fb80)]
    fn reference_645100549540fb80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_645100549540fb80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2296cb35887bcc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2296CB35887BCC2,
        GROUP_NAME,
        "count_pcre_d_d_ee_d_f2296cb35887bcc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2296cb35887bcc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2296cb35887bcc2)]
    fn native_f2296cb35887bcc2(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2296cb35887bcc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2296cb35887bcc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2296CB35887BCC2,
        GROUP_NAME,
        "count_rust_d_d_ee_d_f2296cb35887bcc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2296cb35887bcc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2296cb35887bcc2)]
    fn rust_f2296cb35887bcc2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2296cb35887bcc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2296cb35887bcc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2296CB35887BCC2,
        GROUP_NAME,
        "count_rust_d_d_ee_d_f2296cb35887bcc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2296cb35887bcc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2296cb35887bcc2)]
    fn reference_f2296cb35887bcc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2296cb35887bcc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_463b07077d69a0a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_463B07077D69A0A0,
        GROUP_NAME,
        "count_pcre_m_d_6_d_463b07077d69a0a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_463b07077d69a0a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_463b07077d69a0a0)]
    fn native_463b07077d69a0a0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_463b07077d69a0a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_463b07077d69a0a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_463B07077D69A0A0,
        GROUP_NAME,
        "count_rust_m_d_6_d_463b07077d69a0a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_463b07077d69a0a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_463b07077d69a0a0)]
    fn rust_463b07077d69a0a0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_463b07077d69a0a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_463b07077d69a0a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_463B07077D69A0A0,
        GROUP_NAME,
        "count_rust_m_d_6_d_463b07077d69a0a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_463b07077d69a0a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_463b07077d69a0a0)]
    fn reference_463b07077d69a0a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_463b07077d69a0a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ddb834727b98b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DDB834727B98B6E,
        GROUP_NAME,
        "count_pcre_w_d_d_1ddb834727b98b6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ddb834727b98b6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ddb834727b98b6e)]
    fn native_1ddb834727b98b6e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ddb834727b98b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ddb834727b98b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DDB834727B98B6E, GROUP_NAME, "count_rust_w_d_d_1ddb834727b98b6e")]
    #[bench::empty(args = (0usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ddb834727b98b6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ddb834727b98b6e)]
    fn rust_1ddb834727b98b6e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ddb834727b98b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ddb834727b98b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DDB834727B98B6E,
        GROUP_NAME,
        "count_rust_w_d_d_1ddb834727b98b6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ddb834727b98b6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ddb834727b98b6e)]
    fn reference_1ddb834727b98b6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ddb834727b98b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bd67caa60405393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BD67CAA60405393,
        GROUP_NAME,
        "count_pcre_t_d_d_3bd67caa60405393"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bd67caa60405393)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bd67caa60405393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bd67caa60405393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bd67caa60405393)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bd67caa60405393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bd67caa60405393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bd67caa60405393)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bd67caa60405393)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bd67caa60405393)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bd67caa60405393)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bd67caa60405393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bd67caa60405393)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bd67caa60405393)]
    fn native_3bd67caa60405393(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bd67caa60405393"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bd67caa60405393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BD67CAA60405393, GROUP_NAME, "count_rust_t_d_d_3bd67caa60405393")]
    #[bench::empty(args = (0usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bd67caa60405393)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bd67caa60405393)]
    fn rust_3bd67caa60405393(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bd67caa60405393"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bd67caa60405393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BD67CAA60405393,
        GROUP_NAME,
        "count_rust_t_d_d_3bd67caa60405393"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bd67caa60405393)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bd67caa60405393)]
    fn reference_3bd67caa60405393(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bd67caa60405393"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75c021cf3900d649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75C021CF3900D649,
        GROUP_NAME,
        "count_pcre_https_player_mux_com_75c021cf3900d649"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75c021cf3900d649)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75c021cf3900d649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75c021cf3900d649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75c021cf3900d649)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75c021cf3900d649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75c021cf3900d649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75c021cf3900d649)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75c021cf3900d649)]
    #[bench::space_run(args = (8usize), setup = setup_native_75c021cf3900d649)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75c021cf3900d649)]
    #[bench::alternating(args = (10usize), setup = setup_native_75c021cf3900d649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75c021cf3900d649)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75c021cf3900d649)]
    fn native_75c021cf3900d649(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75c021cf3900d649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75c021cf3900d649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75C021CF3900D649,
        GROUP_NAME,
        "count_rust_https_player_mux_com_75c021cf3900d649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75c021cf3900d649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75c021cf3900d649)]
    fn rust_75c021cf3900d649(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75c021cf3900d649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75c021cf3900d649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75C021CF3900D649,
        GROUP_NAME,
        "count_rust_https_player_mux_com_75c021cf3900d649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75c021cf3900d649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75c021cf3900d649)]
    fn reference_75c021cf3900d649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75c021cf3900d649"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab205a6a7d32f0a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB205A6A7D32F0A2,
        GROUP_NAME,
        "count_pcre_systems_actions_inc_ab205a6a7d32f0a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab205a6a7d32f0a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab205a6a7d32f0a2)]
    fn native_ab205a6a7d32f0a2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab205a6a7d32f0a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab205a6a7d32f0a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB205A6A7D32F0A2,
        GROUP_NAME,
        "count_rust_systems_actions_inc_ab205a6a7d32f0a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab205a6a7d32f0a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab205a6a7d32f0a2)]
    fn rust_ab205a6a7d32f0a2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab205a6a7d32f0a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab205a6a7d32f0a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB205A6A7D32F0A2,
        GROUP_NAME,
        "count_rust_systems_actions_inc_ab205a6a7d32f0a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab205a6a7d32f0a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab205a6a7d32f0a2)]
    fn reference_ab205a6a7d32f0a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab205a6a7d32f0a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_904f4943ee56645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_904F4943EE56645A,
        GROUP_NAME,
        "count_pcre_systems_actions_inc_904f4943ee56645a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_904f4943ee56645a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_904f4943ee56645a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_904f4943ee56645a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_904f4943ee56645a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_904f4943ee56645a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_904f4943ee56645a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_904f4943ee56645a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_904f4943ee56645a)]
    #[bench::space_run(args = (8usize), setup = setup_native_904f4943ee56645a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_904f4943ee56645a)]
    #[bench::alternating(args = (10usize), setup = setup_native_904f4943ee56645a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_904f4943ee56645a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_904f4943ee56645a)]
    fn native_904f4943ee56645a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_904f4943ee56645a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_904f4943ee56645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_904F4943EE56645A,
        GROUP_NAME,
        "count_rust_systems_actions_inc_904f4943ee56645a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_904f4943ee56645a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_904f4943ee56645a)]
    fn rust_904f4943ee56645a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_904f4943ee56645a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_904f4943ee56645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_904F4943EE56645A,
        GROUP_NAME,
        "count_rust_systems_actions_inc_904f4943ee56645a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_904f4943ee56645a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_904f4943ee56645a)]
    fn reference_904f4943ee56645a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_904f4943ee56645a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2445398c8ed88f99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2445398C8ED88F99,
        GROUP_NAME,
        "count_pcre_css_less_sass_scss_2445398c8ed88f99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::space_run(args = (8usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::alternating(args = (10usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2445398c8ed88f99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2445398c8ed88f99)]
    fn native_2445398c8ed88f99(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2445398c8ed88f99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2445398c8ed88f99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2445398C8ED88F99,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_2445398c8ed88f99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2445398c8ed88f99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2445398c8ed88f99)]
    fn rust_2445398c8ed88f99(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2445398c8ed88f99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2445398c8ed88f99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2445398C8ED88F99,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_2445398c8ed88f99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2445398c8ed88f99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2445398c8ed88f99)]
    fn reference_2445398c8ed88f99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2445398c8ed88f99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9056a7a758f0ec78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9056A7A758F0EC78,
        GROUP_NAME,
        "count_rust_a_s_s_perl_9056a7a758f0ec78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9056a7a758f0ec78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9056a7a758f0ec78)]
    fn rust_9056a7a758f0ec78(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9056a7a758f0ec78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9056a7a758f0ec78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9056A7A758F0EC78,
        GROUP_NAME,
        "count_rust_a_s_s_perl_9056a7a758f0ec78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9056a7a758f0ec78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9056a7a758f0ec78)]
    fn reference_9056a7a758f0ec78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9056a7a758f0ec78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0247b4105bfde55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0247B4105BFDE55,
        GROUP_NAME,
        "count_pcre_t_deprecated_t_r_a0247b4105bfde55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0247b4105bfde55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0247b4105bfde55)]
    fn native_a0247b4105bfde55(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0247b4105bfde55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0247b4105bfde55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0247B4105BFDE55,
        GROUP_NAME,
        "count_rust_t_deprecated_t_r_a0247b4105bfde55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0247b4105bfde55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0247b4105bfde55)]
    fn rust_a0247b4105bfde55(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0247b4105bfde55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0247b4105bfde55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0247B4105BFDE55,
        GROUP_NAME,
        "count_rust_t_deprecated_t_r_a0247b4105bfde55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0247b4105bfde55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0247b4105bfde55)]
    fn reference_a0247b4105bfde55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0247b4105bfde55"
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
                criterion::BenchmarkId::new(RUST_0690921D658237C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0690921d658237c3(regime);
                    bencher.iter(|| rust_0690921d658237c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0690921D658237C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0690921d658237c3(regime);
                    bencher.iter(|| reference_0690921d658237c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0149AD6E9823C29B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0149ad6e9823c29b(regime);
                    bencher.iter(|| rust_0149ad6e9823c29b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0149AD6E9823C29B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0149ad6e9823c29b(regime);
                    bencher.iter(|| reference_0149ad6e9823c29b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C7E40C8A4C50226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c7e40c8a4c50226(regime);
                    bencher.iter(|| native_2c7e40c8a4c50226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C7E40C8A4C50226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c7e40c8a4c50226(regime);
                    bencher.iter(|| rust_2c7e40c8a4c50226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C7E40C8A4C50226.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c7e40c8a4c50226(regime);
                    bencher.iter(|| reference_2c7e40c8a4c50226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E022C7A077246FCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e022c7a077246fce(regime);
                    bencher.iter(|| rust_e022c7a077246fce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E022C7A077246FCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e022c7a077246fce(regime);
                    bencher.iter(|| reference_e022c7a077246fce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F16B717D53948BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f16b717d53948ba(regime);
                    bencher.iter(|| native_2f16b717d53948ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F16B717D53948BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f16b717d53948ba(regime);
                    bencher.iter(|| rust_2f16b717d53948ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F16B717D53948BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f16b717d53948ba(regime);
                    bencher.iter(|| reference_2f16b717d53948ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F18704A271CCFB59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f18704a271ccfb59(regime);
                    bencher.iter(|| native_f18704a271ccfb59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F18704A271CCFB59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f18704a271ccfb59(regime);
                    bencher.iter(|| rust_f18704a271ccfb59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F18704A271CCFB59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f18704a271ccfb59(regime);
                    bencher.iter(|| reference_f18704a271ccfb59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE09D0706501B2B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe09d0706501b2b6(regime);
                    bencher.iter(|| native_fe09d0706501b2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE09D0706501B2B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe09d0706501b2b6(regime);
                    bencher.iter(|| rust_fe09d0706501b2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE09D0706501B2B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe09d0706501b2b6(regime);
                    bencher.iter(|| reference_fe09d0706501b2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF7934773B7B0B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef7934773b7b0b0c(regime);
                    bencher.iter(|| rust_ef7934773b7b0b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF7934773B7B0B0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef7934773b7b0b0c(regime);
                    bencher.iter(|| reference_ef7934773b7b0b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BED961FCBB33B312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bed961fcbb33b312(regime);
                    bencher.iter(|| native_bed961fcbb33b312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BED961FCBB33B312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bed961fcbb33b312(regime);
                    bencher.iter(|| rust_bed961fcbb33b312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BED961FCBB33B312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bed961fcbb33b312(regime);
                    bencher.iter(|| reference_bed961fcbb33b312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17801DB503D21927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17801db503d21927(regime);
                    bencher.iter(|| rust_17801db503d21927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17801DB503D21927.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17801db503d21927(regime);
                    bencher.iter(|| reference_17801db503d21927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_919A1D6B568AFEA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_919a1d6b568afea8(regime);
                    bencher.iter(|| native_919a1d6b568afea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_919A1D6B568AFEA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_919a1d6b568afea8(regime);
                    bencher.iter(|| rust_919a1d6b568afea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_919A1D6B568AFEA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_919a1d6b568afea8(regime);
                    bencher.iter(|| reference_919a1d6b568afea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC07777D98130E4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec07777d98130e4d(regime);
                    bencher.iter(|| native_ec07777d98130e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC07777D98130E4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec07777d98130e4d(regime);
                    bencher.iter(|| rust_ec07777d98130e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC07777D98130E4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec07777d98130e4d(regime);
                    bencher.iter(|| reference_ec07777d98130e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69860E2EED56BA47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69860e2eed56ba47(regime);
                    bencher.iter(|| native_69860e2eed56ba47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69860E2EED56BA47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69860e2eed56ba47(regime);
                    bencher.iter(|| rust_69860e2eed56ba47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69860E2EED56BA47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69860e2eed56ba47(regime);
                    bencher.iter(|| reference_69860e2eed56ba47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61D43CC4A289B923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61d43cc4a289b923(regime);
                    bencher.iter(|| native_61d43cc4a289b923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61D43CC4A289B923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61d43cc4a289b923(regime);
                    bencher.iter(|| rust_61d43cc4a289b923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61D43CC4A289B923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61d43cc4a289b923(regime);
                    bencher.iter(|| reference_61d43cc4a289b923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3EF82109866F5A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3ef82109866f5a7(regime);
                    bencher.iter(|| native_f3ef82109866f5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3EF82109866F5A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3ef82109866f5a7(regime);
                    bencher.iter(|| rust_f3ef82109866f5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3EF82109866F5A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3ef82109866f5a7(regime);
                    bencher.iter(|| reference_f3ef82109866f5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9DE100B51B166C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9de100b51b166c7(regime);
                    bencher.iter(|| native_b9de100b51b166c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9DE100B51B166C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9de100b51b166c7(regime);
                    bencher.iter(|| rust_b9de100b51b166c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9DE100B51B166C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9de100b51b166c7(regime);
                    bencher.iter(|| reference_b9de100b51b166c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B78F90377B54CC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b78f90377b54cc1(regime);
                    bencher.iter(|| native_2b78f90377b54cc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B78F90377B54CC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b78f90377b54cc1(regime);
                    bencher.iter(|| rust_2b78f90377b54cc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B78F90377B54CC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b78f90377b54cc1(regime);
                    bencher.iter(|| reference_2b78f90377b54cc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A45F04B04A4B5EE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a45f04b04a4b5ee1(regime);
                    bencher.iter(|| native_a45f04b04a4b5ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A45F04B04A4B5EE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a45f04b04a4b5ee1(regime);
                    bencher.iter(|| rust_a45f04b04a4b5ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A45F04B04A4B5EE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a45f04b04a4b5ee1(regime);
                    bencher.iter(|| reference_a45f04b04a4b5ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2B734137AB56188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2b734137ab56188(regime);
                    bencher.iter(|| native_d2b734137ab56188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2B734137AB56188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2b734137ab56188(regime);
                    bencher.iter(|| rust_d2b734137ab56188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2B734137AB56188.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2b734137ab56188(regime);
                    bencher.iter(|| reference_d2b734137ab56188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B38966480B2F8DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b38966480b2f8dc(regime);
                    bencher.iter(|| native_7b38966480b2f8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B38966480B2F8DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b38966480b2f8dc(regime);
                    bencher.iter(|| rust_7b38966480b2f8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B38966480B2F8DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b38966480b2f8dc(regime);
                    bencher.iter(|| reference_7b38966480b2f8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C627BAB69F7FBA20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c627bab69f7fba20(regime);
                    bencher.iter(|| native_c627bab69f7fba20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C627BAB69F7FBA20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c627bab69f7fba20(regime);
                    bencher.iter(|| rust_c627bab69f7fba20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C627BAB69F7FBA20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c627bab69f7fba20(regime);
                    bencher.iter(|| reference_c627bab69f7fba20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_645100549540FB80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_645100549540fb80(regime);
                    bencher.iter(|| native_645100549540fb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_645100549540FB80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_645100549540fb80(regime);
                    bencher.iter(|| rust_645100549540fb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_645100549540FB80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_645100549540fb80(regime);
                    bencher.iter(|| reference_645100549540fb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2296CB35887BCC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2296cb35887bcc2(regime);
                    bencher.iter(|| native_f2296cb35887bcc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2296CB35887BCC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2296cb35887bcc2(regime);
                    bencher.iter(|| rust_f2296cb35887bcc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2296CB35887BCC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2296cb35887bcc2(regime);
                    bencher.iter(|| reference_f2296cb35887bcc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_463B07077D69A0A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_463b07077d69a0a0(regime);
                    bencher.iter(|| native_463b07077d69a0a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_463B07077D69A0A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_463b07077d69a0a0(regime);
                    bencher.iter(|| rust_463b07077d69a0a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_463B07077D69A0A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_463b07077d69a0a0(regime);
                    bencher.iter(|| reference_463b07077d69a0a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DDB834727B98B6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ddb834727b98b6e(regime);
                    bencher.iter(|| native_1ddb834727b98b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DDB834727B98B6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ddb834727b98b6e(regime);
                    bencher.iter(|| rust_1ddb834727b98b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DDB834727B98B6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ddb834727b98b6e(regime);
                    bencher.iter(|| reference_1ddb834727b98b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BD67CAA60405393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bd67caa60405393(regime);
                    bencher.iter(|| native_3bd67caa60405393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BD67CAA60405393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bd67caa60405393(regime);
                    bencher.iter(|| rust_3bd67caa60405393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BD67CAA60405393.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bd67caa60405393(regime);
                    bencher.iter(|| reference_3bd67caa60405393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75C021CF3900D649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75c021cf3900d649(regime);
                    bencher.iter(|| native_75c021cf3900d649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75C021CF3900D649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75c021cf3900d649(regime);
                    bencher.iter(|| rust_75c021cf3900d649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75C021CF3900D649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75c021cf3900d649(regime);
                    bencher.iter(|| reference_75c021cf3900d649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB205A6A7D32F0A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab205a6a7d32f0a2(regime);
                    bencher.iter(|| native_ab205a6a7d32f0a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB205A6A7D32F0A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab205a6a7d32f0a2(regime);
                    bencher.iter(|| rust_ab205a6a7d32f0a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB205A6A7D32F0A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab205a6a7d32f0a2(regime);
                    bencher.iter(|| reference_ab205a6a7d32f0a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_904F4943EE56645A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_904f4943ee56645a(regime);
                    bencher.iter(|| native_904f4943ee56645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_904F4943EE56645A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_904f4943ee56645a(regime);
                    bencher.iter(|| rust_904f4943ee56645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_904F4943EE56645A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_904f4943ee56645a(regime);
                    bencher.iter(|| reference_904f4943ee56645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2445398C8ED88F99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2445398c8ed88f99(regime);
                    bencher.iter(|| native_2445398c8ed88f99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2445398C8ED88F99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2445398c8ed88f99(regime);
                    bencher.iter(|| rust_2445398c8ed88f99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2445398C8ED88F99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2445398c8ed88f99(regime);
                    bencher.iter(|| reference_2445398c8ed88f99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9056A7A758F0EC78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9056a7a758f0ec78(regime);
                    bencher.iter(|| rust_9056a7a758f0ec78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9056A7A758F0EC78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9056a7a758f0ec78(regime);
                    bencher.iter(|| reference_9056a7a758f0ec78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0247B4105BFDE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0247b4105bfde55(regime);
                    bencher.iter(|| native_a0247b4105bfde55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0247B4105BFDE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0247b4105bfde55(regime);
                    bencher.iter(|| rust_a0247b4105bfde55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0247B4105BFDE55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0247b4105bfde55(regime);
                    bencher.iter(|| reference_a0247b4105bfde55(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0690921D658237C3 , REFERENCE_0690921D658237C3 , RUST_0149AD6E9823C29B , REFERENCE_0149AD6E9823C29B , NATIVE_2C7E40C8A4C50226 , RUST_2C7E40C8A4C50226 , REFERENCE_2C7E40C8A4C50226 , RUST_E022C7A077246FCE , REFERENCE_E022C7A077246FCE , NATIVE_2F16B717D53948BA , RUST_2F16B717D53948BA , REFERENCE_2F16B717D53948BA , NATIVE_F18704A271CCFB59 , RUST_F18704A271CCFB59 , REFERENCE_F18704A271CCFB59 , NATIVE_FE09D0706501B2B6 , RUST_FE09D0706501B2B6 , REFERENCE_FE09D0706501B2B6 , RUST_EF7934773B7B0B0C , REFERENCE_EF7934773B7B0B0C , NATIVE_BED961FCBB33B312 , RUST_BED961FCBB33B312 , REFERENCE_BED961FCBB33B312 , RUST_17801DB503D21927 , REFERENCE_17801DB503D21927 , NATIVE_919A1D6B568AFEA8 , RUST_919A1D6B568AFEA8 , REFERENCE_919A1D6B568AFEA8 , NATIVE_EC07777D98130E4D , RUST_EC07777D98130E4D , REFERENCE_EC07777D98130E4D , NATIVE_69860E2EED56BA47 , RUST_69860E2EED56BA47 , REFERENCE_69860E2EED56BA47 , NATIVE_61D43CC4A289B923 , RUST_61D43CC4A289B923 , REFERENCE_61D43CC4A289B923 , NATIVE_F3EF82109866F5A7 , RUST_F3EF82109866F5A7 , REFERENCE_F3EF82109866F5A7 , NATIVE_B9DE100B51B166C7 , RUST_B9DE100B51B166C7 , REFERENCE_B9DE100B51B166C7 , NATIVE_2B78F90377B54CC1 , RUST_2B78F90377B54CC1 , REFERENCE_2B78F90377B54CC1 , NATIVE_A45F04B04A4B5EE1 , RUST_A45F04B04A4B5EE1 , REFERENCE_A45F04B04A4B5EE1 , NATIVE_D2B734137AB56188 , RUST_D2B734137AB56188 , REFERENCE_D2B734137AB56188 , NATIVE_7B38966480B2F8DC , RUST_7B38966480B2F8DC , REFERENCE_7B38966480B2F8DC , NATIVE_C627BAB69F7FBA20 , RUST_C627BAB69F7FBA20 , REFERENCE_C627BAB69F7FBA20 , NATIVE_645100549540FB80 , RUST_645100549540FB80 , REFERENCE_645100549540FB80 , NATIVE_F2296CB35887BCC2 , RUST_F2296CB35887BCC2 , REFERENCE_F2296CB35887BCC2 , NATIVE_463B07077D69A0A0 , RUST_463B07077D69A0A0 , REFERENCE_463B07077D69A0A0 , NATIVE_1DDB834727B98B6E , RUST_1DDB834727B98B6E , REFERENCE_1DDB834727B98B6E , NATIVE_3BD67CAA60405393 , RUST_3BD67CAA60405393 , REFERENCE_3BD67CAA60405393 , NATIVE_75C021CF3900D649 , RUST_75C021CF3900D649 , REFERENCE_75C021CF3900D649 , NATIVE_AB205A6A7D32F0A2 , RUST_AB205A6A7D32F0A2 , REFERENCE_AB205A6A7D32F0A2 , NATIVE_904F4943EE56645A , RUST_904F4943EE56645A , REFERENCE_904F4943EE56645A , NATIVE_2445398C8ED88F99 , RUST_2445398C8ED88F99 , REFERENCE_2445398C8ED88F99 , RUST_9056A7A758F0EC78 , REFERENCE_9056A7A758F0EC78 , NATIVE_A0247B4105BFDE55 , RUST_A0247B4105BFDE55 , REFERENCE_A0247B4105BFDE55] , } , } ,);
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
