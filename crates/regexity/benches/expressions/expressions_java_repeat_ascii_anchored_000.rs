//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_ascii_anchored_000";
regexity::regex!(Native0, "^([0-9]+)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([0-9]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([0-9]+) ?([a-zA-Z]*)$", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([0-9]+) ?([a-zA-Z]*)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(?<val>[0-9.]+)ms$", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?<val>[0-9.]+)ms$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([A-Z0-9]+)\\([0-9]+\\)$", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([A-Z0-9]+)\\([0-9]+\\)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(?<val>[0-9.]+)p(ercentile)?$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(?<val>[0-9.]+)p(ercentile)?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^([a-zA-Z_()]*):[ \t]*([0-9]*)[ \t]*(kB)?",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^([a-zA-Z_()]*):[ \t]*([0-9]*)[ \t]*(kB)?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(AES)([0-9]+)$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(AES)([0-9]+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(AES)_([0-9]+)_CBC$", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(AES)_([0-9]+)_CBC$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z][a-zA-Z0-9+-.]+:", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z][a-zA-Z0-9+-.]+:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[0-9a-zA-Z][0-9a-zA-Z-_\\.]*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[0-9a-zA-Z][0-9a-zA-Z-_\\.]*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[0-9a-zA-Z][0-9a-zA-Z-_.]*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[0-9a-zA-Z][0-9a-zA-Z-_.]*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9a-zA-Z][0-9a-zA-Z-_]*", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9a-zA-Z][0-9a-zA-Z-_]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-zA-Z_][a-zA-Z-_0-9]*$", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-zA-Z_][a-zA-Z-_0-9]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[A-Z][A-Z0-9]*$", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[A-Z][A-Z0-9]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z][a-zA-Z0-9_.-]*$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z][a-zA-Z0-9_.-]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z][A-Za-z0-9]*$", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z][A-Za-z0-9]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-zA-Z][a-zA-Z0-9+.-]*://", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-zA-Z][a-zA-Z0-9+.-]*://", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z][a-zA-Z0-9+.-]*:", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z][a-zA-Z0-9+.-]*:", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[\"']+", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[\"']+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9a-fA-F:]+$", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9a-fA-F:]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0-9a-zA-Z\\-\\.~_]+$", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0-9a-zA-Z\\-\\.~_]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\A\\p{ASCII}+\\z", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\A\\p{ASCII}+\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-zA-Z_.0-9]+$", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-zA-Z_.0-9]+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[A-Z1-9_]+$", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[A-Z1-9_]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[0-7]+$", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[0-7]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[a-zA-Z0-9-._+/!?#]{1,50}$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[a-zA-Z0-9-._+/!?#]{1,50}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[a-zA-Z]{2}$", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[a-zA-Z]{2}$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[0-9a-fA-F]{64}$", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[0-9a-fA-F]{64}$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[0-9a-fA-F]{32}-[0-9]{10}$", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[0-9a-fA-F]{32}-[0-9]{10}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}$",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4,}",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4,}",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9]*$", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9]*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9656usize,
        id: "44c41f249eaa9c09",
        pattern: "^([0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
        dialect: "java",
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
        index: 9657usize,
        id: "9bbdfd7753027e6f",
        pattern: "^([0-9]+) ?([a-zA-Z]*)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-api/src/main/java/org/apache/hadoop/yarn/util/resource/ResourceUtils.java",
        dialect: "java",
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
        index: 9457usize,
        id: "a8851ca289949115",
        pattern: "^(?<val>[0-9.]+)ms$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/reads/FixedSpeculativeRetryPolicy.java",
        dialect: "java",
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
        index: 9701usize,
        id: "5dcc8b26ade60e65",
        pattern: "^([A-Z0-9]+)\\([0-9]+\\)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/pandocfilter/PandocManPageHtmlFilter.java",
        dialect: "java",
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
        index: 9458usize,
        id: "a5ea32bc4163907a",
        pattern: "^(?<val>[0-9.]+)p(ercentile)?$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/reads/PercentileSpeculativeRetryPolicy.java",
        dialect: "java",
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
        index: 9854usize,
        id: "77656810bfad8204",
        pattern: "^([a-zA-Z_()]*):[ \t]*([0-9]*)[ \t]*(kB)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
        dialect: "java",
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
        index: 9524usize,
        id: "0cd377db9154fa03",
        pattern: "^(AES)([0-9]+)$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/CipherSuiteConverter.java",
        dialect: "java",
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
        index: 9527usize,
        id: "9e94db5d96974035",
        pattern: "^(AES)_([0-9]+)_CBC$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/CipherSuiteConverter.java",
        dialect: "java",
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
        index: 11563usize,
        id: "50c4308f10cdefc8",
        pattern: "^[a-zA-Z][a-zA-Z0-9+-.]+:",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/shell/PathData.java",
        dialect: "java",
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
        index: 11119usize,
        id: "1fa0454df4ead3af",
        pattern: "^[0-9a-zA-Z][0-9a-zA-Z-_\\.]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/nodelabels/NodeLabelUtil.java",
        dialect: "java",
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
        index: 11118usize,
        id: "3b76c1d60de95be7",
        pattern: "^[0-9a-zA-Z][0-9a-zA-Z-_.]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/nodelabels/NodeLabelUtil.java",
        dialect: "java",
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
        index: 11120usize,
        id: "aab57683bacd3b69",
        pattern: "^[0-9a-zA-Z][0-9a-zA-Z-_]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/nodelabels/NodeLabelUtil.java",
        dialect: "java",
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
        index: 11606usize,
        id: "3fc6a688e508d3b0",
        pattern: "^[a-zA-Z_][a-zA-Z-_0-9]*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-common/src/main/java/org/apache/flink/table/types/inference/SystemTypeInference.java",
        dialect: "java",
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
        index: 11158usize,
        id: "5489189f22d0551d",
        pattern: "^[A-Z][A-Z0-9]*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/webapp/hamlet2/HamletGen.java",
        dialect: "java",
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
        index: 11648usize,
        id: "75891e8ab01f2b71",
        pattern: "^[a-z][a-zA-Z0-9_.-]*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/security/authz/privilege/ApplicationPrivilege.java",
        dialect: "java",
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
        index: 11631usize,
        id: "76ac097be30b973d",
        pattern: "^[a-z][A-Za-z0-9]*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/security/authz/privilege/ApplicationPrivilege.java",
        dialect: "java",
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
        index: 11566usize,
        id: "53c19d1de6b7d469",
        pattern: "^[a-zA-Z][a-zA-Z0-9+.-]*://",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/rest/admin-v2/services/src/main/java/org/keycloak/representations/admin/v2/validators/ValidRedirectUrisValidator.java",
        dialect: "java",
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
        index: 11565usize,
        id: "bd512a684677611b",
        pattern: "^[a-zA-Z][a-zA-Z0-9+.-]*:",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/adapters/saml/wildfly-elytron/src/main/java/org/keycloak/adapters/saml/elytron/KeycloakHttpServerAuthenticationMechanism.java",
        dialect: "java",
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
        index: 10934usize,
        id: "fea628bf94e37b45",
        pattern: "^[\"']+",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/filter/TopicFilter.java",
        dialect: "java",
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
        index: 11081usize,
        id: "35bfa09d0700caea",
        pattern: "^[0-9a-fA-F:]+$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/util/FingerprintTrustManagerFactory.java",
        dialect: "java",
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
        index: 11115usize,
        id: "39ff057ced00a6ba",
        pattern: "^[0-9a-zA-Z\\-\\.~_]+$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/clientpolicy/executor/PKCEEnforcerExecutor.java",
        dialect: "java",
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
        index: 7188usize,
        id: "4f1c5135011f3a00",
        pattern: "\\A\\p{ASCII}+\\z",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/security/HudsonPrivateSecurityRealm.java",
        dialect: "java",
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
        index: 11596usize,
        id: "8b17ec1e527c1bd5",
        pattern: "^[a-zA-Z_.0-9]+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/webapp/view/Html.java",
        dialect: "java",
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
        index: 11152usize,
        id: "af62cdf9ab4ccc64",
        pattern: "^[A-Z1-9_]+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/virtual/CollectionVirtualTableAdapter.java",
        dialect: "java",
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
        index: 11018usize,
        id: "d0593bbfd3a9a6ae",
        pattern: "^[0-7]+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/ant/blob/c5992c16cd55ced71857a1975c9cbbf6fe362c57/src/main/org/apache/tools/ant/types/selectors/PosixPermissionsSelector.java",
        dialect: "java",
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
        index: 11488usize,
        id: "3ff7bd081878c3e2",
        pattern: "^[a-zA-Z0-9-._+/!?#]{1,50}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/protocol/oidc/grants/ciba/endpoints/BackchannelAuthenticationEndpoint.java",
        dialect: "java",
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
        index: 11587usize,
        id: "948689d243890e05",
        pattern: "^[a-zA-Z]{2}$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/util/Currency.java",
        dialect: "java",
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
        index: 11088usize,
        id: "ca78fce58a73b4eb",
        pattern: "^[0-9a-fA-F]{64}$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/apm/src/main/java/org/elasticsearch/telemetry/apm/internal/export/otelsdk/OtelSdkResource.java",
        dialect: "java",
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
        index: 11086usize,
        id: "e13cd37a707e094a",
        pattern: "^[0-9a-fA-F]{32}-[0-9]{10}$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/apm/src/main/java/org/elasticsearch/telemetry/apm/internal/export/otelsdk/OtelSdkResource.java",
        dialect: "java",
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
        index: 11091usize,
        id: "de5013d913c07e8d",
        pattern: "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/authzen/services/src/main/java/org/keycloak/authorization/authzen/AuthZenResource.java",
        dialect: "java",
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
        index: 11090usize,
        id: "3835908f89b9c667",
        pattern: "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4,}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/apm/src/main/java/org/elasticsearch/telemetry/apm/internal/export/otelsdk/OtelSdkResource.java",
        dialect: "java",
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
        index: 11039usize,
        id: "0fe36a13318c35e5",
        pattern: "^[0-9]*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-client/src/main/java/org/apache/hadoop/yarn/client/cli/RMAdminCLI.java",
        dialect: "java",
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
    fn setup_rust_44c41f249eaa9c09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44C41F249EAA9C09, GROUP_NAME, "count_rust_0_9_44c41f249eaa9c09")]
    #[bench::empty(args = (0usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44c41f249eaa9c09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44c41f249eaa9c09)]
    fn rust_44c41f249eaa9c09(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44c41f249eaa9c09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c41f249eaa9c09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C41F249EAA9C09,
        GROUP_NAME,
        "count_rust_0_9_44c41f249eaa9c09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c41f249eaa9c09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c41f249eaa9c09)]
    fn reference_44c41f249eaa9c09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c41f249eaa9c09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bbdfd7753027e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BBDFD7753027E6F,
        GROUP_NAME,
        "count_java_0_9_a_za_9bbdfd7753027e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bbdfd7753027e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bbdfd7753027e6f)]
    fn native_9bbdfd7753027e6f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bbdfd7753027e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bbdfd7753027e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BBDFD7753027E6F,
        GROUP_NAME,
        "count_rust_0_9_a_za_9bbdfd7753027e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bbdfd7753027e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bbdfd7753027e6f)]
    fn rust_9bbdfd7753027e6f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bbdfd7753027e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bbdfd7753027e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BBDFD7753027E6F,
        GROUP_NAME,
        "count_rust_0_9_a_za_9bbdfd7753027e6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bbdfd7753027e6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bbdfd7753027e6f)]
    fn reference_9bbdfd7753027e6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bbdfd7753027e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8851ca289949115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8851CA289949115,
        GROUP_NAME,
        "count_java_val_0_9_ms_a8851ca289949115"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8851ca289949115)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8851ca289949115)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8851ca289949115)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8851ca289949115)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8851ca289949115)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8851ca289949115)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8851ca289949115)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8851ca289949115)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8851ca289949115)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8851ca289949115)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8851ca289949115)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8851ca289949115)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8851ca289949115)]
    fn native_a8851ca289949115(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8851ca289949115"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8851ca289949115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8851CA289949115,
        GROUP_NAME,
        "count_rust_val_0_9_ms_a8851ca289949115"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8851ca289949115)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8851ca289949115)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8851ca289949115)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8851ca289949115)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8851ca289949115)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8851ca289949115)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8851ca289949115)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8851ca289949115)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8851ca289949115)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8851ca289949115)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8851ca289949115)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8851ca289949115)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8851ca289949115)]
    fn rust_a8851ca289949115(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8851ca289949115"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8851ca289949115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8851CA289949115,
        GROUP_NAME,
        "count_rust_val_0_9_ms_a8851ca289949115"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8851ca289949115)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8851ca289949115)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8851ca289949115)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8851ca289949115)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8851ca289949115)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8851ca289949115)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8851ca289949115)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8851ca289949115)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8851ca289949115)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8851ca289949115)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8851ca289949115)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8851ca289949115)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8851ca289949115)]
    fn reference_a8851ca289949115(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8851ca289949115"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dcc8b26ade60e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DCC8B26ADE60E65,
        GROUP_NAME,
        "count_java_a_z0_9_0_5dcc8b26ade60e65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dcc8b26ade60e65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dcc8b26ade60e65)]
    fn native_5dcc8b26ade60e65(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dcc8b26ade60e65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dcc8b26ade60e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DCC8B26ADE60E65,
        GROUP_NAME,
        "count_rust_a_z0_9_0_5dcc8b26ade60e65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dcc8b26ade60e65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dcc8b26ade60e65)]
    fn rust_5dcc8b26ade60e65(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dcc8b26ade60e65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dcc8b26ade60e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DCC8B26ADE60E65,
        GROUP_NAME,
        "count_rust_a_z0_9_0_5dcc8b26ade60e65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dcc8b26ade60e65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dcc8b26ade60e65)]
    fn reference_5dcc8b26ade60e65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dcc8b26ade60e65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5ea32bc4163907a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5EA32BC4163907A,
        GROUP_NAME,
        "count_java_val_0_9_p_a5ea32bc4163907a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5ea32bc4163907a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5ea32bc4163907a)]
    fn native_a5ea32bc4163907a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5ea32bc4163907a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5ea32bc4163907a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5EA32BC4163907A,
        GROUP_NAME,
        "count_rust_val_0_9_p_a5ea32bc4163907a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5ea32bc4163907a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5ea32bc4163907a)]
    fn rust_a5ea32bc4163907a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5ea32bc4163907a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5ea32bc4163907a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5EA32BC4163907A,
        GROUP_NAME,
        "count_rust_val_0_9_p_a5ea32bc4163907a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5ea32bc4163907a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5ea32bc4163907a)]
    fn reference_a5ea32bc4163907a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5ea32bc4163907a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77656810bfad8204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77656810BFAD8204,
        GROUP_NAME,
        "count_rust_a_za_z_0_77656810bfad8204"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77656810bfad8204)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77656810bfad8204)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77656810bfad8204)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77656810bfad8204)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77656810bfad8204)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77656810bfad8204)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77656810bfad8204)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77656810bfad8204)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77656810bfad8204)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77656810bfad8204)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77656810bfad8204)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77656810bfad8204)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77656810bfad8204)]
    fn rust_77656810bfad8204(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77656810bfad8204"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77656810bfad8204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77656810BFAD8204,
        GROUP_NAME,
        "count_rust_a_za_z_0_77656810bfad8204"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77656810bfad8204)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77656810bfad8204)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77656810bfad8204)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77656810bfad8204)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77656810bfad8204)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77656810bfad8204)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77656810bfad8204)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77656810bfad8204)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77656810bfad8204)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77656810bfad8204)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77656810bfad8204)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77656810bfad8204)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77656810bfad8204)]
    fn reference_77656810bfad8204(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77656810bfad8204"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cd377db9154fa03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CD377DB9154FA03,
        GROUP_NAME,
        "count_java_aes_0_9_0cd377db9154fa03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cd377db9154fa03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cd377db9154fa03)]
    fn native_0cd377db9154fa03(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cd377db9154fa03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cd377db9154fa03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CD377DB9154FA03,
        GROUP_NAME,
        "count_rust_aes_0_9_0cd377db9154fa03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cd377db9154fa03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cd377db9154fa03)]
    fn rust_0cd377db9154fa03(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cd377db9154fa03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cd377db9154fa03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CD377DB9154FA03,
        GROUP_NAME,
        "count_rust_aes_0_9_0cd377db9154fa03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cd377db9154fa03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cd377db9154fa03)]
    fn reference_0cd377db9154fa03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cd377db9154fa03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e94db5d96974035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E94DB5D96974035,
        GROUP_NAME,
        "count_java_aes_0_9_cbc_9e94db5d96974035"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e94db5d96974035)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e94db5d96974035)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e94db5d96974035)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e94db5d96974035)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e94db5d96974035)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e94db5d96974035)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e94db5d96974035)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e94db5d96974035)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e94db5d96974035)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e94db5d96974035)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e94db5d96974035)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e94db5d96974035)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e94db5d96974035)]
    fn native_9e94db5d96974035(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e94db5d96974035"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e94db5d96974035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E94DB5D96974035,
        GROUP_NAME,
        "count_rust_aes_0_9_cbc_9e94db5d96974035"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e94db5d96974035)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e94db5d96974035)]
    fn rust_9e94db5d96974035(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e94db5d96974035"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e94db5d96974035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E94DB5D96974035,
        GROUP_NAME,
        "count_rust_aes_0_9_cbc_9e94db5d96974035"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e94db5d96974035)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e94db5d96974035)]
    fn reference_9e94db5d96974035(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e94db5d96974035"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50c4308f10cdefc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50C4308F10CDEFC8,
        GROUP_NAME,
        "count_rust_a_za_z_a_50c4308f10cdefc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50c4308f10cdefc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50c4308f10cdefc8)]
    fn rust_50c4308f10cdefc8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50c4308f10cdefc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50c4308f10cdefc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50C4308F10CDEFC8,
        GROUP_NAME,
        "count_rust_a_za_z_a_50c4308f10cdefc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50c4308f10cdefc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50c4308f10cdefc8)]
    fn reference_50c4308f10cdefc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50c4308f10cdefc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fa0454df4ead3af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FA0454DF4EAD3AF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1fa0454df4ead3af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fa0454df4ead3af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fa0454df4ead3af)]
    fn rust_1fa0454df4ead3af(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fa0454df4ead3af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fa0454df4ead3af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FA0454DF4EAD3AF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1fa0454df4ead3af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fa0454df4ead3af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fa0454df4ead3af)]
    fn reference_1fa0454df4ead3af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fa0454df4ead3af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b76c1d60de95be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B76C1D60DE95BE7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3b76c1d60de95be7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b76c1d60de95be7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b76c1d60de95be7)]
    fn rust_3b76c1d60de95be7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b76c1d60de95be7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b76c1d60de95be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B76C1D60DE95BE7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3b76c1d60de95be7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b76c1d60de95be7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b76c1d60de95be7)]
    fn reference_3b76c1d60de95be7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b76c1d60de95be7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aab57683bacd3b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAB57683BACD3B69,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aab57683bacd3b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aab57683bacd3b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aab57683bacd3b69)]
    fn rust_aab57683bacd3b69(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aab57683bacd3b69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aab57683bacd3b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAB57683BACD3B69,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aab57683bacd3b69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aab57683bacd3b69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aab57683bacd3b69)]
    fn reference_aab57683bacd3b69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aab57683bacd3b69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fc6a688e508d3b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FC6A688E508D3B0,
        GROUP_NAME,
        "count_java_a_za_z_a_3fc6a688e508d3b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fc6a688e508d3b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fc6a688e508d3b0)]
    fn native_3fc6a688e508d3b0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fc6a688e508d3b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fc6a688e508d3b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FC6A688E508D3B0,
        GROUP_NAME,
        "count_rust_a_za_z_a_3fc6a688e508d3b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fc6a688e508d3b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fc6a688e508d3b0)]
    fn rust_3fc6a688e508d3b0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fc6a688e508d3b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc6a688e508d3b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC6A688E508D3B0,
        GROUP_NAME,
        "count_rust_a_za_z_a_3fc6a688e508d3b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc6a688e508d3b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc6a688e508d3b0)]
    fn reference_3fc6a688e508d3b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc6a688e508d3b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5489189f22d0551d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5489189F22D0551D,
        GROUP_NAME,
        "count_java_a_z_a_z0_5489189f22d0551d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5489189f22d0551d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5489189f22d0551d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5489189f22d0551d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5489189f22d0551d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5489189f22d0551d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5489189f22d0551d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5489189f22d0551d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5489189f22d0551d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5489189f22d0551d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5489189f22d0551d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5489189f22d0551d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5489189f22d0551d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5489189f22d0551d)]
    fn native_5489189f22d0551d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5489189f22d0551d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5489189f22d0551d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5489189F22D0551D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5489189f22d0551d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5489189f22d0551d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5489189f22d0551d)]
    fn rust_5489189f22d0551d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5489189f22d0551d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5489189f22d0551d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5489189F22D0551D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_5489189f22d0551d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5489189f22d0551d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5489189f22d0551d)]
    fn reference_5489189f22d0551d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5489189f22d0551d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75891e8ab01f2b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75891E8AB01F2B71,
        GROUP_NAME,
        "count_java_a_z_a_za_75891e8ab01f2b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::space_run(args = (8usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::alternating(args = (10usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75891e8ab01f2b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75891e8ab01f2b71)]
    fn native_75891e8ab01f2b71(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75891e8ab01f2b71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75891e8ab01f2b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75891E8AB01F2B71,
        GROUP_NAME,
        "count_rust_a_z_a_za_75891e8ab01f2b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75891e8ab01f2b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75891e8ab01f2b71)]
    fn rust_75891e8ab01f2b71(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75891e8ab01f2b71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75891e8ab01f2b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75891E8AB01F2B71,
        GROUP_NAME,
        "count_rust_a_z_a_za_75891e8ab01f2b71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75891e8ab01f2b71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75891e8ab01f2b71)]
    fn reference_75891e8ab01f2b71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75891e8ab01f2b71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76ac097be30b973d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76AC097BE30B973D,
        GROUP_NAME,
        "count_java_a_z_a_za_76ac097be30b973d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76ac097be30b973d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76ac097be30b973d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76ac097be30b973d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76ac097be30b973d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76ac097be30b973d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76ac097be30b973d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76ac097be30b973d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76ac097be30b973d)]
    #[bench::space_run(args = (8usize), setup = setup_native_76ac097be30b973d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76ac097be30b973d)]
    #[bench::alternating(args = (10usize), setup = setup_native_76ac097be30b973d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76ac097be30b973d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76ac097be30b973d)]
    fn native_76ac097be30b973d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76ac097be30b973d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76ac097be30b973d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76AC097BE30B973D,
        GROUP_NAME,
        "count_rust_a_z_a_za_76ac097be30b973d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76ac097be30b973d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76ac097be30b973d)]
    fn rust_76ac097be30b973d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76ac097be30b973d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76ac097be30b973d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76AC097BE30B973D,
        GROUP_NAME,
        "count_rust_a_z_a_za_76ac097be30b973d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76ac097be30b973d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76ac097be30b973d)]
    fn reference_76ac097be30b973d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76ac097be30b973d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53c19d1de6b7d469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53C19D1DE6B7D469,
        GROUP_NAME,
        "count_rust_a_za_z_a_53c19d1de6b7d469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53c19d1de6b7d469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53c19d1de6b7d469)]
    fn rust_53c19d1de6b7d469(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53c19d1de6b7d469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53c19d1de6b7d469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53C19D1DE6B7D469,
        GROUP_NAME,
        "count_rust_a_za_z_a_53c19d1de6b7d469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53c19d1de6b7d469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53c19d1de6b7d469)]
    fn reference_53c19d1de6b7d469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53c19d1de6b7d469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd512a684677611b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD512A684677611B,
        GROUP_NAME,
        "count_rust_a_za_z_a_bd512a684677611b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd512a684677611b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd512a684677611b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd512a684677611b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd512a684677611b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd512a684677611b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd512a684677611b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd512a684677611b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd512a684677611b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd512a684677611b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd512a684677611b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd512a684677611b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd512a684677611b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd512a684677611b)]
    fn rust_bd512a684677611b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd512a684677611b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd512a684677611b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD512A684677611B,
        GROUP_NAME,
        "count_rust_a_za_z_a_bd512a684677611b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd512a684677611b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd512a684677611b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd512a684677611b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd512a684677611b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd512a684677611b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd512a684677611b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd512a684677611b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd512a684677611b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd512a684677611b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd512a684677611b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd512a684677611b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd512a684677611b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd512a684677611b)]
    fn reference_bd512a684677611b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd512a684677611b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fea628bf94e37b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEA628BF94E37B45,
        GROUP_NAME,
        "count_rust_pattern_fea628bf94e37b45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fea628bf94e37b45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fea628bf94e37b45)]
    fn rust_fea628bf94e37b45(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fea628bf94e37b45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fea628bf94e37b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEA628BF94E37B45,
        GROUP_NAME,
        "count_rust_pattern_fea628bf94e37b45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fea628bf94e37b45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fea628bf94e37b45)]
    fn reference_fea628bf94e37b45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fea628bf94e37b45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35bfa09d0700caea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35BFA09D0700CAEA,
        GROUP_NAME,
        "count_java_0_9a_fa_f_35bfa09d0700caea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::space_run(args = (8usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::alternating(args = (10usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35bfa09d0700caea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35bfa09d0700caea)]
    fn native_35bfa09d0700caea(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35bfa09d0700caea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35bfa09d0700caea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35BFA09D0700CAEA,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_35bfa09d0700caea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35bfa09d0700caea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35bfa09d0700caea)]
    fn rust_35bfa09d0700caea(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35bfa09d0700caea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35bfa09d0700caea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35BFA09D0700CAEA,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_35bfa09d0700caea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35bfa09d0700caea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35bfa09d0700caea)]
    fn reference_35bfa09d0700caea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35bfa09d0700caea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39ff057ced00a6ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39FF057CED00A6BA,
        GROUP_NAME,
        "count_java_0_9a_za_z_39ff057ced00a6ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39ff057ced00a6ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39ff057ced00a6ba)]
    fn native_39ff057ced00a6ba(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39ff057ced00a6ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39ff057ced00a6ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39FF057CED00A6BA,
        GROUP_NAME,
        "count_rust_0_9a_za_z_39ff057ced00a6ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39ff057ced00a6ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39ff057ced00a6ba)]
    fn rust_39ff057ced00a6ba(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39ff057ced00a6ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39ff057ced00a6ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39FF057CED00A6BA,
        GROUP_NAME,
        "count_rust_0_9a_za_z_39ff057ced00a6ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39ff057ced00a6ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39ff057ced00a6ba)]
    fn reference_39ff057ced00a6ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39ff057ced00a6ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f1c5135011f3a00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F1C5135011F3A00,
        GROUP_NAME,
        "count_rust_a_p_ascii_z_4f1c5135011f3a00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f1c5135011f3a00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f1c5135011f3a00)]
    fn rust_4f1c5135011f3a00(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f1c5135011f3a00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f1c5135011f3a00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F1C5135011F3A00,
        GROUP_NAME,
        "count_rust_a_p_ascii_z_4f1c5135011f3a00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f1c5135011f3a00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f1c5135011f3a00)]
    fn reference_4f1c5135011f3a00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f1c5135011f3a00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b17ec1e527c1bd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B17EC1E527C1BD5,
        GROUP_NAME,
        "count_java_a_za_z_0_8b17ec1e527c1bd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b17ec1e527c1bd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b17ec1e527c1bd5)]
    fn native_8b17ec1e527c1bd5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b17ec1e527c1bd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b17ec1e527c1bd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B17EC1E527C1BD5,
        GROUP_NAME,
        "count_rust_a_za_z_0_8b17ec1e527c1bd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b17ec1e527c1bd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b17ec1e527c1bd5)]
    fn rust_8b17ec1e527c1bd5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b17ec1e527c1bd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b17ec1e527c1bd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B17EC1E527C1BD5,
        GROUP_NAME,
        "count_rust_a_za_z_0_8b17ec1e527c1bd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b17ec1e527c1bd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b17ec1e527c1bd5)]
    fn reference_8b17ec1e527c1bd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b17ec1e527c1bd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af62cdf9ab4ccc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF62CDF9AB4CCC64,
        GROUP_NAME,
        "count_java_a_z1_9_af62cdf9ab4ccc64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::space_run(args = (8usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::alternating(args = (10usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af62cdf9ab4ccc64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af62cdf9ab4ccc64)]
    fn native_af62cdf9ab4ccc64(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af62cdf9ab4ccc64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af62cdf9ab4ccc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF62CDF9AB4CCC64,
        GROUP_NAME,
        "count_rust_a_z1_9_af62cdf9ab4ccc64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af62cdf9ab4ccc64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af62cdf9ab4ccc64)]
    fn rust_af62cdf9ab4ccc64(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af62cdf9ab4ccc64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af62cdf9ab4ccc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF62CDF9AB4CCC64,
        GROUP_NAME,
        "count_rust_a_z1_9_af62cdf9ab4ccc64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af62cdf9ab4ccc64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af62cdf9ab4ccc64)]
    fn reference_af62cdf9ab4ccc64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af62cdf9ab4ccc64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0593bbfd3a9a6ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D0593BBFD3A9A6AE, GROUP_NAME, "count_java_0_7_d0593bbfd3a9a6ae")]
    #[bench::empty(args = (0usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0593bbfd3a9a6ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0593bbfd3a9a6ae)]
    fn native_d0593bbfd3a9a6ae(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0593bbfd3a9a6ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0593bbfd3a9a6ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D0593BBFD3A9A6AE, GROUP_NAME, "count_rust_0_7_d0593bbfd3a9a6ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0593bbfd3a9a6ae)]
    fn rust_d0593bbfd3a9a6ae(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0593bbfd3a9a6ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0593bbfd3a9a6ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0593BBFD3A9A6AE,
        GROUP_NAME,
        "count_rust_0_7_d0593bbfd3a9a6ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0593bbfd3a9a6ae)]
    fn reference_d0593bbfd3a9a6ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0593bbfd3a9a6ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ff7bd081878c3e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FF7BD081878C3E2,
        GROUP_NAME,
        "count_java_a_za_z0_9_3ff7bd081878c3e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ff7bd081878c3e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ff7bd081878c3e2)]
    fn native_3ff7bd081878c3e2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ff7bd081878c3e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ff7bd081878c3e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FF7BD081878C3E2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3ff7bd081878c3e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ff7bd081878c3e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ff7bd081878c3e2)]
    fn rust_3ff7bd081878c3e2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ff7bd081878c3e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ff7bd081878c3e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FF7BD081878C3E2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3ff7bd081878c3e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ff7bd081878c3e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ff7bd081878c3e2)]
    fn reference_3ff7bd081878c3e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ff7bd081878c3e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_948689d243890e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_948689D243890E05,
        GROUP_NAME,
        "count_java_a_za_z_2_948689d243890e05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_948689d243890e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_948689d243890e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_948689d243890e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_948689d243890e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_948689d243890e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_948689d243890e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_948689d243890e05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_948689d243890e05)]
    #[bench::space_run(args = (8usize), setup = setup_native_948689d243890e05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_948689d243890e05)]
    #[bench::alternating(args = (10usize), setup = setup_native_948689d243890e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_948689d243890e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_948689d243890e05)]
    fn native_948689d243890e05(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_948689d243890e05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_948689d243890e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_948689D243890E05,
        GROUP_NAME,
        "count_rust_a_za_z_2_948689d243890e05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_948689d243890e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_948689d243890e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_948689d243890e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_948689d243890e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_948689d243890e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_948689d243890e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_948689d243890e05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_948689d243890e05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_948689d243890e05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_948689d243890e05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_948689d243890e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_948689d243890e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_948689d243890e05)]
    fn rust_948689d243890e05(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_948689d243890e05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_948689d243890e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_948689D243890E05,
        GROUP_NAME,
        "count_rust_a_za_z_2_948689d243890e05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_948689d243890e05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_948689d243890e05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_948689d243890e05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_948689d243890e05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_948689d243890e05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_948689d243890e05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_948689d243890e05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_948689d243890e05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_948689d243890e05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_948689d243890e05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_948689d243890e05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_948689d243890e05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_948689d243890e05)]
    fn reference_948689d243890e05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_948689d243890e05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca78fce58a73b4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA78FCE58A73B4EB,
        GROUP_NAME,
        "count_java_0_9a_fa_f_ca78fce58a73b4eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca78fce58a73b4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca78fce58a73b4eb)]
    fn native_ca78fce58a73b4eb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca78fce58a73b4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca78fce58a73b4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA78FCE58A73B4EB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ca78fce58a73b4eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca78fce58a73b4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca78fce58a73b4eb)]
    fn rust_ca78fce58a73b4eb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca78fce58a73b4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca78fce58a73b4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA78FCE58A73B4EB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ca78fce58a73b4eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca78fce58a73b4eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca78fce58a73b4eb)]
    fn reference_ca78fce58a73b4eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca78fce58a73b4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e13cd37a707e094a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E13CD37A707E094A,
        GROUP_NAME,
        "count_java_0_9a_fa_f_e13cd37a707e094a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e13cd37a707e094a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e13cd37a707e094a)]
    fn native_e13cd37a707e094a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e13cd37a707e094a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e13cd37a707e094a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E13CD37A707E094A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e13cd37a707e094a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e13cd37a707e094a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e13cd37a707e094a)]
    fn rust_e13cd37a707e094a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e13cd37a707e094a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e13cd37a707e094a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E13CD37A707E094A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e13cd37a707e094a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e13cd37a707e094a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e13cd37a707e094a)]
    fn reference_e13cd37a707e094a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e13cd37a707e094a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de5013d913c07e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE5013D913C07E8D,
        GROUP_NAME,
        "count_java_0_9a_fa_f_de5013d913c07e8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de5013d913c07e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de5013d913c07e8d)]
    fn native_de5013d913c07e8d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de5013d913c07e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de5013d913c07e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE5013D913C07E8D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_de5013d913c07e8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de5013d913c07e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de5013d913c07e8d)]
    fn rust_de5013d913c07e8d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de5013d913c07e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de5013d913c07e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE5013D913C07E8D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_de5013d913c07e8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de5013d913c07e8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de5013d913c07e8d)]
    fn reference_de5013d913c07e8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de5013d913c07e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3835908f89b9c667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3835908F89B9C667,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_3835908f89b9c667"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3835908f89b9c667)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3835908f89b9c667)]
    fn rust_3835908f89b9c667(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3835908f89b9c667"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3835908f89b9c667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3835908F89B9C667,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_3835908f89b9c667"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3835908f89b9c667)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3835908f89b9c667)]
    fn reference_3835908f89b9c667(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3835908f89b9c667"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fe36a13318c35e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0FE36A13318C35E5, GROUP_NAME, "count_java_0_9_0fe36a13318c35e5")]
    #[bench::empty(args = (0usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fe36a13318c35e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fe36a13318c35e5)]
    fn native_0fe36a13318c35e5(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fe36a13318c35e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fe36a13318c35e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0FE36A13318C35E5, GROUP_NAME, "count_rust_0_9_0fe36a13318c35e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fe36a13318c35e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fe36a13318c35e5)]
    fn rust_0fe36a13318c35e5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fe36a13318c35e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fe36a13318c35e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FE36A13318C35E5,
        GROUP_NAME,
        "count_rust_0_9_0fe36a13318c35e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fe36a13318c35e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fe36a13318c35e5)]
    fn reference_0fe36a13318c35e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fe36a13318c35e5"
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
                criterion::BenchmarkId::new(RUST_44C41F249EAA9C09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44c41f249eaa9c09(regime);
                    bencher.iter(|| rust_44c41f249eaa9c09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C41F249EAA9C09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c41f249eaa9c09(regime);
                    bencher.iter(|| reference_44c41f249eaa9c09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BBDFD7753027E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bbdfd7753027e6f(regime);
                    bencher.iter(|| native_9bbdfd7753027e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BBDFD7753027E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bbdfd7753027e6f(regime);
                    bencher.iter(|| rust_9bbdfd7753027e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BBDFD7753027E6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bbdfd7753027e6f(regime);
                    bencher.iter(|| reference_9bbdfd7753027e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8851CA289949115.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8851ca289949115(regime);
                    bencher.iter(|| native_a8851ca289949115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8851CA289949115.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8851ca289949115(regime);
                    bencher.iter(|| rust_a8851ca289949115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8851CA289949115.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8851ca289949115(regime);
                    bencher.iter(|| reference_a8851ca289949115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DCC8B26ADE60E65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dcc8b26ade60e65(regime);
                    bencher.iter(|| native_5dcc8b26ade60e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DCC8B26ADE60E65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dcc8b26ade60e65(regime);
                    bencher.iter(|| rust_5dcc8b26ade60e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DCC8B26ADE60E65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dcc8b26ade60e65(regime);
                    bencher.iter(|| reference_5dcc8b26ade60e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5EA32BC4163907A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5ea32bc4163907a(regime);
                    bencher.iter(|| native_a5ea32bc4163907a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5EA32BC4163907A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5ea32bc4163907a(regime);
                    bencher.iter(|| rust_a5ea32bc4163907a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5EA32BC4163907A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5ea32bc4163907a(regime);
                    bencher.iter(|| reference_a5ea32bc4163907a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77656810BFAD8204.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77656810bfad8204(regime);
                    bencher.iter(|| rust_77656810bfad8204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77656810BFAD8204.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77656810bfad8204(regime);
                    bencher.iter(|| reference_77656810bfad8204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CD377DB9154FA03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cd377db9154fa03(regime);
                    bencher.iter(|| native_0cd377db9154fa03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CD377DB9154FA03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cd377db9154fa03(regime);
                    bencher.iter(|| rust_0cd377db9154fa03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CD377DB9154FA03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cd377db9154fa03(regime);
                    bencher.iter(|| reference_0cd377db9154fa03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E94DB5D96974035.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e94db5d96974035(regime);
                    bencher.iter(|| native_9e94db5d96974035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E94DB5D96974035.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e94db5d96974035(regime);
                    bencher.iter(|| rust_9e94db5d96974035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E94DB5D96974035.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e94db5d96974035(regime);
                    bencher.iter(|| reference_9e94db5d96974035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50C4308F10CDEFC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50c4308f10cdefc8(regime);
                    bencher.iter(|| rust_50c4308f10cdefc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50C4308F10CDEFC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50c4308f10cdefc8(regime);
                    bencher.iter(|| reference_50c4308f10cdefc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FA0454DF4EAD3AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fa0454df4ead3af(regime);
                    bencher.iter(|| rust_1fa0454df4ead3af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FA0454DF4EAD3AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fa0454df4ead3af(regime);
                    bencher.iter(|| reference_1fa0454df4ead3af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B76C1D60DE95BE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b76c1d60de95be7(regime);
                    bencher.iter(|| rust_3b76c1d60de95be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B76C1D60DE95BE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b76c1d60de95be7(regime);
                    bencher.iter(|| reference_3b76c1d60de95be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAB57683BACD3B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aab57683bacd3b69(regime);
                    bencher.iter(|| rust_aab57683bacd3b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAB57683BACD3B69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aab57683bacd3b69(regime);
                    bencher.iter(|| reference_aab57683bacd3b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FC6A688E508D3B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fc6a688e508d3b0(regime);
                    bencher.iter(|| native_3fc6a688e508d3b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FC6A688E508D3B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fc6a688e508d3b0(regime);
                    bencher.iter(|| rust_3fc6a688e508d3b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC6A688E508D3B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc6a688e508d3b0(regime);
                    bencher.iter(|| reference_3fc6a688e508d3b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5489189F22D0551D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5489189f22d0551d(regime);
                    bencher.iter(|| native_5489189f22d0551d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5489189F22D0551D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5489189f22d0551d(regime);
                    bencher.iter(|| rust_5489189f22d0551d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5489189F22D0551D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5489189f22d0551d(regime);
                    bencher.iter(|| reference_5489189f22d0551d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75891E8AB01F2B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75891e8ab01f2b71(regime);
                    bencher.iter(|| native_75891e8ab01f2b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75891E8AB01F2B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75891e8ab01f2b71(regime);
                    bencher.iter(|| rust_75891e8ab01f2b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75891E8AB01F2B71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75891e8ab01f2b71(regime);
                    bencher.iter(|| reference_75891e8ab01f2b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76AC097BE30B973D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76ac097be30b973d(regime);
                    bencher.iter(|| native_76ac097be30b973d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76AC097BE30B973D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76ac097be30b973d(regime);
                    bencher.iter(|| rust_76ac097be30b973d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76AC097BE30B973D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76ac097be30b973d(regime);
                    bencher.iter(|| reference_76ac097be30b973d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53C19D1DE6B7D469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53c19d1de6b7d469(regime);
                    bencher.iter(|| rust_53c19d1de6b7d469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53C19D1DE6B7D469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53c19d1de6b7d469(regime);
                    bencher.iter(|| reference_53c19d1de6b7d469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD512A684677611B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd512a684677611b(regime);
                    bencher.iter(|| rust_bd512a684677611b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD512A684677611B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd512a684677611b(regime);
                    bencher.iter(|| reference_bd512a684677611b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEA628BF94E37B45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fea628bf94e37b45(regime);
                    bencher.iter(|| rust_fea628bf94e37b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEA628BF94E37B45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fea628bf94e37b45(regime);
                    bencher.iter(|| reference_fea628bf94e37b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35BFA09D0700CAEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35bfa09d0700caea(regime);
                    bencher.iter(|| native_35bfa09d0700caea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35BFA09D0700CAEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35bfa09d0700caea(regime);
                    bencher.iter(|| rust_35bfa09d0700caea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35BFA09D0700CAEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35bfa09d0700caea(regime);
                    bencher.iter(|| reference_35bfa09d0700caea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39FF057CED00A6BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39ff057ced00a6ba(regime);
                    bencher.iter(|| native_39ff057ced00a6ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39FF057CED00A6BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39ff057ced00a6ba(regime);
                    bencher.iter(|| rust_39ff057ced00a6ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39FF057CED00A6BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39ff057ced00a6ba(regime);
                    bencher.iter(|| reference_39ff057ced00a6ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F1C5135011F3A00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f1c5135011f3a00(regime);
                    bencher.iter(|| rust_4f1c5135011f3a00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F1C5135011F3A00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f1c5135011f3a00(regime);
                    bencher.iter(|| reference_4f1c5135011f3a00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B17EC1E527C1BD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b17ec1e527c1bd5(regime);
                    bencher.iter(|| native_8b17ec1e527c1bd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B17EC1E527C1BD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b17ec1e527c1bd5(regime);
                    bencher.iter(|| rust_8b17ec1e527c1bd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B17EC1E527C1BD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b17ec1e527c1bd5(regime);
                    bencher.iter(|| reference_8b17ec1e527c1bd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF62CDF9AB4CCC64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af62cdf9ab4ccc64(regime);
                    bencher.iter(|| native_af62cdf9ab4ccc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF62CDF9AB4CCC64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af62cdf9ab4ccc64(regime);
                    bencher.iter(|| rust_af62cdf9ab4ccc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF62CDF9AB4CCC64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af62cdf9ab4ccc64(regime);
                    bencher.iter(|| reference_af62cdf9ab4ccc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0593BBFD3A9A6AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0593bbfd3a9a6ae(regime);
                    bencher.iter(|| native_d0593bbfd3a9a6ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0593BBFD3A9A6AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0593bbfd3a9a6ae(regime);
                    bencher.iter(|| rust_d0593bbfd3a9a6ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0593BBFD3A9A6AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0593bbfd3a9a6ae(regime);
                    bencher.iter(|| reference_d0593bbfd3a9a6ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FF7BD081878C3E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ff7bd081878c3e2(regime);
                    bencher.iter(|| native_3ff7bd081878c3e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FF7BD081878C3E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ff7bd081878c3e2(regime);
                    bencher.iter(|| rust_3ff7bd081878c3e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FF7BD081878C3E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ff7bd081878c3e2(regime);
                    bencher.iter(|| reference_3ff7bd081878c3e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_948689D243890E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_948689d243890e05(regime);
                    bencher.iter(|| native_948689d243890e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_948689D243890E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_948689d243890e05(regime);
                    bencher.iter(|| rust_948689d243890e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_948689D243890E05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_948689d243890e05(regime);
                    bencher.iter(|| reference_948689d243890e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA78FCE58A73B4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca78fce58a73b4eb(regime);
                    bencher.iter(|| native_ca78fce58a73b4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA78FCE58A73B4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca78fce58a73b4eb(regime);
                    bencher.iter(|| rust_ca78fce58a73b4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA78FCE58A73B4EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca78fce58a73b4eb(regime);
                    bencher.iter(|| reference_ca78fce58a73b4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E13CD37A707E094A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e13cd37a707e094a(regime);
                    bencher.iter(|| native_e13cd37a707e094a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E13CD37A707E094A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e13cd37a707e094a(regime);
                    bencher.iter(|| rust_e13cd37a707e094a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E13CD37A707E094A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e13cd37a707e094a(regime);
                    bencher.iter(|| reference_e13cd37a707e094a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE5013D913C07E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de5013d913c07e8d(regime);
                    bencher.iter(|| native_de5013d913c07e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE5013D913C07E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de5013d913c07e8d(regime);
                    bencher.iter(|| rust_de5013d913c07e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE5013D913C07E8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de5013d913c07e8d(regime);
                    bencher.iter(|| reference_de5013d913c07e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3835908F89B9C667.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3835908f89b9c667(regime);
                    bencher.iter(|| rust_3835908f89b9c667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3835908F89B9C667.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3835908f89b9c667(regime);
                    bencher.iter(|| reference_3835908f89b9c667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FE36A13318C35E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fe36a13318c35e5(regime);
                    bencher.iter(|| native_0fe36a13318c35e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FE36A13318C35E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fe36a13318c35e5(regime);
                    bencher.iter(|| rust_0fe36a13318c35e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FE36A13318C35E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fe36a13318c35e5(regime);
                    bencher.iter(|| reference_0fe36a13318c35e5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_44C41F249EAA9C09 , REFERENCE_44C41F249EAA9C09 , NATIVE_9BBDFD7753027E6F , RUST_9BBDFD7753027E6F , REFERENCE_9BBDFD7753027E6F , NATIVE_A8851CA289949115 , RUST_A8851CA289949115 , REFERENCE_A8851CA289949115 , NATIVE_5DCC8B26ADE60E65 , RUST_5DCC8B26ADE60E65 , REFERENCE_5DCC8B26ADE60E65 , NATIVE_A5EA32BC4163907A , RUST_A5EA32BC4163907A , REFERENCE_A5EA32BC4163907A , RUST_77656810BFAD8204 , REFERENCE_77656810BFAD8204 , NATIVE_0CD377DB9154FA03 , RUST_0CD377DB9154FA03 , REFERENCE_0CD377DB9154FA03 , NATIVE_9E94DB5D96974035 , RUST_9E94DB5D96974035 , REFERENCE_9E94DB5D96974035 , RUST_50C4308F10CDEFC8 , REFERENCE_50C4308F10CDEFC8 , RUST_1FA0454DF4EAD3AF , REFERENCE_1FA0454DF4EAD3AF , RUST_3B76C1D60DE95BE7 , REFERENCE_3B76C1D60DE95BE7 , RUST_AAB57683BACD3B69 , REFERENCE_AAB57683BACD3B69 , NATIVE_3FC6A688E508D3B0 , RUST_3FC6A688E508D3B0 , REFERENCE_3FC6A688E508D3B0 , NATIVE_5489189F22D0551D , RUST_5489189F22D0551D , REFERENCE_5489189F22D0551D , NATIVE_75891E8AB01F2B71 , RUST_75891E8AB01F2B71 , REFERENCE_75891E8AB01F2B71 , NATIVE_76AC097BE30B973D , RUST_76AC097BE30B973D , REFERENCE_76AC097BE30B973D , RUST_53C19D1DE6B7D469 , REFERENCE_53C19D1DE6B7D469 , RUST_BD512A684677611B , REFERENCE_BD512A684677611B , RUST_FEA628BF94E37B45 , REFERENCE_FEA628BF94E37B45 , NATIVE_35BFA09D0700CAEA , RUST_35BFA09D0700CAEA , REFERENCE_35BFA09D0700CAEA , NATIVE_39FF057CED00A6BA , RUST_39FF057CED00A6BA , REFERENCE_39FF057CED00A6BA , RUST_4F1C5135011F3A00 , REFERENCE_4F1C5135011F3A00 , NATIVE_8B17EC1E527C1BD5 , RUST_8B17EC1E527C1BD5 , REFERENCE_8B17EC1E527C1BD5 , NATIVE_AF62CDF9AB4CCC64 , RUST_AF62CDF9AB4CCC64 , REFERENCE_AF62CDF9AB4CCC64 , NATIVE_D0593BBFD3A9A6AE , RUST_D0593BBFD3A9A6AE , REFERENCE_D0593BBFD3A9A6AE , NATIVE_3FF7BD081878C3E2 , RUST_3FF7BD081878C3E2 , REFERENCE_3FF7BD081878C3E2 , NATIVE_948689D243890E05 , RUST_948689D243890E05 , REFERENCE_948689D243890E05 , NATIVE_CA78FCE58A73B4EB , RUST_CA78FCE58A73B4EB , REFERENCE_CA78FCE58A73B4EB , NATIVE_E13CD37A707E094A , RUST_E13CD37A707E094A , REFERENCE_E13CD37A707E094A , NATIVE_DE5013D913C07E8D , RUST_DE5013D913C07E8D , REFERENCE_DE5013D913C07E8D , RUST_3835908F89B9C667 , REFERENCE_3835908F89B9C667 , NATIVE_0FE36A13318C35E5 , RUST_0FE36A13318C35E5 , REFERENCE_0FE36A13318C35E5] , } , } ,);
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
