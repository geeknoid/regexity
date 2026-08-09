//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_001";
regexity::regex!(Native0, "[\\s\"]+(@.+)+\"?", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\s\"]+(@.+)+\"?", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\d+(?:\\.\\d+)?\\s*[-~—至到]\\s*\\d+(?:\\.\\d+)?\\s*秒",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\d+(?:\\.\\d+)?\\s*[-~—至到]\\s*\\d+(?:\\.\\d+)?\\s*秒",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\s{4,}\"?(?P<package>.+?)\"?:?\\s\"?(?:(?P<protocol>\\S+?):)?(?P<version>[^\"]+)\"?",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\s{4,}\"?(?P<package>.+?)\"?:?\\s\"?(?:(?P<protocol>\\S+?):)?(?P<version>[^\"]+)\"?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\s+DATASPACE\\s+(\\w+)(\\s+\\{\\s+\\((.*?)\\).*?)?\\n",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\s+DATASPACE\\s+(\\w+)(\\s+\\{\\s+\\((.*?)\\).*?)?\\n",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\d+\\.(\\d+(\\.)?)*?-", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\d+\\.(\\d+(\\.)?)*?-", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[ \\t]*\\[c\\d{3,}(?:\\s*[,;]\\s*c\\d{3,})*\\]",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[ \\t]*\\[c\\d{3,}(?:\\s*[,;]\\s*c\\d{3,})*\\]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\s*(\\d+) files? changed(?:, (\\d+) insertions?\\(\\+\\))?(?:, (\\d+) deletions?\\(-\\))?",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\s*(\\d+) files? changed(?:, (\\d+) insertions?\\(\\+\\))?(?:, (\\d+) deletions?\\(-\\))?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[\\w./\\\\+@-]*[A-Za-z][\\w./\\\\+@-]*:\\d+(?::\\d+)?",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[\\w./\\\\+@-]*[A-Za-z][\\w./\\\\+@-]*:\\d+(?::\\d+)?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}:\\d+(?::\\d+)?",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}:\\d+(?::\\d+)?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}\\(\\d+(?:,\\d+)?\\)",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}\\(\\d+(?:,\\d+)?\\)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\S+://)?(\\S+\\:\\S+@)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\S+://)?(\\S+\\:\\S+@)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(un)?signed(\\s+\\w+)?\\s+immediate",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(un)?signed(\\s+\\w+)?\\s+immediate",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:PowerShell\\s+)?(\\d+\\.\\d+)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:PowerShell\\s+)?(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i:v?)\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?(?:\\+[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?i:v?)\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?(?:\\+[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "/?[\\w@+~-][\\w@+~.-]*(?:/[\\w@+~-][\\w@+~.-]*)+(?::\\d+)?",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "/?[\\w@+~-][\\w@+~.-]*(?:/[\\w@+~-][\\w@+~.-]*)+(?::\\d+)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)START(?:\\s+WITH)?\\s+(-?\\d+)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)START(?:\\s+WITH)?\\s+(-?\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:📦|◈|❖)\\s*([\\d.,]+)(?:\\s*/\\s*[\\d.,]+)?\\s*([KMGTP]?B)",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:📦|◈|❖)\\s*([\\d.,]+)(?:\\s*/\\s*[\\d.,]+)?\\s*([KMGTP]?B)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\]\\(([^)#\\s]+\\.md)(?:#[^)]*)?\\)",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\]\\(([^)#\\s]+\\.md)(?:#[^)]*)?\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "tdbctl-(\\d+)\\.?(\\d+)?\\.?(\\d+)?",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "tdbctl-(\\d+)\\.?(\\d+)?\\.?(\\d+)?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "TiDB-CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "TiDB-CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[(](\\w+[|])+\\w+[)]", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[(](\\w+[|])+\\w+[)]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "git version\\s+(\\d+\\.\\d+(?:\\.\\d+)?)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "git version\\s+(\\d+\\.\\d+(?:\\.\\d+)?)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "<!--\\s+(@.+)+\\s+-->", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "<!--\\s+(@.+)+\\s+-->", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ":\\w+(\\[.+?\\])?", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ":\\w+(\\[.+?\\])?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Release Version:\\s*(v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?|CLOUD\\.\\d{6}\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Release Version:\\s*(v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?|CLOUD\\.\\d{6}\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "::\\s*[a-zA-Z_][\\w]*(\\s+[a-zA-Z_][\\w]*)*(\\s*\\(\\s*\\d+(\\s*,\\s*\\d+)?\\s*\\))?(\\s*\\[\\s*\\])?",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "::\\s*[a-zA-Z_][\\w]*(\\s+[a-zA-Z_][\\w]*)*(\\s*\\(\\s*\\d+(\\s*,\\s*\\d+)?\\s*\\))?(\\s*\\[\\s*\\])?",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "--effort\\s*(?:<[^>]+>)?\\s*(?:Effort level[^(]*)?\\(([^)]+)\\)",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "--effort\\s*(?:<[^>]+>)?\\s*(?:Effort level[^(]*)?\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "Release Version:\\s*CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "Release Version:\\s*CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "jinzhu/gorm(@.*)?/.*.go", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "jinzhu/gorm(@.*)?/.*.go", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5722usize,
        id: "acbd9f491e969037",
        pattern: "[\\s\"]+(@.+)+\"?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/readme_config_includer/generator.go",
        dialect: "go",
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
        index: 16469usize,
        id: "ab72abe774b3bab4",
        pattern: "\\d+(?:\\.\\d+)?\\s*[-~—至到]\\s*\\d+(?:\\.\\d+)?\\s*秒",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ddcat-ai/open-ai-canvas/blob/4f07daae9ec3b4e4cb0a8cd35a6e0c1a4b593f29/backend/internal/service/storyboard.go#L361",
        dialect: "go",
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
        index: 8370usize,
        id: "afa4800d987908bf",
        pattern: "\\s{4,}\"?(?P<package>.+?)\"?:?\\s\"?(?:(?P<protocol>\\S+?):)?(?P<version>[^\"]+)\"?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/nodejs/yarn/parse.go",
        dialect: "go",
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
        index: 15782usize,
        id: "907b454e97762cc3",
        pattern: "\\s+DATASPACE\\s+(\\w+)(\\s+\\{\\s+\\((.*?)\\).*?)?\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gomlx/gomlx/blob/7374859ff9eaac7f4b807bef770e64f75b3b1d7d/examples/inceptionv3/hdf5/hdf5.go#L156",
        dialect: "go",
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
        index: 15763usize,
        id: "eb5dd85241fb478a",
        pattern: "\\d+\\.(\\d+(\\.)?)*?-",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/release/build.go#L269",
        dialect: "go",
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
        index: 16422usize,
        id: "3b68beb1db1db702",
        pattern: "[ \\t]*\\[c\\d{3,}(?:\\s*[,;]\\s*c\\d{3,})*\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tencent/WeKnora/blob/84a35993d29c1d6f39ec7ef0b2455adf025d20c7/internal/application/service/wiki_page.go#L29",
        dialect: "go",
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
        index: 8211usize,
        id: "011a43f6c5d4f40f",
        pattern: "\\s*(\\d+) files? changed(?:, (\\d+) insertions?\\(\\+\\))?(?:, (\\d+) deletions?\\(-\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/diff2.go",
        dialect: "go",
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
        index: 15675usize,
        id: "ba853fa455f40fe4",
        pattern: "[\\w./\\\\+@-]*[A-Za-z][\\w./\\\\+@-]*:\\d+(?::\\d+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L73",
        dialect: "go",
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
        index: 15674usize,
        id: "523b64fc9d5612bf",
        pattern: "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}:\\d+(?::\\d+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L70",
        dialect: "go",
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
        index: 15676usize,
        id: "44c971d29efad5ac",
        pattern: "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}\\(\\d+(?:,\\d+)?\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L75",
        dialect: "go",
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
        index: 2672usize,
        id: "f8ba1427a6d48b2e",
        pattern: "(\\S+://)?(\\S+\\:\\S+@)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/couchbase/couchbase.go",
        dialect: "go",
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
        index: 15725usize,
        id: "7889b9025d27ae0f",
        pattern: "(un)?signed(\\s+\\w+)?\\s+immediate",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/sve/instruction.go#L49",
        dialect: "go",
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
        index: 16411usize,
        id: "970f40010cdb4120",
        pattern: "(?:PowerShell\\s+)?(\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wavetermdev/waveterm/blob/a4447c1563b2df285ab89e76c82f91e1a1a49c1e/pkg/util/shellutil/shellutil.go#L486",
        dialect: "go",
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
        index: 15841usize,
        id: "77d3509b89d5c446",
        pattern: "(?i:v?)\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?(?:\\+[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Rescenix/ResceneAgent/blob/f9fc278769c199c2d03993ed30b8c5a5d2c2474c/main-backend/internal/handler/updater.go#L798",
        dialect: "go",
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
        index: 16006usize,
        id: "cd9718d7cb9d9a39",
        pattern: "/?[\\w@+~-][\\w@+~.-]*(?:/[\\w@+~-][\\w@+~.-]*)+(?::\\d+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/context-labs/whip/blob/8bd76b2da29754cd8401d08d4d35e1a1966b20cb/internal/tui/links.go#L37",
        dialect: "go",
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
        index: 15854usize,
        id: "567cba02bac0c209",
        pattern: "(?i)START(?:\\s+WITH)?\\s+(-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L103",
        dialect: "go",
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
        index: 16452usize,
        id: "6bfaf0c21948dbb3",
        pattern: "(?:📦|◈|❖)\\s*([\\d.,]+)(?:\\s*/\\s*[\\d.,]+)?\\s*([KMGTP]?B)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L267",
        dialect: "go",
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
        index: 15788usize,
        id: "d553c93f0007ba76",
        pattern: "\\]\\(([^)#\\s]+\\.md)(?:#[^)]*)?\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DingTalk-Real-AI/dingtalk-workspace-cli/blob/838fde72fcc2f7ac9f5258f5fd42eae8b998571d/scripts/policy/multi-doc-skill-chain/main.go#L37",
        dialect: "go",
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
        index: 16147usize,
        id: "fae77ccf269648f8",
        pattern: "\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/talentohq/talento-cli/blob/abefefa4988bbcba1cb67e7cb288c0c7e5c6b1b4/internal/schema/validation.go#L26",
        dialect: "go",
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
        index: 16472usize,
        id: "043dcd08dd170c8f",
        pattern: "tdbctl-(\\d+)\\.?(\\d+)?\\.?(\\d+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/mysql/db-tools/dbactuator/pkg/components/spiderctl/add_spider_routing.go#L1014",
        dialect: "go",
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
        index: 15694usize,
        id: "720c5eecfcb06725",
        pattern: "TiDB-CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L398",
        dialect: "go",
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
        index: 15761usize,
        id: "77c95786d49a1b1e",
        pattern: "[(](\\w+[|])+\\w+[)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/compile/internal/ssa/_gen/rulegen.go#L1579",
        dialect: "go",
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
        index: 15759usize,
        id: "4e1da19bc27889a0",
        pattern: "git version\\s+(\\d+\\.\\d+(?:\\.\\d+)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/modfetch/codehost/git.go#L990",
        dialect: "go",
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
        index: 13789usize,
        id: "d80ef548922064fa",
        pattern: "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/build/parse.go",
        dialect: "go",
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
        index: 4219usize,
        id: "0758cef37e57a08b",
        pattern: "<!--\\s+(@.+)+\\s+-->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/readme_config_includer/generator.go",
        dialect: "go",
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
        index: 3734usize,
        id: "5a1d98f5f2fb0149",
        pattern: ":\\w+(\\[.+?\\])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/permalinks.go",
        dialect: "go",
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
        index: 15693usize,
        id: "f329c332cbb5f10d",
        pattern: "v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L396",
        dialect: "go",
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
        index: 15696usize,
        id: "55e83638498ead4d",
        pattern: "Release Version:\\s*(v\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?|CLOUD\\.\\d{6}\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L402",
        dialect: "go",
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
        index: 15882usize,
        id: "68d0b0cb801e3bdd",
        pattern: "::\\s*[a-zA-Z_][\\w]*(\\s+[a-zA-Z_][\\w]*)*(\\s*\\(\\s*\\d+(\\s*,\\s*\\d+)?\\s*\\))?(\\s*\\[\\s*\\])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L871",
        dialect: "go",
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
        index: 16681usize,
        id: "37d998b3111c9462",
        pattern: "--effort\\s*(?:<[^>]+>)?\\s*(?:Effort level[^(]*)?\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/NarakCODE/lenear-clone-v1/blob/c56c79d98dcf815e86e5def0dfeb1e81c27961d9/server/pkg/agent/thinking.go#L91",
        dialect: "go",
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
        index: 15695usize,
        id: "c6cc39d113ef745f",
        pattern: "Release Version:\\s*CLOUD\\.(\\d{4})(\\d{2})\\.(\\d+)([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L400",
        dialect: "go",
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
        index: 16346usize,
        id: "cd0246a947526484",
        pattern: "jinzhu/gorm(@.*)?/.*.go",
        engine: "Go regexp (RE2)",
        url: "https://github.com/goldenerr/base-gin/blob/27e917eed9f61aeee041f500be0b8231f6a3c9ba/base/jinzhu/gorm/utils.go#L28",
        dialect: "go",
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
    fn setup_rust_acbd9f491e969037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACBD9F491E969037, GROUP_NAME, "count_rust_s_acbd9f491e969037")]
    #[bench::empty(args = (0usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acbd9f491e969037)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acbd9f491e969037)]
    fn rust_acbd9f491e969037(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acbd9f491e969037"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acbd9f491e969037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACBD9F491E969037,
        GROUP_NAME,
        "count_rust_s_acbd9f491e969037"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acbd9f491e969037)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acbd9f491e969037)]
    fn reference_acbd9f491e969037(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acbd9f491e969037"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab72abe774b3bab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB72ABE774B3BAB4,
        GROUP_NAME,
        "count_rust_d_d_s_s_ab72abe774b3bab4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab72abe774b3bab4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab72abe774b3bab4)]
    fn rust_ab72abe774b3bab4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab72abe774b3bab4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab72abe774b3bab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB72ABE774B3BAB4,
        GROUP_NAME,
        "count_rust_d_d_s_s_ab72abe774b3bab4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab72abe774b3bab4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab72abe774b3bab4)]
    fn reference_ab72abe774b3bab4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab72abe774b3bab4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afa4800d987908bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFA4800D987908BF,
        GROUP_NAME,
        "count_rust_s_4_p_package_afa4800d987908bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afa4800d987908bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afa4800d987908bf)]
    fn rust_afa4800d987908bf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afa4800d987908bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afa4800d987908bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFA4800D987908BF,
        GROUP_NAME,
        "count_rust_s_4_p_package_afa4800d987908bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afa4800d987908bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afa4800d987908bf)]
    fn reference_afa4800d987908bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afa4800d987908bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_907b454e97762cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_907B454E97762CC3,
        GROUP_NAME,
        "count_rust_s_dataspace_s_w_907b454e97762cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_907b454e97762cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_907b454e97762cc3)]
    fn rust_907b454e97762cc3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_907b454e97762cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_907b454e97762cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_907B454E97762CC3,
        GROUP_NAME,
        "count_rust_s_dataspace_s_w_907b454e97762cc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_907b454e97762cc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_907b454e97762cc3)]
    fn reference_907b454e97762cc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_907b454e97762cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb5dd85241fb478a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB5DD85241FB478A, GROUP_NAME, "count_rust_d_d_eb5dd85241fb478a")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb5dd85241fb478a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb5dd85241fb478a)]
    fn rust_eb5dd85241fb478a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb5dd85241fb478a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb5dd85241fb478a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB5DD85241FB478A,
        GROUP_NAME,
        "count_rust_d_d_eb5dd85241fb478a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb5dd85241fb478a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb5dd85241fb478a)]
    fn reference_eb5dd85241fb478a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb5dd85241fb478a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b68beb1db1db702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B68BEB1DB1DB702,
        GROUP_NAME,
        "count_rust_t_c_d_3_3b68beb1db1db702"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b68beb1db1db702)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b68beb1db1db702)]
    fn rust_3b68beb1db1db702(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b68beb1db1db702"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b68beb1db1db702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B68BEB1DB1DB702,
        GROUP_NAME,
        "count_rust_t_c_d_3_3b68beb1db1db702"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b68beb1db1db702)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b68beb1db1db702)]
    fn reference_3b68beb1db1db702(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b68beb1db1db702"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_011a43f6c5d4f40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_011A43F6C5D4F40F,
        GROUP_NAME,
        "count_rust_s_d_files_changed_011a43f6c5d4f40f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_011a43f6c5d4f40f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_011a43f6c5d4f40f)]
    fn rust_011a43f6c5d4f40f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_011a43f6c5d4f40f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_011a43f6c5d4f40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_011A43F6C5D4F40F,
        GROUP_NAME,
        "count_rust_s_d_files_changed_011a43f6c5d4f40f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_011a43f6c5d4f40f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_011a43f6c5d4f40f)]
    fn reference_011a43f6c5d4f40f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_011a43f6c5d4f40f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba853fa455f40fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA853FA455F40FE4,
        GROUP_NAME,
        "count_rust_w_a_za_z_ba853fa455f40fe4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba853fa455f40fe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba853fa455f40fe4)]
    fn rust_ba853fa455f40fe4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba853fa455f40fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba853fa455f40fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA853FA455F40FE4,
        GROUP_NAME,
        "count_rust_w_a_za_z_ba853fa455f40fe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba853fa455f40fe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba853fa455f40fe4)]
    fn reference_ba853fa455f40fe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba853fa455f40fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_523b64fc9d5612bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_523B64FC9D5612BF,
        GROUP_NAME,
        "count_rust_w_w_2_a_523b64fc9d5612bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_523b64fc9d5612bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_523b64fc9d5612bf)]
    fn rust_523b64fc9d5612bf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_523b64fc9d5612bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_523b64fc9d5612bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_523B64FC9D5612BF,
        GROUP_NAME,
        "count_rust_w_w_2_a_523b64fc9d5612bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_523b64fc9d5612bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_523b64fc9d5612bf)]
    fn reference_523b64fc9d5612bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_523b64fc9d5612bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44c971d29efad5ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44C971D29EFAD5AC,
        GROUP_NAME,
        "count_rust_w_w_2_a_44c971d29efad5ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44c971d29efad5ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44c971d29efad5ac)]
    fn rust_44c971d29efad5ac(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44c971d29efad5ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c971d29efad5ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C971D29EFAD5AC,
        GROUP_NAME,
        "count_rust_w_w_2_a_44c971d29efad5ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c971d29efad5ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c971d29efad5ac)]
    fn reference_44c971d29efad5ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c971d29efad5ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8ba1427a6d48b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F8BA1427A6D48B2E, GROUP_NAME, "count_rust_s_s_s_f8ba1427a6d48b2e")]
    #[bench::empty(args = (0usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8ba1427a6d48b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8ba1427a6d48b2e)]
    fn rust_f8ba1427a6d48b2e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8ba1427a6d48b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8ba1427a6d48b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8BA1427A6D48B2E,
        GROUP_NAME,
        "count_rust_s_s_s_f8ba1427a6d48b2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8ba1427a6d48b2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8ba1427a6d48b2e)]
    fn reference_f8ba1427a6d48b2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8ba1427a6d48b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7889b9025d27ae0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7889B9025D27AE0F,
        GROUP_NAME,
        "count_rust_un_signed_s_w_7889b9025d27ae0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7889b9025d27ae0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7889b9025d27ae0f)]
    fn rust_7889b9025d27ae0f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7889b9025d27ae0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7889b9025d27ae0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7889B9025D27AE0F,
        GROUP_NAME,
        "count_rust_un_signed_s_w_7889b9025d27ae0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7889b9025d27ae0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7889b9025d27ae0f)]
    fn reference_7889b9025d27ae0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7889b9025d27ae0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_970f40010cdb4120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_970F40010CDB4120,
        GROUP_NAME,
        "count_rust_powershell_s_d_d_970f40010cdb4120"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::space_run(args = (8usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::alternating(args = (10usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_970f40010cdb4120)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_970f40010cdb4120)]
    fn rust_970f40010cdb4120(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_970f40010cdb4120"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_970f40010cdb4120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_970F40010CDB4120,
        GROUP_NAME,
        "count_rust_powershell_s_d_d_970f40010cdb4120"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_970f40010cdb4120)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_970f40010cdb4120)]
    fn reference_970f40010cdb4120(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_970f40010cdb4120"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77d3509b89d5c446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77D3509B89D5C446,
        GROUP_NAME,
        "count_rust_i_v_d_d_77d3509b89d5c446"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77d3509b89d5c446)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77d3509b89d5c446)]
    fn rust_77d3509b89d5c446(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77d3509b89d5c446"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77d3509b89d5c446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77D3509B89D5C446,
        GROUP_NAME,
        "count_rust_i_v_d_d_77d3509b89d5c446"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77d3509b89d5c446)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77d3509b89d5c446)]
    fn reference_77d3509b89d5c446(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77d3509b89d5c446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd9718d7cb9d9a39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD9718D7CB9D9A39,
        GROUP_NAME,
        "count_rust_w_w_w_w_cd9718d7cb9d9a39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd9718d7cb9d9a39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd9718d7cb9d9a39)]
    fn rust_cd9718d7cb9d9a39(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd9718d7cb9d9a39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd9718d7cb9d9a39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD9718D7CB9D9A39,
        GROUP_NAME,
        "count_rust_w_w_w_w_cd9718d7cb9d9a39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd9718d7cb9d9a39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd9718d7cb9d9a39)]
    fn reference_cd9718d7cb9d9a39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd9718d7cb9d9a39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_567cba02bac0c209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_567CBA02BAC0C209,
        GROUP_NAME,
        "count_rust_i_start_s_with_567cba02bac0c209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_567cba02bac0c209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_567cba02bac0c209)]
    fn rust_567cba02bac0c209(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_567cba02bac0c209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_567cba02bac0c209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_567CBA02BAC0C209,
        GROUP_NAME,
        "count_rust_i_start_s_with_567cba02bac0c209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_567cba02bac0c209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_567cba02bac0c209)]
    fn reference_567cba02bac0c209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_567cba02bac0c209"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bfaf0c21948dbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BFAF0C21948DBB3,
        GROUP_NAME,
        "count_rust_s_d_s_s_6bfaf0c21948dbb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bfaf0c21948dbb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bfaf0c21948dbb3)]
    fn rust_6bfaf0c21948dbb3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bfaf0c21948dbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bfaf0c21948dbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BFAF0C21948DBB3,
        GROUP_NAME,
        "count_rust_s_d_s_s_6bfaf0c21948dbb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bfaf0c21948dbb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bfaf0c21948dbb3)]
    fn reference_6bfaf0c21948dbb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bfaf0c21948dbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d553c93f0007ba76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D553C93F0007BA76, GROUP_NAME, "count_rust_s_md_d553c93f0007ba76")]
    #[bench::empty(args = (0usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d553c93f0007ba76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d553c93f0007ba76)]
    fn rust_d553c93f0007ba76(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d553c93f0007ba76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d553c93f0007ba76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D553C93F0007BA76,
        GROUP_NAME,
        "count_rust_s_md_d553c93f0007ba76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d553c93f0007ba76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d553c93f0007ba76)]
    fn reference_d553c93f0007ba76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d553c93f0007ba76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fae77ccf269648f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAE77CCF269648F8,
        GROUP_NAME,
        "count_rust_pattern_fae77ccf269648f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fae77ccf269648f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fae77ccf269648f8)]
    fn rust_fae77ccf269648f8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fae77ccf269648f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fae77ccf269648f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAE77CCF269648F8,
        GROUP_NAME,
        "count_rust_pattern_fae77ccf269648f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fae77ccf269648f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fae77ccf269648f8)]
    fn reference_fae77ccf269648f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fae77ccf269648f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_043dcd08dd170c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_043DCD08DD170C8F,
        GROUP_NAME,
        "count_rust_tdbctl_d_d_d_043dcd08dd170c8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_043dcd08dd170c8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_043dcd08dd170c8f)]
    fn rust_043dcd08dd170c8f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_043dcd08dd170c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_043dcd08dd170c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_043DCD08DD170C8F,
        GROUP_NAME,
        "count_rust_tdbctl_d_d_d_043dcd08dd170c8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_043dcd08dd170c8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_043dcd08dd170c8f)]
    fn reference_043dcd08dd170c8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_043dcd08dd170c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_720c5eecfcb06725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_720C5EECFCB06725,
        GROUP_NAME,
        "count_rust_tidb_cloud_d_4_720c5eecfcb06725"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::space_run(args = (8usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::alternating(args = (10usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_720c5eecfcb06725)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_720c5eecfcb06725)]
    fn rust_720c5eecfcb06725(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_720c5eecfcb06725"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_720c5eecfcb06725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_720C5EECFCB06725,
        GROUP_NAME,
        "count_rust_tidb_cloud_d_4_720c5eecfcb06725"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_720c5eecfcb06725)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_720c5eecfcb06725)]
    fn reference_720c5eecfcb06725(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_720c5eecfcb06725"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77c95786d49a1b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77C95786D49A1B1E, GROUP_NAME, "count_rust_w_w_77c95786d49a1b1e")]
    #[bench::empty(args = (0usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77c95786d49a1b1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77c95786d49a1b1e)]
    fn rust_77c95786d49a1b1e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77c95786d49a1b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77c95786d49a1b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77C95786D49A1B1E,
        GROUP_NAME,
        "count_rust_w_w_77c95786d49a1b1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77c95786d49a1b1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77c95786d49a1b1e)]
    fn reference_77c95786d49a1b1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77c95786d49a1b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e1da19bc27889a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E1DA19BC27889A0,
        GROUP_NAME,
        "count_rust_git_version_s_d_4e1da19bc27889a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e1da19bc27889a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e1da19bc27889a0)]
    fn rust_4e1da19bc27889a0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e1da19bc27889a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e1da19bc27889a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E1DA19BC27889A0,
        GROUP_NAME,
        "count_rust_git_version_s_d_4e1da19bc27889a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e1da19bc27889a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e1da19bc27889a0)]
    fn reference_4e1da19bc27889a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e1da19bc27889a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d80ef548922064fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D80EF548922064FA,
        GROUP_NAME,
        "count_rust_syncthing_s_v_s_d80ef548922064fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d80ef548922064fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d80ef548922064fa)]
    fn rust_d80ef548922064fa(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d80ef548922064fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d80ef548922064fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D80EF548922064FA,
        GROUP_NAME,
        "count_rust_syncthing_s_v_s_d80ef548922064fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d80ef548922064fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d80ef548922064fa)]
    fn reference_d80ef548922064fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d80ef548922064fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0758cef37e57a08b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0758CEF37E57A08B, GROUP_NAME, "count_rust_s_s_0758cef37e57a08b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0758cef37e57a08b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0758cef37e57a08b)]
    fn rust_0758cef37e57a08b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0758cef37e57a08b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0758cef37e57a08b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0758CEF37E57A08B,
        GROUP_NAME,
        "count_rust_s_s_0758cef37e57a08b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0758cef37e57a08b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0758cef37e57a08b)]
    fn reference_0758cef37e57a08b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0758cef37e57a08b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a1d98f5f2fb0149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5A1D98F5F2FB0149, GROUP_NAME, "count_rust_w_5a1d98f5f2fb0149")]
    #[bench::empty(args = (0usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a1d98f5f2fb0149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a1d98f5f2fb0149)]
    fn rust_5a1d98f5f2fb0149(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a1d98f5f2fb0149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a1d98f5f2fb0149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A1D98F5F2FB0149,
        GROUP_NAME,
        "count_rust_w_5a1d98f5f2fb0149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a1d98f5f2fb0149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a1d98f5f2fb0149)]
    fn reference_5a1d98f5f2fb0149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a1d98f5f2fb0149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f329c332cbb5f10d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F329C332CBB5F10D,
        GROUP_NAME,
        "count_rust_v_d_d_d_f329c332cbb5f10d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f329c332cbb5f10d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f329c332cbb5f10d)]
    fn rust_f329c332cbb5f10d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f329c332cbb5f10d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f329c332cbb5f10d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F329C332CBB5F10D,
        GROUP_NAME,
        "count_rust_v_d_d_d_f329c332cbb5f10d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f329c332cbb5f10d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f329c332cbb5f10d)]
    fn reference_f329c332cbb5f10d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f329c332cbb5f10d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55e83638498ead4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55E83638498EAD4D,
        GROUP_NAME,
        "count_rust_release_version_s_v_55e83638498ead4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55e83638498ead4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55e83638498ead4d)]
    fn rust_55e83638498ead4d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55e83638498ead4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55e83638498ead4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55E83638498EAD4D,
        GROUP_NAME,
        "count_rust_release_version_s_v_55e83638498ead4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55e83638498ead4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55e83638498ead4d)]
    fn reference_55e83638498ead4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55e83638498ead4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68d0b0cb801e3bdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68D0B0CB801E3BDD,
        GROUP_NAME,
        "count_rust_s_a_za_z_68d0b0cb801e3bdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68d0b0cb801e3bdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68d0b0cb801e3bdd)]
    fn rust_68d0b0cb801e3bdd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68d0b0cb801e3bdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68d0b0cb801e3bdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68D0B0CB801E3BDD,
        GROUP_NAME,
        "count_rust_s_a_za_z_68d0b0cb801e3bdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68d0b0cb801e3bdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68d0b0cb801e3bdd)]
    fn reference_68d0b0cb801e3bdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68d0b0cb801e3bdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37d998b3111c9462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37D998B3111C9462,
        GROUP_NAME,
        "count_rust_effort_s_s_effort_37d998b3111c9462"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37d998b3111c9462)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37d998b3111c9462)]
    fn rust_37d998b3111c9462(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37d998b3111c9462"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37d998b3111c9462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37D998B3111C9462,
        GROUP_NAME,
        "count_rust_effort_s_s_effort_37d998b3111c9462"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37d998b3111c9462)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37d998b3111c9462)]
    fn reference_37d998b3111c9462(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37d998b3111c9462"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6cc39d113ef745f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6CC39D113EF745F,
        GROUP_NAME,
        "count_rust_release_version_s_cloud_c6cc39d113ef745f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6cc39d113ef745f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6cc39d113ef745f)]
    fn rust_c6cc39d113ef745f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6cc39d113ef745f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6cc39d113ef745f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6CC39D113EF745F,
        GROUP_NAME,
        "count_rust_release_version_s_cloud_c6cc39d113ef745f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6cc39d113ef745f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6cc39d113ef745f)]
    fn reference_c6cc39d113ef745f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6cc39d113ef745f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd0246a947526484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD0246A947526484,
        GROUP_NAME,
        "count_rust_jinzhu_gorm_go_cd0246a947526484"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd0246a947526484)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd0246a947526484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd0246a947526484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd0246a947526484)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd0246a947526484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd0246a947526484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd0246a947526484)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd0246a947526484)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd0246a947526484)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd0246a947526484)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd0246a947526484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd0246a947526484)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd0246a947526484)]
    fn rust_cd0246a947526484(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd0246a947526484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd0246a947526484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD0246A947526484,
        GROUP_NAME,
        "count_rust_jinzhu_gorm_go_cd0246a947526484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd0246a947526484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd0246a947526484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd0246a947526484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd0246a947526484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd0246a947526484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd0246a947526484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd0246a947526484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd0246a947526484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd0246a947526484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd0246a947526484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd0246a947526484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd0246a947526484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd0246a947526484)]
    fn reference_cd0246a947526484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd0246a947526484"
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
                criterion::BenchmarkId::new(RUST_ACBD9F491E969037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acbd9f491e969037(regime);
                    bencher.iter(|| rust_acbd9f491e969037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACBD9F491E969037.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acbd9f491e969037(regime);
                    bencher.iter(|| reference_acbd9f491e969037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB72ABE774B3BAB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab72abe774b3bab4(regime);
                    bencher.iter(|| rust_ab72abe774b3bab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB72ABE774B3BAB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab72abe774b3bab4(regime);
                    bencher.iter(|| reference_ab72abe774b3bab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFA4800D987908BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afa4800d987908bf(regime);
                    bencher.iter(|| rust_afa4800d987908bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFA4800D987908BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afa4800d987908bf(regime);
                    bencher.iter(|| reference_afa4800d987908bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_907B454E97762CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_907b454e97762cc3(regime);
                    bencher.iter(|| rust_907b454e97762cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_907B454E97762CC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_907b454e97762cc3(regime);
                    bencher.iter(|| reference_907b454e97762cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB5DD85241FB478A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb5dd85241fb478a(regime);
                    bencher.iter(|| rust_eb5dd85241fb478a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB5DD85241FB478A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb5dd85241fb478a(regime);
                    bencher.iter(|| reference_eb5dd85241fb478a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B68BEB1DB1DB702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b68beb1db1db702(regime);
                    bencher.iter(|| rust_3b68beb1db1db702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B68BEB1DB1DB702.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b68beb1db1db702(regime);
                    bencher.iter(|| reference_3b68beb1db1db702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_011A43F6C5D4F40F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_011a43f6c5d4f40f(regime);
                    bencher.iter(|| rust_011a43f6c5d4f40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_011A43F6C5D4F40F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_011a43f6c5d4f40f(regime);
                    bencher.iter(|| reference_011a43f6c5d4f40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA853FA455F40FE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba853fa455f40fe4(regime);
                    bencher.iter(|| rust_ba853fa455f40fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA853FA455F40FE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba853fa455f40fe4(regime);
                    bencher.iter(|| reference_ba853fa455f40fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_523B64FC9D5612BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_523b64fc9d5612bf(regime);
                    bencher.iter(|| rust_523b64fc9d5612bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_523B64FC9D5612BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_523b64fc9d5612bf(regime);
                    bencher.iter(|| reference_523b64fc9d5612bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44C971D29EFAD5AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44c971d29efad5ac(regime);
                    bencher.iter(|| rust_44c971d29efad5ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C971D29EFAD5AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c971d29efad5ac(regime);
                    bencher.iter(|| reference_44c971d29efad5ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8BA1427A6D48B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8ba1427a6d48b2e(regime);
                    bencher.iter(|| rust_f8ba1427a6d48b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8BA1427A6D48B2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8ba1427a6d48b2e(regime);
                    bencher.iter(|| reference_f8ba1427a6d48b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7889B9025D27AE0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7889b9025d27ae0f(regime);
                    bencher.iter(|| rust_7889b9025d27ae0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7889B9025D27AE0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7889b9025d27ae0f(regime);
                    bencher.iter(|| reference_7889b9025d27ae0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_970F40010CDB4120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_970f40010cdb4120(regime);
                    bencher.iter(|| rust_970f40010cdb4120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_970F40010CDB4120.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_970f40010cdb4120(regime);
                    bencher.iter(|| reference_970f40010cdb4120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77D3509B89D5C446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77d3509b89d5c446(regime);
                    bencher.iter(|| rust_77d3509b89d5c446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77D3509B89D5C446.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77d3509b89d5c446(regime);
                    bencher.iter(|| reference_77d3509b89d5c446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD9718D7CB9D9A39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd9718d7cb9d9a39(regime);
                    bencher.iter(|| rust_cd9718d7cb9d9a39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD9718D7CB9D9A39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd9718d7cb9d9a39(regime);
                    bencher.iter(|| reference_cd9718d7cb9d9a39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_567CBA02BAC0C209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_567cba02bac0c209(regime);
                    bencher.iter(|| rust_567cba02bac0c209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_567CBA02BAC0C209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_567cba02bac0c209(regime);
                    bencher.iter(|| reference_567cba02bac0c209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BFAF0C21948DBB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bfaf0c21948dbb3(regime);
                    bencher.iter(|| rust_6bfaf0c21948dbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BFAF0C21948DBB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bfaf0c21948dbb3(regime);
                    bencher.iter(|| reference_6bfaf0c21948dbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D553C93F0007BA76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d553c93f0007ba76(regime);
                    bencher.iter(|| rust_d553c93f0007ba76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D553C93F0007BA76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d553c93f0007ba76(regime);
                    bencher.iter(|| reference_d553c93f0007ba76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAE77CCF269648F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fae77ccf269648f8(regime);
                    bencher.iter(|| rust_fae77ccf269648f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAE77CCF269648F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fae77ccf269648f8(regime);
                    bencher.iter(|| reference_fae77ccf269648f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_043DCD08DD170C8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_043dcd08dd170c8f(regime);
                    bencher.iter(|| rust_043dcd08dd170c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_043DCD08DD170C8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_043dcd08dd170c8f(regime);
                    bencher.iter(|| reference_043dcd08dd170c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_720C5EECFCB06725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_720c5eecfcb06725(regime);
                    bencher.iter(|| rust_720c5eecfcb06725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_720C5EECFCB06725.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_720c5eecfcb06725(regime);
                    bencher.iter(|| reference_720c5eecfcb06725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77C95786D49A1B1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77c95786d49a1b1e(regime);
                    bencher.iter(|| rust_77c95786d49a1b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77C95786D49A1B1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77c95786d49a1b1e(regime);
                    bencher.iter(|| reference_77c95786d49a1b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E1DA19BC27889A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e1da19bc27889a0(regime);
                    bencher.iter(|| rust_4e1da19bc27889a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E1DA19BC27889A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e1da19bc27889a0(regime);
                    bencher.iter(|| reference_4e1da19bc27889a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D80EF548922064FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d80ef548922064fa(regime);
                    bencher.iter(|| rust_d80ef548922064fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D80EF548922064FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d80ef548922064fa(regime);
                    bencher.iter(|| reference_d80ef548922064fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0758CEF37E57A08B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0758cef37e57a08b(regime);
                    bencher.iter(|| rust_0758cef37e57a08b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0758CEF37E57A08B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0758cef37e57a08b(regime);
                    bencher.iter(|| reference_0758cef37e57a08b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A1D98F5F2FB0149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a1d98f5f2fb0149(regime);
                    bencher.iter(|| rust_5a1d98f5f2fb0149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A1D98F5F2FB0149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a1d98f5f2fb0149(regime);
                    bencher.iter(|| reference_5a1d98f5f2fb0149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F329C332CBB5F10D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f329c332cbb5f10d(regime);
                    bencher.iter(|| rust_f329c332cbb5f10d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F329C332CBB5F10D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f329c332cbb5f10d(regime);
                    bencher.iter(|| reference_f329c332cbb5f10d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55E83638498EAD4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55e83638498ead4d(regime);
                    bencher.iter(|| rust_55e83638498ead4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55E83638498EAD4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55e83638498ead4d(regime);
                    bencher.iter(|| reference_55e83638498ead4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68D0B0CB801E3BDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68d0b0cb801e3bdd(regime);
                    bencher.iter(|| rust_68d0b0cb801e3bdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68D0B0CB801E3BDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68d0b0cb801e3bdd(regime);
                    bencher.iter(|| reference_68d0b0cb801e3bdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37D998B3111C9462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37d998b3111c9462(regime);
                    bencher.iter(|| rust_37d998b3111c9462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37D998B3111C9462.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37d998b3111c9462(regime);
                    bencher.iter(|| reference_37d998b3111c9462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6CC39D113EF745F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6cc39d113ef745f(regime);
                    bencher.iter(|| rust_c6cc39d113ef745f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6CC39D113EF745F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6cc39d113ef745f(regime);
                    bencher.iter(|| reference_c6cc39d113ef745f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD0246A947526484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd0246a947526484(regime);
                    bencher.iter(|| rust_cd0246a947526484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD0246A947526484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd0246a947526484(regime);
                    bencher.iter(|| reference_cd0246a947526484(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_ACBD9F491E969037 , REFERENCE_ACBD9F491E969037 , RUST_AB72ABE774B3BAB4 , REFERENCE_AB72ABE774B3BAB4 , RUST_AFA4800D987908BF , REFERENCE_AFA4800D987908BF , RUST_907B454E97762CC3 , REFERENCE_907B454E97762CC3 , RUST_EB5DD85241FB478A , REFERENCE_EB5DD85241FB478A , RUST_3B68BEB1DB1DB702 , REFERENCE_3B68BEB1DB1DB702 , RUST_011A43F6C5D4F40F , REFERENCE_011A43F6C5D4F40F , RUST_BA853FA455F40FE4 , REFERENCE_BA853FA455F40FE4 , RUST_523B64FC9D5612BF , REFERENCE_523B64FC9D5612BF , RUST_44C971D29EFAD5AC , REFERENCE_44C971D29EFAD5AC , RUST_F8BA1427A6D48B2E , REFERENCE_F8BA1427A6D48B2E , RUST_7889B9025D27AE0F , REFERENCE_7889B9025D27AE0F , RUST_970F40010CDB4120 , REFERENCE_970F40010CDB4120 , RUST_77D3509B89D5C446 , REFERENCE_77D3509B89D5C446 , RUST_CD9718D7CB9D9A39 , REFERENCE_CD9718D7CB9D9A39 , RUST_567CBA02BAC0C209 , REFERENCE_567CBA02BAC0C209 , RUST_6BFAF0C21948DBB3 , REFERENCE_6BFAF0C21948DBB3 , RUST_D553C93F0007BA76 , REFERENCE_D553C93F0007BA76 , RUST_FAE77CCF269648F8 , REFERENCE_FAE77CCF269648F8 , RUST_043DCD08DD170C8F , REFERENCE_043DCD08DD170C8F , RUST_720C5EECFCB06725 , REFERENCE_720C5EECFCB06725 , RUST_77C95786D49A1B1E , REFERENCE_77C95786D49A1B1E , RUST_4E1DA19BC27889A0 , REFERENCE_4E1DA19BC27889A0 , RUST_D80EF548922064FA , REFERENCE_D80EF548922064FA , RUST_0758CEF37E57A08B , REFERENCE_0758CEF37E57A08B , RUST_5A1D98F5F2FB0149 , REFERENCE_5A1D98F5F2FB0149 , RUST_F329C332CBB5F10D , REFERENCE_F329C332CBB5F10D , RUST_55E83638498EAD4D , REFERENCE_55E83638498EAD4D , RUST_68D0B0CB801E3BDD , REFERENCE_68D0B0CB801E3BDD , RUST_37D998B3111C9462 , REFERENCE_37D998B3111C9462 , RUST_C6CC39D113EF745F , REFERENCE_C6CC39D113EF745F , RUST_CD0246A947526484 , REFERENCE_CD0246A947526484] , } , } ,);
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
