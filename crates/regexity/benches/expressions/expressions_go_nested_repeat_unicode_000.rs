//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_000";
regexity::regex!(Native0, "(\\d+(?:\\.\\d+)?)d", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\d+(?:\\.\\d+)?)d", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "([0-9a-fA-F]{8} {2})((?:(?:\\x1b\\[(?:\\d;?)+m)?[0-9a-fA-F]{2}(?:\\x1b\\[0m)? +)+)\\|(.*)\\|\\n",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "([0-9a-fA-F]{8} {2})((?:(?:\\x1b\\[(?:\\d;?)+m)?[0-9a-fA-F]{2}(?:\\x1b\\[0m)? +)+)\\|(.*)\\|\\n",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(https?://)(?:[^@\\s/]+@)?([^/\\s?#]+)[^\\s]*",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(https?://)(?:[^@\\s/]+@)?([^/\\s?#]+)[^\\s]*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([^:]+)(?::\\d+)?;(\\d+)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([^:]+)(?::\\d+)?;(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([\\w]+)://([\\w.\\-:@#]*)(/[\\S ]*)?",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([\\w]+)://([\\w.\\-:@#]*)(/[\\S ]*)?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?P<name>[^\\s]*)( \\((?P<version>.*)\\))?",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?P<name>[^\\s]*)( \\((?P<version>.*)\\))?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([,@\\t;|]{0,1}) *(?:\"[^\"]*\")+([,@\\t;|]{0,1})",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([,@\\t;|]{0,1}) *(?:\"[^\"]*\")+([,@\\t;|]{0,1})",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\d+(\\.\\d*)?|(\\.\\d+))d", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\d+(\\.\\d*)?|(\\.\\d+))d", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?i)INCREMENT(?:\\s+BY)?\\s+(-?\\d+)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?i)INCREMENT(?:\\s+BY)?\\s+(-?\\d+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)CREATE\\s+MATERIALIZED\\s+VIEW\\s+([\\w.]+)(?:\\s+WITH\\s*\\([^)]*\\))?\\s+AS\\s+(.*?)(?:\\s+WITH\\s+(?:NO\\s+)?DATA)?\\s*;",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?i)CREATE\\s+MATERIALIZED\\s+VIEW\\s+([\\w.]+)(?:\\s+WITH\\s*\\([^)]*\\))?\\s+AS\\s+(.*?)(?:\\s+WITH\\s+(?:NO\\s+)?DATA)?\\s*;",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)CREATE\\s+TABLE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.]+)\\s*\\(",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)CREATE\\s+TABLE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.]+)\\s*\\(",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?i)CREATE\\s+EXTENSION(?:\\s+IF\\s+NOT\\s+EXISTS)?\\s+(?:\"([^\"]+)\"|(\\w[\\w-]*))\\s*(?:WITH\\s+SCHEMA\\s+(\\w+))?\\s*;",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?i)CREATE\\s+EXTENSION(?:\\s+IF\\s+NOT\\s+EXISTS)?\\s+(?:\"([^\"]+)\"|(\\w[\\w-]*))\\s*(?:WITH\\s+SCHEMA\\s+(\\w+))?\\s*;",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)CREATE\\s+(UNIQUE\\s+)?INDEX\\s+(\\w+)\\s+ON\\s+([\\w.]+)\\s*(?:USING\\s+(\\w+)\\s*)?\\(([^)]+)\\)(?:\\s+WHERE\\s+(.+?))?(?:\\s+TABLESPACE\\s+(\\w+))?\\s*;",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)CREATE\\s+(UNIQUE\\s+)?INDEX\\s+(\\w+)\\s+ON\\s+([\\w.]+)\\s*(?:USING\\s+(\\w+)\\s*)?\\(([^)]+)\\)(?:\\s+WHERE\\s+(.+?))?(?:\\s+TABLESPACE\\s+(\\w+))?\\s*;",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?im)create\\s+(unique\\s+)?\\s*index\\s*(if\\s+not\\s+exists\\s+)?(\\S*)\\s+on\\s+(\\S*)\\s*\\(([\\s\\S]*)\\)(?:\\s*where\\s+([\\s\\S]*))?",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?im)create\\s+(unique\\s+)?\\s*index\\s*(if\\s+not\\s+exists\\s+)?(\\S*)\\s+on\\s+(\\S*)\\s*\\(([\\s\\S]*)\\)(?:\\s*where\\s+([\\s\\S]*))?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)CREATE\\s+(?:TEMP(?:ORARY)?\\s+)?SEQUENCE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.\"]+)([^;]*);",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)CREATE\\s+(?:TEMP(?:ORARY)?\\s+)?SEQUENCE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.\"]+)([^;]*);",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)CREATE\\s+(?:CONSTRAINT\\s+)?TRIGGER\\s+(\\w+)\\s+",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)CREATE\\s+(?:CONSTRAINT\\s+)?TRIGGER\\s+(\\w+)\\s+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)CREATE\\s+SCHEMA\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?(\\w+)",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?i)CREATE\\s+SCHEMA\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?(\\w+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+PROCEDURE\\s+([\\w.]+)\\s*\\((.*?)\\)\\s+LANGUAGE\\s+(\\w+)\\s+AS\\s+\\$\\$(.*?)\\$\\$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+PROCEDURE\\s+([\\w.]+)\\s*\\((.*?)\\)\\s+LANGUAGE\\s+(\\w+)\\s+AS\\s+\\$\\$(.*?)\\$\\$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?is)CREATE(?:\\s+OR\\s+REPLACE)?\\s+FUNCTION\\s+([\\w.\"]+)\\s*\\((.*?)\\)\\s+RETURNS\\s+",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?is)CREATE(?:\\s+OR\\s+REPLACE)?\\s+FUNCTION\\s+([\\w.\"]+)\\s*\\((.*?)\\)\\s+RETURNS\\s+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+VIEW\\s+([\\w.]+)\\s+AS\\s+(.*?);",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+VIEW\\s+([\\w.]+)\\s+AS\\s+(.*?);",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)GRANT\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?i)GRANT\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)GRANT\\s+EXECUTE\\s+ON\\s+(?:FUNCTION|PROCEDURE)\\s+([\\w.]+)\\s*\\([^)]*\\)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?i)GRANT\\s+EXECUTE\\s+ON\\s+(?:FUNCTION|PROCEDURE)\\s+([\\w.]+)\\s*\\([^)]*\\)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+ADD\\s+GENERATED\\s+(?:ALWAYS|BY\\s+DEFAULT)\\s+AS\\s+IDENTITY",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+ADD\\s+GENERATED\\s+(?:ALWAYS|BY\\s+DEFAULT)\\s+AS\\s+IDENTITY",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+SET\\s+DEFAULT\\s+([^;]+);",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+SET\\s+DEFAULT\\s+([^;]+);",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?im)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ADD\\s+CONSTRAINT\\s+(\\w+)\\s+(.+?)\\s*;",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?im)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ADD\\s+CONSTRAINT\\s+(\\w+)\\s+(.+?)\\s*;",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)GRANT\\s+ALL\\s+PRIVILEGES\\s+ON\\s+(?:ALL\\s+TABLES\\s+IN\\s+SCHEMA\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i)GRANT\\s+ALL\\s+PRIVILEGES\\s+ON\\s+(?:ALL\\s+TABLES\\s+IN\\s+SCHEMA\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)exit(?:ed with|\\s*code)?\\s*(?:code\\s*)?(\\d+)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)exit(?:ed with|\\s*code)?\\s*(?:code\\s*)?(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)REVOKE\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+FROM\\s+(\\w+)\\s*;",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?i)REVOKE\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+FROM\\s+(\\w+)\\s*;",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)try again in\\s+([0-9]+(?:\\.[0-9]+)?)\\s*(ms|s|sec|secs|second|seconds|m|min|mins|minute|minutes)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?i)try again in\\s+([0-9]+(?:\\.[0-9]+)?)\\s*(ms|s|sec|secs|second|seconds|m|min|mins|minute|minutes)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "[vV]ersion +(\\d+)([.]\\d+)?([.]\\d+)?",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "[vV]ersion +(\\d+)([.]\\d+)?([.]\\d+)?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?is)\\s+GENERATED\\s+BY\\s+DEFAULT\\s+AS\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?is)\\s+GENERATED\\s+BY\\s+DEFAULT\\s+AS\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?is)\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?is)\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2719usize,
        id: "976c432dc06f0f81",
        pattern: "(\\d+(?:\\.\\d+)?)d",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/types.go",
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
        index: 2340usize,
        id: "8236aa97542a4e7f",
        pattern: "([0-9a-fA-F]{8} {2})((?:(?:\\x1b\\[(?:\\d;?)+m)?[0-9a-fA-F]{2}(?:\\x1b\\[0m)? +)+)\\|(.*)\\|\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/common/helpers/responsehighlighter/hexdump.go",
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
        index: 16101usize,
        id: "f31871b677b2e74b",
        pattern: "(https?://)(?:[^@\\s/]+@)?([^/\\s?#]+)[^\\s]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L22",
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
        index: 2492usize,
        id: "e6294813556ca3e4",
        pattern: "([^:]+)(?::\\d+)?;(\\d+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/justfaas/faas-metrics/blob/49119e98cb9adadfde96725eab52c09f54e11982/prometheus.yml",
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
        index: 15793usize,
        id: "4ef38f828153f5c8",
        pattern: "([\\w]+)://([\\w.\\-:@#]*)(/[\\S ]*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pegasus-isi/pegasus/blob/c24a7ab17f8288efa0da1ec249877ef3e203f782/packages/pegasus-transfer/internal/model/url.go#L16",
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
        index: 1407usize,
        id: "419eeb1db1d07d20",
        pattern: "(?P<name>[^\\s]*)( \\((?P<version>.*)\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/pkg/dpkg/dpkg.go",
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
        index: 2295usize,
        id: "b9b7eb83b230a22a",
        pattern: "([,@\\t;|]{0,1}) *(?:\"[^\"]*\")+([,@\\t;|]{0,1})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/csv/csv.go",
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
        index: 2720usize,
        id: "4365c812cd1a2a77",
        pattern: "(\\d+(\\.\\d*)?|(\\.\\d+))d",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/primitives/timestamp/parse_duration.go",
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
        index: 15851usize,
        id: "e5206025fa520029",
        pattern: "(?i)INCREMENT(?:\\s+BY)?\\s+(-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L100",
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
        index: 15864usize,
        id: "62e8481739128224",
        pattern: "(?i)CREATE\\s+MATERIALIZED\\s+VIEW\\s+([\\w.]+)(?:\\s+WITH\\s*\\([^)]*\\))?\\s+AS\\s+(.*?)(?:\\s+WITH\\s+(?:NO\\s+)?DATA)?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L120",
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
        index: 15860usize,
        id: "15546f936f78a1df",
        pattern: "(?i)CREATE\\s+TABLE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.]+)\\s*\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L112",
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
        index: 15849usize,
        id: "fcc3c21302808a12",
        pattern: "(?i)CREATE\\s+EXTENSION(?:\\s+IF\\s+NOT\\s+EXISTS)?\\s+(?:\"([^\"]+)\"|(\\w[\\w-]*))\\s*(?:WITH\\s+SCHEMA\\s+(\\w+))?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L96",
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
        index: 15862usize,
        id: "03dafa0f05394b65",
        pattern: "(?i)CREATE\\s+(UNIQUE\\s+)?INDEX\\s+(\\w+)\\s+ON\\s+([\\w.]+)\\s*(?:USING\\s+(\\w+)\\s*)?\\(([^)]+)\\)(?:\\s+WHERE\\s+(.+?))?(?:\\s+TABLESPACE\\s+(\\w+))?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L114",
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
        index: 1623usize,
        id: "7f003fe578789040",
        pattern: "(?im)create\\s+(unique\\s+)?\\s*index\\s*(if\\s+not\\s+exists\\s+)?(\\S*)\\s+on\\s+(\\S*)\\s*\\(([\\s\\S]*)\\)(?:\\s*where\\s+([\\s\\S]*))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/dbutils/index.go",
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
        index: 15850usize,
        id: "df8e6ef79b529b33",
        pattern: "(?i)CREATE\\s+(?:TEMP(?:ORARY)?\\s+)?SEQUENCE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?([\\w.\"]+)([^;]*);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L97",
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
        index: 15869usize,
        id: "46b9f7876df6cdd3",
        pattern: "(?i)CREATE\\s+(?:CONSTRAINT\\s+)?TRIGGER\\s+(\\w+)\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L144",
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
        index: 15846usize,
        id: "5300bacfc5d9f471",
        pattern: "(?i)CREATE\\s+SCHEMA\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L93",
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
        index: 15868usize,
        id: "2ccfdcd26f15cf23",
        pattern: "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+PROCEDURE\\s+([\\w.]+)\\s*\\((.*?)\\)\\s+LANGUAGE\\s+(\\w+)\\s+AS\\s+\\$\\$(.*?)\\$\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L138",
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
        index: 15865usize,
        id: "324d427d6d3da8dd",
        pattern: "(?is)CREATE(?:\\s+OR\\s+REPLACE)?\\s+FUNCTION\\s+([\\w.\"]+)\\s*\\((.*?)\\)\\s+RETURNS\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L130",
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
        index: 15863usize,
        id: "229dddc9c2d13113",
        pattern: "(?i)CREATE(?:\\s+OR\\s+REPLACE)?\\s+VIEW\\s+([\\w.]+)\\s+AS\\s+(.*?);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L115",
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
        index: 15870usize,
        id: "2398cbb8021a5f27",
        pattern: "(?i)GRANT\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L152",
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
        index: 15872usize,
        id: "0fb7c23c48ac4a55",
        pattern: "(?i)GRANT\\s+EXECUTE\\s+ON\\s+(?:FUNCTION|PROCEDURE)\\s+([\\w.]+)\\s*\\([^)]*\\)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L154",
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
        index: 15859usize,
        id: "0378ff58d993c5c5",
        pattern: "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+ADD\\s+GENERATED\\s+(?:ALWAYS|BY\\s+DEFAULT)\\s+AS\\s+IDENTITY",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L111",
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
        index: 15858usize,
        id: "bc58e822c046dda9",
        pattern: "(?i)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ALTER\\s+(?:COLUMN\\s+)?([\\w.\"]+)\\s+SET\\s+DEFAULT\\s+([^;]+);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L110",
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
        index: 15844usize,
        id: "5d067fd747dcc5bd",
        pattern: "(?im)ALTER\\s+TABLE\\s+(?:ONLY\\s+)?([\\w.\"]+)\\s+ADD\\s+CONSTRAINT\\s+(\\w+)\\s+(.+?)\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L91",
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
        index: 15871usize,
        id: "299eb1338dc6289c",
        pattern: "(?i)GRANT\\s+ALL\\s+PRIVILEGES\\s+ON\\s+(?:ALL\\s+TABLES\\s+IN\\s+SCHEMA\\s+)?([\\w.]+)\\s+TO\\s+(\\w+)(?:\\s+WITH\\s+GRANT\\s+OPTION)?\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L153",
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
        index: 16122usize,
        id: "cc61330516c00b8a",
        pattern: "(?i)exit(?:ed with|\\s*code)?\\s*(?:code\\s*)?(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zexadev/gemini-web2api-go/blob/19f7b6a0cbd6537aee9004b64bc2d1f5651e2de0/internal/app/messages.go#L231",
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
        index: 15873usize,
        id: "a0a5f24f6d484f54",
        pattern: "(?i)REVOKE\\s+(.*?)\\s+ON\\s+(?:TABLE\\s+)?([\\w.]+)\\s+FROM\\s+(\\w+)\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L155",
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
        index: 16587usize,
        id: "f4c403b048c48ba8",
        pattern: "(?i)try again in\\s+([0-9]+(?:\\.[0-9]+)?)\\s*(ms|s|sec|secs|second|seconds|m|min|mins|minute|minutes)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/AsukaCC/EasySub2api/blob/b94e6371405ed0df8ca4aab37ea5a004e513fa54/backend/internal/service/ratelimit_service.go#L65",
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
        index: 15742usize,
        id: "2547c8dd67d02b80",
        pattern: "[vV]ersion +(\\d+)([.]\\d+)?([.]\\d+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/work/exec.go#L3767",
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
        index: 16600usize,
        id: "2b6a8fd3918c3d8c",
        pattern: "(?is)\\s+GENERATED\\s+BY\\s+DEFAULT\\s+AS\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L424",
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
        index: 16601usize,
        id: "a51b3bad2c31cda5",
        pattern: "(?is)\\s+IDENTITY\\s*(?:\\([^)]*\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L425",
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
    fn setup_rust_976c432dc06f0f81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_976C432DC06F0F81, GROUP_NAME, "count_rust_d_d_d_976c432dc06f0f81")]
    #[bench::empty(args = (0usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_976c432dc06f0f81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_976c432dc06f0f81)]
    fn rust_976c432dc06f0f81(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_976c432dc06f0f81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_976c432dc06f0f81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_976C432DC06F0F81,
        GROUP_NAME,
        "count_rust_d_d_d_976c432dc06f0f81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_976c432dc06f0f81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_976c432dc06f0f81)]
    fn reference_976c432dc06f0f81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_976c432dc06f0f81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8236aa97542a4e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8236AA97542A4E7F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_8236aa97542a4e7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8236aa97542a4e7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8236aa97542a4e7f)]
    fn rust_8236aa97542a4e7f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8236aa97542a4e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8236aa97542a4e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8236AA97542A4E7F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_8236aa97542a4e7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8236aa97542a4e7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8236aa97542a4e7f)]
    fn reference_8236aa97542a4e7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8236aa97542a4e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f31871b677b2e74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F31871B677B2E74B,
        GROUP_NAME,
        "count_rust_https_s_s_s_f31871b677b2e74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f31871b677b2e74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f31871b677b2e74b)]
    fn rust_f31871b677b2e74b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f31871b677b2e74b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f31871b677b2e74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F31871B677B2E74B,
        GROUP_NAME,
        "count_rust_https_s_s_s_f31871b677b2e74b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f31871b677b2e74b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f31871b677b2e74b)]
    fn reference_f31871b677b2e74b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f31871b677b2e74b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6294813556ca3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E6294813556CA3E4, GROUP_NAME, "count_rust_d_d_e6294813556ca3e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6294813556ca3e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6294813556ca3e4)]
    fn rust_e6294813556ca3e4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6294813556ca3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6294813556ca3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6294813556CA3E4,
        GROUP_NAME,
        "count_rust_d_d_e6294813556ca3e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6294813556ca3e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6294813556ca3e4)]
    fn reference_e6294813556ca3e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6294813556ca3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ef38f828153f5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4EF38F828153F5C8, GROUP_NAME, "count_rust_w_w_s_4ef38f828153f5c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ef38f828153f5c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ef38f828153f5c8)]
    fn rust_4ef38f828153f5c8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ef38f828153f5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ef38f828153f5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EF38F828153F5C8,
        GROUP_NAME,
        "count_rust_w_w_s_4ef38f828153f5c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ef38f828153f5c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ef38f828153f5c8)]
    fn reference_4ef38f828153f5c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ef38f828153f5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_419eeb1db1d07d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_419EEB1DB1D07D20,
        GROUP_NAME,
        "count_rust_p_name_s_p_419eeb1db1d07d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_419eeb1db1d07d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_419eeb1db1d07d20)]
    fn rust_419eeb1db1d07d20(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_419eeb1db1d07d20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_419eeb1db1d07d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_419EEB1DB1D07D20,
        GROUP_NAME,
        "count_rust_p_name_s_p_419eeb1db1d07d20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_419eeb1db1d07d20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_419eeb1db1d07d20)]
    fn reference_419eeb1db1d07d20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_419eeb1db1d07d20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9b7eb83b230a22a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9B7EB83B230A22A,
        GROUP_NAME,
        "count_rust_t_0_1_t_b9b7eb83b230a22a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9b7eb83b230a22a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9b7eb83b230a22a)]
    fn rust_b9b7eb83b230a22a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9b7eb83b230a22a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9b7eb83b230a22a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9B7EB83B230A22A,
        GROUP_NAME,
        "count_rust_t_0_1_t_b9b7eb83b230a22a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9b7eb83b230a22a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9b7eb83b230a22a)]
    fn reference_b9b7eb83b230a22a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9b7eb83b230a22a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4365c812cd1a2a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4365C812CD1A2A77,
        GROUP_NAME,
        "count_rust_d_d_d_d_4365c812cd1a2a77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4365c812cd1a2a77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4365c812cd1a2a77)]
    fn rust_4365c812cd1a2a77(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4365c812cd1a2a77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4365c812cd1a2a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4365C812CD1A2A77,
        GROUP_NAME,
        "count_rust_d_d_d_d_4365c812cd1a2a77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4365c812cd1a2a77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4365c812cd1a2a77)]
    fn reference_4365c812cd1a2a77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4365c812cd1a2a77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5206025fa520029(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5206025FA520029,
        GROUP_NAME,
        "count_rust_i_increment_s_by_e5206025fa520029"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5206025fa520029)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5206025fa520029)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5206025fa520029)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5206025fa520029)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5206025fa520029)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5206025fa520029)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5206025fa520029)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5206025fa520029)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5206025fa520029)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5206025fa520029)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5206025fa520029)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5206025fa520029)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5206025fa520029)]
    fn rust_e5206025fa520029(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5206025fa520029"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5206025fa520029(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5206025FA520029,
        GROUP_NAME,
        "count_rust_i_increment_s_by_e5206025fa520029"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5206025fa520029)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5206025fa520029)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5206025fa520029)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5206025fa520029)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5206025fa520029)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5206025fa520029)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5206025fa520029)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5206025fa520029)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5206025fa520029)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5206025fa520029)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5206025fa520029)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5206025fa520029)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5206025fa520029)]
    fn reference_e5206025fa520029(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5206025fa520029"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62e8481739128224(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62E8481739128224,
        GROUP_NAME,
        "count_rust_i_create_s_materialized_62e8481739128224"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62e8481739128224)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62e8481739128224)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62e8481739128224)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62e8481739128224)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62e8481739128224)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62e8481739128224)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62e8481739128224)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62e8481739128224)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62e8481739128224)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62e8481739128224)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62e8481739128224)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62e8481739128224)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62e8481739128224)]
    fn rust_62e8481739128224(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62e8481739128224"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62e8481739128224(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62E8481739128224,
        GROUP_NAME,
        "count_rust_i_create_s_materialized_62e8481739128224"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62e8481739128224)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62e8481739128224)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62e8481739128224)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62e8481739128224)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62e8481739128224)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62e8481739128224)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62e8481739128224)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62e8481739128224)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62e8481739128224)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62e8481739128224)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62e8481739128224)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62e8481739128224)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62e8481739128224)]
    fn reference_62e8481739128224(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62e8481739128224"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15546f936f78a1df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15546F936F78A1DF,
        GROUP_NAME,
        "count_rust_i_create_s_table_15546f936f78a1df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15546f936f78a1df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15546f936f78a1df)]
    fn rust_15546f936f78a1df(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15546f936f78a1df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15546f936f78a1df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15546F936F78A1DF,
        GROUP_NAME,
        "count_rust_i_create_s_table_15546f936f78a1df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15546f936f78a1df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15546f936f78a1df)]
    fn reference_15546f936f78a1df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15546f936f78a1df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcc3c21302808a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCC3C21302808A12,
        GROUP_NAME,
        "count_rust_i_create_s_extension_fcc3c21302808a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcc3c21302808a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcc3c21302808a12)]
    fn rust_fcc3c21302808a12(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcc3c21302808a12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcc3c21302808a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCC3C21302808A12,
        GROUP_NAME,
        "count_rust_i_create_s_extension_fcc3c21302808a12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcc3c21302808a12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcc3c21302808a12)]
    fn reference_fcc3c21302808a12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcc3c21302808a12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03dafa0f05394b65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03DAFA0F05394B65,
        GROUP_NAME,
        "count_go_i_create_s_unique_03dafa0f05394b65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::space_run(args = (8usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::alternating(args = (10usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03dafa0f05394b65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03dafa0f05394b65)]
    fn native_03dafa0f05394b65(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03dafa0f05394b65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03dafa0f05394b65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03DAFA0F05394B65,
        GROUP_NAME,
        "count_rust_i_create_s_unique_03dafa0f05394b65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03dafa0f05394b65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03dafa0f05394b65)]
    fn rust_03dafa0f05394b65(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03dafa0f05394b65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03dafa0f05394b65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03DAFA0F05394B65,
        GROUP_NAME,
        "count_rust_i_create_s_unique_03dafa0f05394b65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03dafa0f05394b65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03dafa0f05394b65)]
    fn reference_03dafa0f05394b65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03dafa0f05394b65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f003fe578789040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F003FE578789040,
        GROUP_NAME,
        "count_rust_im_create_s_unique_7f003fe578789040"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f003fe578789040)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f003fe578789040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f003fe578789040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f003fe578789040)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f003fe578789040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f003fe578789040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f003fe578789040)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f003fe578789040)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f003fe578789040)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f003fe578789040)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f003fe578789040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f003fe578789040)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f003fe578789040)]
    fn rust_7f003fe578789040(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f003fe578789040"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f003fe578789040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F003FE578789040,
        GROUP_NAME,
        "count_rust_im_create_s_unique_7f003fe578789040"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f003fe578789040)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f003fe578789040)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f003fe578789040)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f003fe578789040)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f003fe578789040)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f003fe578789040)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f003fe578789040)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f003fe578789040)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f003fe578789040)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f003fe578789040)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f003fe578789040)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f003fe578789040)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f003fe578789040)]
    fn reference_7f003fe578789040(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f003fe578789040"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df8e6ef79b529b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF8E6EF79B529B33,
        GROUP_NAME,
        "count_rust_i_create_s_temp_df8e6ef79b529b33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df8e6ef79b529b33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df8e6ef79b529b33)]
    fn rust_df8e6ef79b529b33(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df8e6ef79b529b33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df8e6ef79b529b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF8E6EF79B529B33,
        GROUP_NAME,
        "count_rust_i_create_s_temp_df8e6ef79b529b33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df8e6ef79b529b33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df8e6ef79b529b33)]
    fn reference_df8e6ef79b529b33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df8e6ef79b529b33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46b9f7876df6cdd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46B9F7876DF6CDD3,
        GROUP_NAME,
        "count_rust_i_create_s_constraint_46b9f7876df6cdd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46b9f7876df6cdd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46b9f7876df6cdd3)]
    fn rust_46b9f7876df6cdd3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46b9f7876df6cdd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46b9f7876df6cdd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46B9F7876DF6CDD3,
        GROUP_NAME,
        "count_rust_i_create_s_constraint_46b9f7876df6cdd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46b9f7876df6cdd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46b9f7876df6cdd3)]
    fn reference_46b9f7876df6cdd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46b9f7876df6cdd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5300bacfc5d9f471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5300BACFC5D9F471,
        GROUP_NAME,
        "count_rust_i_create_s_schema_5300bacfc5d9f471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5300bacfc5d9f471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5300bacfc5d9f471)]
    fn rust_5300bacfc5d9f471(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5300bacfc5d9f471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5300bacfc5d9f471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5300BACFC5D9F471,
        GROUP_NAME,
        "count_rust_i_create_s_schema_5300bacfc5d9f471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5300bacfc5d9f471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5300bacfc5d9f471)]
    fn reference_5300bacfc5d9f471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5300bacfc5d9f471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ccfdcd26f15cf23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CCFDCD26F15CF23,
        GROUP_NAME,
        "count_rust_i_create_s_or_2ccfdcd26f15cf23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ccfdcd26f15cf23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ccfdcd26f15cf23)]
    fn rust_2ccfdcd26f15cf23(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ccfdcd26f15cf23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ccfdcd26f15cf23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CCFDCD26F15CF23,
        GROUP_NAME,
        "count_rust_i_create_s_or_2ccfdcd26f15cf23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ccfdcd26f15cf23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ccfdcd26f15cf23)]
    fn reference_2ccfdcd26f15cf23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ccfdcd26f15cf23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_324d427d6d3da8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_324D427D6D3DA8DD,
        GROUP_NAME,
        "count_rust_is_create_s_or_324d427d6d3da8dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_324d427d6d3da8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_324d427d6d3da8dd)]
    fn rust_324d427d6d3da8dd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_324d427d6d3da8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_324d427d6d3da8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_324D427D6D3DA8DD,
        GROUP_NAME,
        "count_rust_is_create_s_or_324d427d6d3da8dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_324d427d6d3da8dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_324d427d6d3da8dd)]
    fn reference_324d427d6d3da8dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_324d427d6d3da8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_229dddc9c2d13113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_229DDDC9C2D13113,
        GROUP_NAME,
        "count_rust_i_create_s_or_229dddc9c2d13113"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::space_run(args = (8usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::alternating(args = (10usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_229dddc9c2d13113)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_229dddc9c2d13113)]
    fn rust_229dddc9c2d13113(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_229dddc9c2d13113"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_229dddc9c2d13113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_229DDDC9C2D13113,
        GROUP_NAME,
        "count_rust_i_create_s_or_229dddc9c2d13113"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_229dddc9c2d13113)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_229dddc9c2d13113)]
    fn reference_229dddc9c2d13113(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_229dddc9c2d13113"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2398cbb8021a5f27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2398CBB8021A5F27,
        GROUP_NAME,
        "count_rust_i_grant_s_s_2398cbb8021a5f27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2398cbb8021a5f27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2398cbb8021a5f27)]
    fn rust_2398cbb8021a5f27(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2398cbb8021a5f27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2398cbb8021a5f27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2398CBB8021A5F27,
        GROUP_NAME,
        "count_rust_i_grant_s_s_2398cbb8021a5f27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2398cbb8021a5f27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2398cbb8021a5f27)]
    fn reference_2398cbb8021a5f27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2398cbb8021a5f27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fb7c23c48ac4a55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FB7C23C48AC4A55,
        GROUP_NAME,
        "count_go_i_grant_s_execute_0fb7c23c48ac4a55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fb7c23c48ac4a55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fb7c23c48ac4a55)]
    fn native_0fb7c23c48ac4a55(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fb7c23c48ac4a55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fb7c23c48ac4a55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FB7C23C48AC4A55,
        GROUP_NAME,
        "count_rust_i_grant_s_execute_0fb7c23c48ac4a55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fb7c23c48ac4a55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fb7c23c48ac4a55)]
    fn rust_0fb7c23c48ac4a55(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fb7c23c48ac4a55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fb7c23c48ac4a55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FB7C23C48AC4A55,
        GROUP_NAME,
        "count_rust_i_grant_s_execute_0fb7c23c48ac4a55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fb7c23c48ac4a55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fb7c23c48ac4a55)]
    fn reference_0fb7c23c48ac4a55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fb7c23c48ac4a55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0378ff58d993c5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0378FF58D993C5C5,
        GROUP_NAME,
        "count_rust_i_alter_s_table_0378ff58d993c5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0378ff58d993c5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0378ff58d993c5c5)]
    fn rust_0378ff58d993c5c5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0378ff58d993c5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0378ff58d993c5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0378FF58D993C5C5,
        GROUP_NAME,
        "count_rust_i_alter_s_table_0378ff58d993c5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0378ff58d993c5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0378ff58d993c5c5)]
    fn reference_0378ff58d993c5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0378ff58d993c5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc58e822c046dda9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC58E822C046DDA9,
        GROUP_NAME,
        "count_rust_i_alter_s_table_bc58e822c046dda9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc58e822c046dda9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc58e822c046dda9)]
    fn rust_bc58e822c046dda9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc58e822c046dda9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc58e822c046dda9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC58E822C046DDA9,
        GROUP_NAME,
        "count_rust_i_alter_s_table_bc58e822c046dda9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc58e822c046dda9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc58e822c046dda9)]
    fn reference_bc58e822c046dda9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc58e822c046dda9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d067fd747dcc5bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D067FD747DCC5BD,
        GROUP_NAME,
        "count_rust_im_alter_s_table_5d067fd747dcc5bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d067fd747dcc5bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d067fd747dcc5bd)]
    fn rust_5d067fd747dcc5bd(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d067fd747dcc5bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d067fd747dcc5bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D067FD747DCC5BD,
        GROUP_NAME,
        "count_rust_im_alter_s_table_5d067fd747dcc5bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d067fd747dcc5bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d067fd747dcc5bd)]
    fn reference_5d067fd747dcc5bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d067fd747dcc5bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_299eb1338dc6289c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_299EB1338DC6289C,
        GROUP_NAME,
        "count_rust_i_grant_s_all_299eb1338dc6289c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_299eb1338dc6289c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_299eb1338dc6289c)]
    fn rust_299eb1338dc6289c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_299eb1338dc6289c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_299eb1338dc6289c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_299EB1338DC6289C,
        GROUP_NAME,
        "count_rust_i_grant_s_all_299eb1338dc6289c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_299eb1338dc6289c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_299eb1338dc6289c)]
    fn reference_299eb1338dc6289c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_299eb1338dc6289c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc61330516c00b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC61330516C00B8A,
        GROUP_NAME,
        "count_rust_i_exit_ed_with_cc61330516c00b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc61330516c00b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc61330516c00b8a)]
    fn rust_cc61330516c00b8a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc61330516c00b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc61330516c00b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC61330516C00B8A,
        GROUP_NAME,
        "count_rust_i_exit_ed_with_cc61330516c00b8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc61330516c00b8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc61330516c00b8a)]
    fn reference_cc61330516c00b8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc61330516c00b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0a5f24f6d484f54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0A5F24F6D484F54,
        GROUP_NAME,
        "count_rust_i_revoke_s_s_a0a5f24f6d484f54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0a5f24f6d484f54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0a5f24f6d484f54)]
    fn rust_a0a5f24f6d484f54(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0a5f24f6d484f54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0a5f24f6d484f54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0A5F24F6D484F54,
        GROUP_NAME,
        "count_rust_i_revoke_s_s_a0a5f24f6d484f54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0a5f24f6d484f54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0a5f24f6d484f54)]
    fn reference_a0a5f24f6d484f54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0a5f24f6d484f54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4c403b048c48ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4C403B048C48BA8,
        GROUP_NAME,
        "count_rust_i_try_again_in_f4c403b048c48ba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4c403b048c48ba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4c403b048c48ba8)]
    fn rust_f4c403b048c48ba8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4c403b048c48ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4c403b048c48ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4C403B048C48BA8,
        GROUP_NAME,
        "count_rust_i_try_again_in_f4c403b048c48ba8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4c403b048c48ba8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4c403b048c48ba8)]
    fn reference_f4c403b048c48ba8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4c403b048c48ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2547c8dd67d02b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2547C8DD67D02B80,
        GROUP_NAME,
        "count_rust_vv_ersion_d_d_2547c8dd67d02b80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2547c8dd67d02b80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2547c8dd67d02b80)]
    fn rust_2547c8dd67d02b80(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2547c8dd67d02b80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2547c8dd67d02b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2547C8DD67D02B80,
        GROUP_NAME,
        "count_rust_vv_ersion_d_d_2547c8dd67d02b80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2547c8dd67d02b80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2547c8dd67d02b80)]
    fn reference_2547c8dd67d02b80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2547c8dd67d02b80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b6a8fd3918c3d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B6A8FD3918C3D8C,
        GROUP_NAME,
        "count_rust_is_s_generated_s_2b6a8fd3918c3d8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b6a8fd3918c3d8c)]
    fn rust_2b6a8fd3918c3d8c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b6a8fd3918c3d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b6a8fd3918c3d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B6A8FD3918C3D8C,
        GROUP_NAME,
        "count_rust_is_s_generated_s_2b6a8fd3918c3d8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b6a8fd3918c3d8c)]
    fn reference_2b6a8fd3918c3d8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b6a8fd3918c3d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a51b3bad2c31cda5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A51B3BAD2C31CDA5,
        GROUP_NAME,
        "count_rust_is_s_identity_s_a51b3bad2c31cda5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a51b3bad2c31cda5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a51b3bad2c31cda5)]
    fn rust_a51b3bad2c31cda5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a51b3bad2c31cda5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a51b3bad2c31cda5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A51B3BAD2C31CDA5,
        GROUP_NAME,
        "count_rust_is_s_identity_s_a51b3bad2c31cda5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a51b3bad2c31cda5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a51b3bad2c31cda5)]
    fn reference_a51b3bad2c31cda5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a51b3bad2c31cda5"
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
                criterion::BenchmarkId::new(RUST_976C432DC06F0F81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_976c432dc06f0f81(regime);
                    bencher.iter(|| rust_976c432dc06f0f81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_976C432DC06F0F81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_976c432dc06f0f81(regime);
                    bencher.iter(|| reference_976c432dc06f0f81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8236AA97542A4E7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8236aa97542a4e7f(regime);
                    bencher.iter(|| rust_8236aa97542a4e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8236AA97542A4E7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8236aa97542a4e7f(regime);
                    bencher.iter(|| reference_8236aa97542a4e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F31871B677B2E74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f31871b677b2e74b(regime);
                    bencher.iter(|| rust_f31871b677b2e74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F31871B677B2E74B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f31871b677b2e74b(regime);
                    bencher.iter(|| reference_f31871b677b2e74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6294813556CA3E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6294813556ca3e4(regime);
                    bencher.iter(|| rust_e6294813556ca3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6294813556CA3E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6294813556ca3e4(regime);
                    bencher.iter(|| reference_e6294813556ca3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EF38F828153F5C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ef38f828153f5c8(regime);
                    bencher.iter(|| rust_4ef38f828153f5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EF38F828153F5C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ef38f828153f5c8(regime);
                    bencher.iter(|| reference_4ef38f828153f5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_419EEB1DB1D07D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_419eeb1db1d07d20(regime);
                    bencher.iter(|| rust_419eeb1db1d07d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_419EEB1DB1D07D20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_419eeb1db1d07d20(regime);
                    bencher.iter(|| reference_419eeb1db1d07d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9B7EB83B230A22A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9b7eb83b230a22a(regime);
                    bencher.iter(|| rust_b9b7eb83b230a22a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9B7EB83B230A22A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9b7eb83b230a22a(regime);
                    bencher.iter(|| reference_b9b7eb83b230a22a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4365C812CD1A2A77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4365c812cd1a2a77(regime);
                    bencher.iter(|| rust_4365c812cd1a2a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4365C812CD1A2A77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4365c812cd1a2a77(regime);
                    bencher.iter(|| reference_4365c812cd1a2a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5206025FA520029.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5206025fa520029(regime);
                    bencher.iter(|| rust_e5206025fa520029(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5206025FA520029.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5206025fa520029(regime);
                    bencher.iter(|| reference_e5206025fa520029(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62E8481739128224.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62e8481739128224(regime);
                    bencher.iter(|| rust_62e8481739128224(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62E8481739128224.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62e8481739128224(regime);
                    bencher.iter(|| reference_62e8481739128224(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15546F936F78A1DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15546f936f78a1df(regime);
                    bencher.iter(|| rust_15546f936f78a1df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15546F936F78A1DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15546f936f78a1df(regime);
                    bencher.iter(|| reference_15546f936f78a1df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCC3C21302808A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcc3c21302808a12(regime);
                    bencher.iter(|| rust_fcc3c21302808a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCC3C21302808A12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcc3c21302808a12(regime);
                    bencher.iter(|| reference_fcc3c21302808a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03DAFA0F05394B65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03dafa0f05394b65(regime);
                    bencher.iter(|| native_03dafa0f05394b65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03DAFA0F05394B65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03dafa0f05394b65(regime);
                    bencher.iter(|| rust_03dafa0f05394b65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03DAFA0F05394B65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03dafa0f05394b65(regime);
                    bencher.iter(|| reference_03dafa0f05394b65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F003FE578789040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f003fe578789040(regime);
                    bencher.iter(|| rust_7f003fe578789040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F003FE578789040.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f003fe578789040(regime);
                    bencher.iter(|| reference_7f003fe578789040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF8E6EF79B529B33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df8e6ef79b529b33(regime);
                    bencher.iter(|| rust_df8e6ef79b529b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF8E6EF79B529B33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df8e6ef79b529b33(regime);
                    bencher.iter(|| reference_df8e6ef79b529b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46B9F7876DF6CDD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46b9f7876df6cdd3(regime);
                    bencher.iter(|| rust_46b9f7876df6cdd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46B9F7876DF6CDD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46b9f7876df6cdd3(regime);
                    bencher.iter(|| reference_46b9f7876df6cdd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5300BACFC5D9F471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5300bacfc5d9f471(regime);
                    bencher.iter(|| rust_5300bacfc5d9f471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5300BACFC5D9F471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5300bacfc5d9f471(regime);
                    bencher.iter(|| reference_5300bacfc5d9f471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CCFDCD26F15CF23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ccfdcd26f15cf23(regime);
                    bencher.iter(|| rust_2ccfdcd26f15cf23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CCFDCD26F15CF23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ccfdcd26f15cf23(regime);
                    bencher.iter(|| reference_2ccfdcd26f15cf23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_324D427D6D3DA8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_324d427d6d3da8dd(regime);
                    bencher.iter(|| rust_324d427d6d3da8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_324D427D6D3DA8DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_324d427d6d3da8dd(regime);
                    bencher.iter(|| reference_324d427d6d3da8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_229DDDC9C2D13113.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_229dddc9c2d13113(regime);
                    bencher.iter(|| rust_229dddc9c2d13113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_229DDDC9C2D13113.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_229dddc9c2d13113(regime);
                    bencher.iter(|| reference_229dddc9c2d13113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2398CBB8021A5F27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2398cbb8021a5f27(regime);
                    bencher.iter(|| rust_2398cbb8021a5f27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2398CBB8021A5F27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2398cbb8021a5f27(regime);
                    bencher.iter(|| reference_2398cbb8021a5f27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FB7C23C48AC4A55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fb7c23c48ac4a55(regime);
                    bencher.iter(|| native_0fb7c23c48ac4a55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FB7C23C48AC4A55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fb7c23c48ac4a55(regime);
                    bencher.iter(|| rust_0fb7c23c48ac4a55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FB7C23C48AC4A55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fb7c23c48ac4a55(regime);
                    bencher.iter(|| reference_0fb7c23c48ac4a55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0378FF58D993C5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0378ff58d993c5c5(regime);
                    bencher.iter(|| rust_0378ff58d993c5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0378FF58D993C5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0378ff58d993c5c5(regime);
                    bencher.iter(|| reference_0378ff58d993c5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC58E822C046DDA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc58e822c046dda9(regime);
                    bencher.iter(|| rust_bc58e822c046dda9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC58E822C046DDA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc58e822c046dda9(regime);
                    bencher.iter(|| reference_bc58e822c046dda9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D067FD747DCC5BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d067fd747dcc5bd(regime);
                    bencher.iter(|| rust_5d067fd747dcc5bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D067FD747DCC5BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d067fd747dcc5bd(regime);
                    bencher.iter(|| reference_5d067fd747dcc5bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_299EB1338DC6289C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_299eb1338dc6289c(regime);
                    bencher.iter(|| rust_299eb1338dc6289c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_299EB1338DC6289C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_299eb1338dc6289c(regime);
                    bencher.iter(|| reference_299eb1338dc6289c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC61330516C00B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc61330516c00b8a(regime);
                    bencher.iter(|| rust_cc61330516c00b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC61330516C00B8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc61330516c00b8a(regime);
                    bencher.iter(|| reference_cc61330516c00b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0A5F24F6D484F54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0a5f24f6d484f54(regime);
                    bencher.iter(|| rust_a0a5f24f6d484f54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0A5F24F6D484F54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0a5f24f6d484f54(regime);
                    bencher.iter(|| reference_a0a5f24f6d484f54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4C403B048C48BA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4c403b048c48ba8(regime);
                    bencher.iter(|| rust_f4c403b048c48ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4C403B048C48BA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4c403b048c48ba8(regime);
                    bencher.iter(|| reference_f4c403b048c48ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2547C8DD67D02B80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2547c8dd67d02b80(regime);
                    bencher.iter(|| rust_2547c8dd67d02b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2547C8DD67D02B80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2547c8dd67d02b80(regime);
                    bencher.iter(|| reference_2547c8dd67d02b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B6A8FD3918C3D8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b6a8fd3918c3d8c(regime);
                    bencher.iter(|| rust_2b6a8fd3918c3d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B6A8FD3918C3D8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b6a8fd3918c3d8c(regime);
                    bencher.iter(|| reference_2b6a8fd3918c3d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A51B3BAD2C31CDA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a51b3bad2c31cda5(regime);
                    bencher.iter(|| rust_a51b3bad2c31cda5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A51B3BAD2C31CDA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a51b3bad2c31cda5(regime);
                    bencher.iter(|| reference_a51b3bad2c31cda5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_976C432DC06F0F81 , REFERENCE_976C432DC06F0F81 , RUST_8236AA97542A4E7F , REFERENCE_8236AA97542A4E7F , RUST_F31871B677B2E74B , REFERENCE_F31871B677B2E74B , RUST_E6294813556CA3E4 , REFERENCE_E6294813556CA3E4 , RUST_4EF38F828153F5C8 , REFERENCE_4EF38F828153F5C8 , RUST_419EEB1DB1D07D20 , REFERENCE_419EEB1DB1D07D20 , RUST_B9B7EB83B230A22A , REFERENCE_B9B7EB83B230A22A , RUST_4365C812CD1A2A77 , REFERENCE_4365C812CD1A2A77 , RUST_E5206025FA520029 , REFERENCE_E5206025FA520029 , RUST_62E8481739128224 , REFERENCE_62E8481739128224 , RUST_15546F936F78A1DF , REFERENCE_15546F936F78A1DF , RUST_FCC3C21302808A12 , REFERENCE_FCC3C21302808A12 , NATIVE_03DAFA0F05394B65 , RUST_03DAFA0F05394B65 , REFERENCE_03DAFA0F05394B65 , RUST_7F003FE578789040 , REFERENCE_7F003FE578789040 , RUST_DF8E6EF79B529B33 , REFERENCE_DF8E6EF79B529B33 , RUST_46B9F7876DF6CDD3 , REFERENCE_46B9F7876DF6CDD3 , RUST_5300BACFC5D9F471 , REFERENCE_5300BACFC5D9F471 , RUST_2CCFDCD26F15CF23 , REFERENCE_2CCFDCD26F15CF23 , RUST_324D427D6D3DA8DD , REFERENCE_324D427D6D3DA8DD , RUST_229DDDC9C2D13113 , REFERENCE_229DDDC9C2D13113 , RUST_2398CBB8021A5F27 , REFERENCE_2398CBB8021A5F27 , NATIVE_0FB7C23C48AC4A55 , RUST_0FB7C23C48AC4A55 , REFERENCE_0FB7C23C48AC4A55 , RUST_0378FF58D993C5C5 , REFERENCE_0378FF58D993C5C5 , RUST_BC58E822C046DDA9 , REFERENCE_BC58E822C046DDA9 , RUST_5D067FD747DCC5BD , REFERENCE_5D067FD747DCC5BD , RUST_299EB1338DC6289C , REFERENCE_299EB1338DC6289C , RUST_CC61330516C00B8A , REFERENCE_CC61330516C00B8A , RUST_A0A5F24F6D484F54 , REFERENCE_A0A5F24F6D484F54 , RUST_F4C403B048C48BA8 , REFERENCE_F4C403B048C48BA8 , RUST_2547C8DD67D02B80 , REFERENCE_2547C8DD67D02B80 , RUST_2B6A8FD3918C3D8C , REFERENCE_2B6A8FD3918C3D8C , RUST_A51B3BAD2C31CDA5 , REFERENCE_A51B3BAD2C31CDA5] , } , } ,);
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
