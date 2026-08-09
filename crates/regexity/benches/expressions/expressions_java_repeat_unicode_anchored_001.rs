//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_anchored_001";
regexity::regex!(Native0, "^(AES)_([0-9]+)_(.*)$", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(AES)_([0-9]+)_(.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-z][a-z\\d\\+\\-\\.]+", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-z][a-z\\d\\+\\-\\.]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[^<>&\"\\v$%!#?§;*~/\\\\|^=\\[\\]{}()\\p{Cntrl}]+$",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[^<>&\"\\v$%!#?§;*~/\\\\|^=\\[\\]{}()\\p{Cntrl}]+$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\p{IsLatin}|\\p{IsCommon}]+$", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\p{IsLatin}|\\p{IsCommon}]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[\\w+.\\-]{2,}:", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[\\w+.\\-]{2,}:", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\d+\\.\\d+\\.\\d+\\.\\d+$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\d+\\.\\d+\\.\\d+\\.\\d+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[a-fA-F0-9]{8}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{12}\\-(\\d+)\\-(\\d+)\\.hints$",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[a-fA-F0-9]{8}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{12}\\-(\\d+)\\-(\\d+)\\.hints$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\d{10}#\\d+$", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\d{10}#\\d+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^ {2}([^ ].*)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^ {2}([^ ].*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[ \t]*([a-zA-Z]+[0-9]*):[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+).*",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[ \t]*([a-zA-Z]+[0-9]*):[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+).*",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[ \t\u{c}]*[#!].*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[ \t\u{c}]*[#!].*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[ \t]*option dhcp-server-identifier (.*);$",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[ \t]*option dhcp-server-identifier (.*);$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[ \t]*#.*", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[ \t]*#.*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\s*(\\d+)\\s*([A-Za-z]*)\\s*$", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\s*(\\d+)\\s*([A-Za-z]*)\\s*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^.*([0-9a-fA-F]{64}).*$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^.*([0-9a-fA-F]{64}).*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\s*([01]?)([0-7]{3})\\s*$", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\s*([01]?)([0-7]{3})\\s*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[\\s});]*$", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[\\s});]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*[\"']?.*>", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*[\"']?.*>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s*[+]?(0*)([0-7]{3})\\s*$", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*[+]?(0*)([0-7]{3})\\s*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\s*[+]?([01]?)([0-7]{3})\\s*$", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\s*[+]?([01]?)([0-7]{3})\\s*$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*<(\\w+)", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*<(\\w+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^.*while looking for class ([^:]*):.*$",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^.*while looking for class ([^:]*):.*$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^.*</\\w+>", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^.*</\\w+>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\s*#.*$", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*#.*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[+-]?[pP].*$", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[+-]?[pP].*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[-+]?\\d+(?i)d$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[-+]?\\d+(?i)d$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[-+]?\\d+(?i)ms$", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[-+]?\\d+(?i)ms$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^-D(?<key>[\\w+].*?)=(?<value>.*)$",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^-D(?<key>[\\w+].*?)=(?<value>.*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\$\\{vault\\.(.+?)}$", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\$\\{vault\\.(.+?)}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\.([^.\\[]+)(.*)", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\.([^.\\[]+)(.*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^applications/([^/]+)$", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^applications/([^/]+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^v(\\d+)$", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^v(\\d+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9526usize,
        id: "3130e120d135b4c4",
        pattern: "^(AES)_([0-9]+)_(.*)$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/CipherSuiteConverter.java",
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
        index: 11652usize,
        id: "1014e2f158b63872",
        pattern: "^[a-z][a-z\\d\\+\\-\\.]+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jpackage/linux/classes/jdk/jpackage/internal/LinuxPackageBuilder.java",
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
        index: 11367usize,
        id: "7d8af73aed995e5c",
        pattern: "^[^<>&\"\\v$%!#?§;*~/\\\\|^=\\[\\]{}()\\p{Cntrl}]+$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/userprofile/validator/PersonNameProhibitedCharactersValidator.java",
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
        index: 11258usize,
        id: "f1d63b7008397b37",
        pattern: "^[\\p{IsLatin}|\\p{IsCommon}]+$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/validation/Validation.java",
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
        index: 11287usize,
        id: "873995dd405b53ac",
        pattern: "^[\\w+.\\-]{2,}:",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/platform-api/src/com/intellij/ide/BrowserUtil.java",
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
        index: 11981usize,
        id: "7957052bdce3ba81",
        pattern: "^\\d+\\.\\d+\\.\\d+\\.\\d+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-filesystems/flink-hadoop-fs/src/main/java/org/apache/flink/runtime/fs/hdfs/HadoopBlockLocation.java",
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
        index: 11431usize,
        id: "f009864d82bbfe4c",
        pattern: "^[a-fA-F0-9]{8}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{4}\\-[a-fA-F0-9]{12}\\-(\\d+)\\-(\\d+)\\.hints$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/hints/HintsDescriptor.java",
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
        index: 11991usize,
        id: "4ff283bd7ce01840",
        pattern: "^\\d{10}#\\d+$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/ml/job/process/autodetect/state/ModelState.java",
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
        index: 8602usize,
        id: "3058f2ac130ecd94",
        pattern: "^ {2}([^ ].*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 10907usize,
        id: "eaea87ed73d37842",
        pattern: "^[ \t]*([a-zA-Z]+[0-9]*):[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+)[ \t]*([0-9]+).*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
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
        index: 10904usize,
        id: "1e1242ca16422fcc",
        pattern: "^[ \t\u{c}]*[#!].*",
        engine: "Java Pattern",
        url: "https://github.com/apache/ant/blob/c5992c16cd55ced71857a1975c9cbbf6fe362c57/src/main/org/apache/tools/ant/util/LayoutPreservingProperties.java",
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
        index: 10908usize,
        id: "1728df708ec54302",
        pattern: "^[ \t]*option dhcp-server-identifier (.*);$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/locator/CloudstackLocationProvider.java",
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
        index: 10905usize,
        id: "ec6a5b1c8815c747",
        pattern: "^[ \t]*#.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 12098usize,
        id: "649d300b62d000d3",
        pattern: "^\\s*(\\d+)\\s*([A-Za-z]*)\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/sink/RollingFileSystemSink.java",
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
        index: 10380usize,
        id: "83d7a24199cf31be",
        pattern: "^.*([0-9a-fA-F]{64}).*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/apm/src/main/java/org/elasticsearch/telemetry/apm/internal/export/otelsdk/OtelSdkResource.java",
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
        index: 12081usize,
        id: "c45b8531c2c02db2",
        pattern: "^\\s*([01]?)([0-7]{3})\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/RawParser.java",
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
        index: 11276usize,
        id: "6dced9dd6e033623",
        pattern: "^[\\s});]*$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/TrailingCommentCheck.java",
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
        index: 12170usize,
        id: "cf0f4e0a4758115e",
        pattern: "^\\s*[\"']?.*>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/JavadocLinkAsPlainTextInspection.java",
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
        index: 12174usize,
        id: "d8dda4d1405c4ad0",
        pattern: "^\\s*[+]?(0*)([0-7]{3})\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/UmaskParser.java",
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
        index: 12175usize,
        id: "11fd87d46838d7a4",
        pattern: "^\\s*[+]?([01]?)([0-7]{3})\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/ChmodParser.java",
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
        index: 12139usize,
        id: "803b5cf2849db52b",
        pattern: "^\\s*<(\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/util/Util.java",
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
        index: 10400usize,
        id: "8bc092cf0f2b6cdf",
        pattern: "^.*while looking for class ([^:]*):.*$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/ba/ClassNotFoundExceptionParser.java",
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
        index: 10383usize,
        id: "cdcc30c9250a787c",
        pattern: "^.*</\\w+>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/JavadocLinkAsPlainTextInspection.java",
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
        index: 12022usize,
        id: "fb47b9f484e5d6e9",
        pattern: "^\\s*#.*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/security/ShellBasedIdMapping.java",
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
        index: 10975usize,
        id: "997e74d44184f0ba",
        pattern: "^[+-]?[pP].*$",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-context/src/main/java/org/springframework/format/datetime/standard/DurationFormatterUtils.java",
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
        index: 10992usize,
        id: "f8e05b3f52942260",
        pattern: "^[-+]?\\d+(?i)d$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/DurationConverter.java",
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
        index: 10993usize,
        id: "3d61b1992fec1ce0",
        pattern: "^[-+]?\\d+(?i)ms$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/DurationConverter.java",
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
        index: 10351usize,
        id: "6a2f2091a06ab14e",
        pattern: "^-D(?<key>[\\w+].*?)=(?<value>.*)$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/distribution/tools/server-cli/src/main/java/org/elasticsearch/server/cli/JvmErgonomics.java",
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
        index: 11706usize,
        id: "99c5d06ac82f2f84",
        pattern: "^\\$\\{vault\\.(.+?)}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi-private/src/main/java/org/keycloak/models/utils/StripSecretsUtils.java",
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
        index: 11777usize,
        id: "d4ec7c92e886e7b9",
        pattern: "^\\.([^.\\[]+)(.*)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/inference/src/main/java/org/elasticsearch/xpack/inference/common/MapPathExtractor.java",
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
        index: 12380usize,
        id: "0f6e2d13af3c3394",
        pattern: "^applications/([^/]+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime-web/src/main/java/org/apache/flink/runtime/webmonitor/history/AbstractHistoryServerHandler.java",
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
        index: 12911usize,
        id: "35d12ce9e5171031",
        pattern: "^v(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/quarkus/runtime/src/main/java/org/keycloak/quarkus/runtime/configuration/mappers/FeaturePropertyMappers.java",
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
    fn setup_native_3130e120d135b4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3130E120D135B4C4,
        GROUP_NAME,
        "count_java_aes_0_9_3130e120d135b4c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3130e120d135b4c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3130e120d135b4c4)]
    fn native_3130e120d135b4c4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3130e120d135b4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3130e120d135b4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3130E120D135B4C4,
        GROUP_NAME,
        "count_rust_aes_0_9_3130e120d135b4c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3130e120d135b4c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3130e120d135b4c4)]
    fn rust_3130e120d135b4c4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3130e120d135b4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3130e120d135b4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3130E120D135B4C4,
        GROUP_NAME,
        "count_rust_aes_0_9_3130e120d135b4c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3130e120d135b4c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3130e120d135b4c4)]
    fn reference_3130e120d135b4c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3130e120d135b4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1014e2f158b63872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1014E2F158B63872,
        GROUP_NAME,
        "count_java_a_z_a_z_1014e2f158b63872"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1014e2f158b63872)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1014e2f158b63872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1014e2f158b63872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1014e2f158b63872)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1014e2f158b63872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1014e2f158b63872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1014e2f158b63872)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1014e2f158b63872)]
    #[bench::space_run(args = (8usize), setup = setup_native_1014e2f158b63872)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1014e2f158b63872)]
    #[bench::alternating(args = (10usize), setup = setup_native_1014e2f158b63872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1014e2f158b63872)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1014e2f158b63872)]
    fn native_1014e2f158b63872(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1014e2f158b63872"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1014e2f158b63872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1014E2F158B63872,
        GROUP_NAME,
        "count_rust_a_z_a_z_1014e2f158b63872"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1014e2f158b63872)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1014e2f158b63872)]
    fn rust_1014e2f158b63872(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1014e2f158b63872"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1014e2f158b63872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1014E2F158B63872,
        GROUP_NAME,
        "count_rust_a_z_a_z_1014e2f158b63872"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1014e2f158b63872)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1014e2f158b63872)]
    fn reference_1014e2f158b63872(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1014e2f158b63872"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d8af73aed995e5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D8AF73AED995E5C,
        GROUP_NAME,
        "count_java_v_p_cntrl_7d8af73aed995e5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d8af73aed995e5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d8af73aed995e5c)]
    fn native_7d8af73aed995e5c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d8af73aed995e5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d8af73aed995e5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D8AF73AED995E5C,
        GROUP_NAME,
        "count_rust_v_p_cntrl_7d8af73aed995e5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d8af73aed995e5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d8af73aed995e5c)]
    fn rust_7d8af73aed995e5c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d8af73aed995e5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d8af73aed995e5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D8AF73AED995E5C,
        GROUP_NAME,
        "count_rust_v_p_cntrl_7d8af73aed995e5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d8af73aed995e5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d8af73aed995e5c)]
    fn reference_7d8af73aed995e5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d8af73aed995e5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1d63b7008397b37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1D63B7008397B37,
        GROUP_NAME,
        "count_java_p_islatin_p_iscommon_f1d63b7008397b37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1d63b7008397b37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1d63b7008397b37)]
    fn native_f1d63b7008397b37(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1d63b7008397b37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1d63b7008397b37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1D63B7008397B37,
        GROUP_NAME,
        "count_rust_p_islatin_p_iscommon_f1d63b7008397b37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1d63b7008397b37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1d63b7008397b37)]
    fn rust_f1d63b7008397b37(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1d63b7008397b37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1d63b7008397b37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1D63B7008397B37,
        GROUP_NAME,
        "count_rust_p_islatin_p_iscommon_f1d63b7008397b37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1d63b7008397b37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1d63b7008397b37)]
    fn reference_f1d63b7008397b37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1d63b7008397b37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_873995dd405b53ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_873995DD405B53AC, GROUP_NAME, "count_java_w_2_873995dd405b53ac")]
    #[bench::empty(args = (0usize), setup = setup_native_873995dd405b53ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_873995dd405b53ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_873995dd405b53ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_873995dd405b53ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_873995dd405b53ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_873995dd405b53ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_873995dd405b53ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_873995dd405b53ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_873995dd405b53ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_873995dd405b53ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_873995dd405b53ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_873995dd405b53ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_873995dd405b53ac)]
    fn native_873995dd405b53ac(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_873995dd405b53ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_873995dd405b53ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_873995DD405B53AC, GROUP_NAME, "count_rust_w_2_873995dd405b53ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_873995dd405b53ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_873995dd405b53ac)]
    fn rust_873995dd405b53ac(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_873995dd405b53ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_873995dd405b53ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_873995DD405B53AC,
        GROUP_NAME,
        "count_rust_w_2_873995dd405b53ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_873995dd405b53ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_873995dd405b53ac)]
    fn reference_873995dd405b53ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_873995dd405b53ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7957052bdce3ba81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7957052BDCE3BA81,
        GROUP_NAME,
        "count_java_d_d_d_d_7957052bdce3ba81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::space_run(args = (8usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::alternating(args = (10usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7957052bdce3ba81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7957052bdce3ba81)]
    fn native_7957052bdce3ba81(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7957052bdce3ba81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7957052bdce3ba81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7957052BDCE3BA81,
        GROUP_NAME,
        "count_rust_d_d_d_d_7957052bdce3ba81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7957052bdce3ba81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7957052bdce3ba81)]
    fn rust_7957052bdce3ba81(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7957052bdce3ba81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7957052bdce3ba81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7957052BDCE3BA81,
        GROUP_NAME,
        "count_rust_d_d_d_d_7957052bdce3ba81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7957052bdce3ba81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7957052bdce3ba81)]
    fn reference_7957052bdce3ba81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7957052bdce3ba81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f009864d82bbfe4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F009864D82BBFE4C,
        GROUP_NAME,
        "count_java_a_fa_f0_9_f009864d82bbfe4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f009864d82bbfe4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f009864d82bbfe4c)]
    fn native_f009864d82bbfe4c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f009864d82bbfe4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f009864d82bbfe4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F009864D82BBFE4C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_f009864d82bbfe4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f009864d82bbfe4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f009864d82bbfe4c)]
    fn rust_f009864d82bbfe4c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f009864d82bbfe4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f009864d82bbfe4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F009864D82BBFE4C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_f009864d82bbfe4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f009864d82bbfe4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f009864d82bbfe4c)]
    fn reference_f009864d82bbfe4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f009864d82bbfe4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ff283bd7ce01840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FF283BD7CE01840,
        GROUP_NAME,
        "count_java_d_10_d_4ff283bd7ce01840"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ff283bd7ce01840)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ff283bd7ce01840)]
    fn native_4ff283bd7ce01840(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ff283bd7ce01840"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ff283bd7ce01840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FF283BD7CE01840,
        GROUP_NAME,
        "count_rust_d_10_d_4ff283bd7ce01840"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ff283bd7ce01840)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ff283bd7ce01840)]
    fn rust_4ff283bd7ce01840(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ff283bd7ce01840"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ff283bd7ce01840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FF283BD7CE01840,
        GROUP_NAME,
        "count_rust_d_10_d_4ff283bd7ce01840"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ff283bd7ce01840)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ff283bd7ce01840)]
    fn reference_4ff283bd7ce01840(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ff283bd7ce01840"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3058f2ac130ecd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3058F2AC130ECD94, GROUP_NAME, "count_java_2_3058f2ac130ecd94")]
    #[bench::empty(args = (0usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::space_run(args = (8usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::alternating(args = (10usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3058f2ac130ecd94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3058f2ac130ecd94)]
    fn native_3058f2ac130ecd94(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3058f2ac130ecd94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3058f2ac130ecd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3058F2AC130ECD94, GROUP_NAME, "count_rust_2_3058f2ac130ecd94")]
    #[bench::empty(args = (0usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3058f2ac130ecd94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3058f2ac130ecd94)]
    fn rust_3058f2ac130ecd94(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3058f2ac130ecd94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3058f2ac130ecd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3058F2AC130ECD94,
        GROUP_NAME,
        "count_rust_2_3058f2ac130ecd94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3058f2ac130ecd94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3058f2ac130ecd94)]
    fn reference_3058f2ac130ecd94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3058f2ac130ecd94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaea87ed73d37842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAEA87ED73D37842,
        GROUP_NAME,
        "count_java_a_za_z_0_eaea87ed73d37842"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaea87ed73d37842)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaea87ed73d37842)]
    fn native_eaea87ed73d37842(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaea87ed73d37842"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaea87ed73d37842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAEA87ED73D37842,
        GROUP_NAME,
        "count_rust_a_za_z_0_eaea87ed73d37842"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaea87ed73d37842)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaea87ed73d37842)]
    fn rust_eaea87ed73d37842(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaea87ed73d37842"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaea87ed73d37842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAEA87ED73D37842,
        GROUP_NAME,
        "count_rust_a_za_z_0_eaea87ed73d37842"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaea87ed73d37842)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaea87ed73d37842)]
    fn reference_eaea87ed73d37842(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaea87ed73d37842"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e1242ca16422fcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E1242CA16422FCC,
        GROUP_NAME,
        "count_java_pattern_1e1242ca16422fcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e1242ca16422fcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e1242ca16422fcc)]
    fn native_1e1242ca16422fcc(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e1242ca16422fcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1242ca16422fcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E1242CA16422FCC,
        GROUP_NAME,
        "count_rust_pattern_1e1242ca16422fcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1242ca16422fcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1242ca16422fcc)]
    fn rust_1e1242ca16422fcc(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1242ca16422fcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1242ca16422fcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1242CA16422FCC,
        GROUP_NAME,
        "count_rust_pattern_1e1242ca16422fcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1242ca16422fcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1242ca16422fcc)]
    fn reference_1e1242ca16422fcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1242ca16422fcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1728df708ec54302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1728DF708EC54302,
        GROUP_NAME,
        "count_java_option_dhcp_server_identifie_1728df708ec54302"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1728df708ec54302)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1728df708ec54302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1728df708ec54302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1728df708ec54302)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1728df708ec54302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1728df708ec54302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1728df708ec54302)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1728df708ec54302)]
    #[bench::space_run(args = (8usize), setup = setup_native_1728df708ec54302)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1728df708ec54302)]
    #[bench::alternating(args = (10usize), setup = setup_native_1728df708ec54302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1728df708ec54302)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1728df708ec54302)]
    fn native_1728df708ec54302(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1728df708ec54302"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1728df708ec54302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1728DF708EC54302,
        GROUP_NAME,
        "count_rust_option_dhcp_server_identifie_1728df708ec54302"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1728df708ec54302)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1728df708ec54302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1728df708ec54302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1728df708ec54302)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1728df708ec54302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1728df708ec54302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1728df708ec54302)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1728df708ec54302)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1728df708ec54302)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1728df708ec54302)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1728df708ec54302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1728df708ec54302)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1728df708ec54302)]
    fn rust_1728df708ec54302(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1728df708ec54302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1728df708ec54302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1728DF708EC54302,
        GROUP_NAME,
        "count_rust_option_dhcp_server_identifie_1728df708ec54302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1728df708ec54302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1728df708ec54302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1728df708ec54302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1728df708ec54302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1728df708ec54302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1728df708ec54302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1728df708ec54302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1728df708ec54302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1728df708ec54302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1728df708ec54302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1728df708ec54302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1728df708ec54302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1728df708ec54302)]
    fn reference_1728df708ec54302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1728df708ec54302"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec6a5b1c8815c747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC6A5B1C8815C747,
        GROUP_NAME,
        "count_java_pattern_ec6a5b1c8815c747"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec6a5b1c8815c747)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec6a5b1c8815c747)]
    fn native_ec6a5b1c8815c747(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec6a5b1c8815c747"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec6a5b1c8815c747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC6A5B1C8815C747,
        GROUP_NAME,
        "count_rust_pattern_ec6a5b1c8815c747"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec6a5b1c8815c747)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec6a5b1c8815c747)]
    fn rust_ec6a5b1c8815c747(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec6a5b1c8815c747"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec6a5b1c8815c747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC6A5B1C8815C747,
        GROUP_NAME,
        "count_rust_pattern_ec6a5b1c8815c747"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec6a5b1c8815c747)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec6a5b1c8815c747)]
    fn reference_ec6a5b1c8815c747(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec6a5b1c8815c747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_649d300b62d000d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_649D300B62D000D3,
        GROUP_NAME,
        "count_java_s_d_s_a_649d300b62d000d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_649d300b62d000d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_649d300b62d000d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_649d300b62d000d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_649d300b62d000d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_649d300b62d000d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_649d300b62d000d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_649d300b62d000d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_649d300b62d000d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_649d300b62d000d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_649d300b62d000d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_649d300b62d000d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_649d300b62d000d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_649d300b62d000d3)]
    fn native_649d300b62d000d3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_649d300b62d000d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_649d300b62d000d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_649D300B62D000D3,
        GROUP_NAME,
        "count_rust_s_d_s_a_649d300b62d000d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_649d300b62d000d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_649d300b62d000d3)]
    fn rust_649d300b62d000d3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_649d300b62d000d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_649d300b62d000d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_649D300B62D000D3,
        GROUP_NAME,
        "count_rust_s_d_s_a_649d300b62d000d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_649d300b62d000d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_649d300b62d000d3)]
    fn reference_649d300b62d000d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_649d300b62d000d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83d7a24199cf31be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83D7A24199CF31BE,
        GROUP_NAME,
        "count_java_0_9a_fa_f_83d7a24199cf31be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::space_run(args = (8usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::alternating(args = (10usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83d7a24199cf31be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83d7a24199cf31be)]
    fn native_83d7a24199cf31be(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83d7a24199cf31be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83d7a24199cf31be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83D7A24199CF31BE,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_83d7a24199cf31be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83d7a24199cf31be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83d7a24199cf31be)]
    fn rust_83d7a24199cf31be(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83d7a24199cf31be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83d7a24199cf31be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83D7A24199CF31BE,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_83d7a24199cf31be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83d7a24199cf31be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83d7a24199cf31be)]
    fn reference_83d7a24199cf31be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83d7a24199cf31be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c45b8531c2c02db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C45B8531C2C02DB2,
        GROUP_NAME,
        "count_java_s_01_0_7_c45b8531c2c02db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c45b8531c2c02db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c45b8531c2c02db2)]
    fn native_c45b8531c2c02db2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c45b8531c2c02db2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c45b8531c2c02db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C45B8531C2C02DB2,
        GROUP_NAME,
        "count_rust_s_01_0_7_c45b8531c2c02db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c45b8531c2c02db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c45b8531c2c02db2)]
    fn rust_c45b8531c2c02db2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c45b8531c2c02db2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c45b8531c2c02db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C45B8531C2C02DB2,
        GROUP_NAME,
        "count_rust_s_01_0_7_c45b8531c2c02db2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c45b8531c2c02db2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c45b8531c2c02db2)]
    fn reference_c45b8531c2c02db2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c45b8531c2c02db2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dced9dd6e033623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6DCED9DD6E033623, GROUP_NAME, "count_java_s_6dced9dd6e033623")]
    #[bench::empty(args = (0usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dced9dd6e033623)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dced9dd6e033623)]
    fn native_6dced9dd6e033623(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dced9dd6e033623"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dced9dd6e033623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6DCED9DD6E033623, GROUP_NAME, "count_rust_s_6dced9dd6e033623")]
    #[bench::empty(args = (0usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dced9dd6e033623)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dced9dd6e033623)]
    fn rust_6dced9dd6e033623(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dced9dd6e033623"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dced9dd6e033623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DCED9DD6E033623,
        GROUP_NAME,
        "count_rust_s_6dced9dd6e033623"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dced9dd6e033623)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dced9dd6e033623)]
    fn reference_6dced9dd6e033623(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dced9dd6e033623"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf0f4e0a4758115e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CF0F4E0A4758115E, GROUP_NAME, "count_java_s_cf0f4e0a4758115e")]
    #[bench::empty(args = (0usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf0f4e0a4758115e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf0f4e0a4758115e)]
    fn native_cf0f4e0a4758115e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf0f4e0a4758115e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf0f4e0a4758115e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF0F4E0A4758115E, GROUP_NAME, "count_rust_s_cf0f4e0a4758115e")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf0f4e0a4758115e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf0f4e0a4758115e)]
    fn rust_cf0f4e0a4758115e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf0f4e0a4758115e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf0f4e0a4758115e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF0F4E0A4758115E,
        GROUP_NAME,
        "count_rust_s_cf0f4e0a4758115e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf0f4e0a4758115e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf0f4e0a4758115e)]
    fn reference_cf0f4e0a4758115e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf0f4e0a4758115e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8dda4d1405c4ad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8DDA4D1405C4AD0,
        GROUP_NAME,
        "count_java_s_0_0_7_d8dda4d1405c4ad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8dda4d1405c4ad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8dda4d1405c4ad0)]
    fn native_d8dda4d1405c4ad0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8dda4d1405c4ad0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8dda4d1405c4ad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8DDA4D1405C4AD0,
        GROUP_NAME,
        "count_rust_s_0_0_7_d8dda4d1405c4ad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8dda4d1405c4ad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8dda4d1405c4ad0)]
    fn rust_d8dda4d1405c4ad0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8dda4d1405c4ad0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8dda4d1405c4ad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8DDA4D1405C4AD0,
        GROUP_NAME,
        "count_rust_s_0_0_7_d8dda4d1405c4ad0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8dda4d1405c4ad0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8dda4d1405c4ad0)]
    fn reference_d8dda4d1405c4ad0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8dda4d1405c4ad0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11fd87d46838d7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11FD87D46838D7A4,
        GROUP_NAME,
        "count_java_s_01_0_7_11fd87d46838d7a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11fd87d46838d7a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11fd87d46838d7a4)]
    fn native_11fd87d46838d7a4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11fd87d46838d7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11fd87d46838d7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11FD87D46838D7A4,
        GROUP_NAME,
        "count_rust_s_01_0_7_11fd87d46838d7a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11fd87d46838d7a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11fd87d46838d7a4)]
    fn rust_11fd87d46838d7a4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11fd87d46838d7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11fd87d46838d7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11FD87D46838D7A4,
        GROUP_NAME,
        "count_rust_s_01_0_7_11fd87d46838d7a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11fd87d46838d7a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11fd87d46838d7a4)]
    fn reference_11fd87d46838d7a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11fd87d46838d7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_803b5cf2849db52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_803B5CF2849DB52B, GROUP_NAME, "count_java_s_w_803b5cf2849db52b")]
    #[bench::empty(args = (0usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::space_run(args = (8usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::alternating(args = (10usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_803b5cf2849db52b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_803b5cf2849db52b)]
    fn native_803b5cf2849db52b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_803b5cf2849db52b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_803b5cf2849db52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_803B5CF2849DB52B, GROUP_NAME, "count_rust_s_w_803b5cf2849db52b")]
    #[bench::empty(args = (0usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_803b5cf2849db52b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_803b5cf2849db52b)]
    fn rust_803b5cf2849db52b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_803b5cf2849db52b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_803b5cf2849db52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_803B5CF2849DB52B,
        GROUP_NAME,
        "count_rust_s_w_803b5cf2849db52b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_803b5cf2849db52b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_803b5cf2849db52b)]
    fn reference_803b5cf2849db52b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_803b5cf2849db52b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bc092cf0f2b6cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BC092CF0F2B6CDF,
        GROUP_NAME,
        "count_java_while_looking_for_class_8bc092cf0f2b6cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bc092cf0f2b6cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bc092cf0f2b6cdf)]
    fn native_8bc092cf0f2b6cdf(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bc092cf0f2b6cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bc092cf0f2b6cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BC092CF0F2B6CDF,
        GROUP_NAME,
        "count_rust_while_looking_for_class_8bc092cf0f2b6cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bc092cf0f2b6cdf)]
    fn rust_8bc092cf0f2b6cdf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bc092cf0f2b6cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bc092cf0f2b6cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BC092CF0F2B6CDF,
        GROUP_NAME,
        "count_rust_while_looking_for_class_8bc092cf0f2b6cdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bc092cf0f2b6cdf)]
    fn reference_8bc092cf0f2b6cdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bc092cf0f2b6cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdcc30c9250a787c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CDCC30C9250A787C, GROUP_NAME, "count_java_w_cdcc30c9250a787c")]
    #[bench::empty(args = (0usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdcc30c9250a787c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdcc30c9250a787c)]
    fn native_cdcc30c9250a787c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdcc30c9250a787c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdcc30c9250a787c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CDCC30C9250A787C, GROUP_NAME, "count_rust_w_cdcc30c9250a787c")]
    #[bench::empty(args = (0usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdcc30c9250a787c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdcc30c9250a787c)]
    fn rust_cdcc30c9250a787c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdcc30c9250a787c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdcc30c9250a787c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDCC30C9250A787C,
        GROUP_NAME,
        "count_rust_w_cdcc30c9250a787c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdcc30c9250a787c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdcc30c9250a787c)]
    fn reference_cdcc30c9250a787c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdcc30c9250a787c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb47b9f484e5d6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FB47B9F484E5D6E9, GROUP_NAME, "count_java_s_fb47b9f484e5d6e9")]
    #[bench::empty(args = (0usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb47b9f484e5d6e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb47b9f484e5d6e9)]
    fn native_fb47b9f484e5d6e9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb47b9f484e5d6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb47b9f484e5d6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FB47B9F484E5D6E9, GROUP_NAME, "count_rust_s_fb47b9f484e5d6e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb47b9f484e5d6e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb47b9f484e5d6e9)]
    fn rust_fb47b9f484e5d6e9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb47b9f484e5d6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb47b9f484e5d6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB47B9F484E5D6E9,
        GROUP_NAME,
        "count_rust_s_fb47b9f484e5d6e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb47b9f484e5d6e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb47b9f484e5d6e9)]
    fn reference_fb47b9f484e5d6e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb47b9f484e5d6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_997e74d44184f0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_997E74D44184F0BA, GROUP_NAME, "count_java_pp_997e74d44184f0ba")]
    #[bench::empty(args = (0usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_997e74d44184f0ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_997e74d44184f0ba)]
    fn native_997e74d44184f0ba(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_997e74d44184f0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_997e74d44184f0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_997E74D44184F0BA, GROUP_NAME, "count_rust_pp_997e74d44184f0ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_997e74d44184f0ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_997e74d44184f0ba)]
    fn rust_997e74d44184f0ba(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_997e74d44184f0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_997e74d44184f0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_997E74D44184F0BA,
        GROUP_NAME,
        "count_rust_pp_997e74d44184f0ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_997e74d44184f0ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_997e74d44184f0ba)]
    fn reference_997e74d44184f0ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_997e74d44184f0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8e05b3f52942260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8E05B3F52942260,
        GROUP_NAME,
        "count_java_d_i_d_f8e05b3f52942260"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8e05b3f52942260)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8e05b3f52942260)]
    fn native_f8e05b3f52942260(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8e05b3f52942260"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8e05b3f52942260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F8E05B3F52942260, GROUP_NAME, "count_rust_d_i_d_f8e05b3f52942260")]
    #[bench::empty(args = (0usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8e05b3f52942260)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8e05b3f52942260)]
    fn rust_f8e05b3f52942260(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8e05b3f52942260"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8e05b3f52942260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8E05B3F52942260,
        GROUP_NAME,
        "count_rust_d_i_d_f8e05b3f52942260"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8e05b3f52942260)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8e05b3f52942260)]
    fn reference_f8e05b3f52942260(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8e05b3f52942260"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d61b1992fec1ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D61B1992FEC1CE0,
        GROUP_NAME,
        "count_java_d_i_ms_3d61b1992fec1ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d61b1992fec1ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d61b1992fec1ce0)]
    fn native_3d61b1992fec1ce0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d61b1992fec1ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d61b1992fec1ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D61B1992FEC1CE0,
        GROUP_NAME,
        "count_rust_d_i_ms_3d61b1992fec1ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d61b1992fec1ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d61b1992fec1ce0)]
    fn rust_3d61b1992fec1ce0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d61b1992fec1ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d61b1992fec1ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D61B1992FEC1CE0,
        GROUP_NAME,
        "count_rust_d_i_ms_3d61b1992fec1ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d61b1992fec1ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d61b1992fec1ce0)]
    fn reference_3d61b1992fec1ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d61b1992fec1ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a2f2091a06ab14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A2F2091A06AB14E,
        GROUP_NAME,
        "count_java_d_key_w_value_6a2f2091a06ab14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a2f2091a06ab14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a2f2091a06ab14e)]
    fn native_6a2f2091a06ab14e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a2f2091a06ab14e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a2f2091a06ab14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A2F2091A06AB14E,
        GROUP_NAME,
        "count_rust_d_key_w_value_6a2f2091a06ab14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a2f2091a06ab14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a2f2091a06ab14e)]
    fn rust_6a2f2091a06ab14e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a2f2091a06ab14e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a2f2091a06ab14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A2F2091A06AB14E,
        GROUP_NAME,
        "count_rust_d_key_w_value_6a2f2091a06ab14e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a2f2091a06ab14e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a2f2091a06ab14e)]
    fn reference_6a2f2091a06ab14e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a2f2091a06ab14e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99c5d06ac82f2f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99C5D06AC82F2F84,
        GROUP_NAME,
        "count_java_vault_99c5d06ac82f2f84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::space_run(args = (8usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::alternating(args = (10usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99c5d06ac82f2f84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99c5d06ac82f2f84)]
    fn native_99c5d06ac82f2f84(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99c5d06ac82f2f84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99c5d06ac82f2f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99C5D06AC82F2F84, GROUP_NAME, "count_rust_vault_99c5d06ac82f2f84")]
    #[bench::empty(args = (0usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99c5d06ac82f2f84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99c5d06ac82f2f84)]
    fn rust_99c5d06ac82f2f84(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99c5d06ac82f2f84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99c5d06ac82f2f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99C5D06AC82F2F84,
        GROUP_NAME,
        "count_rust_vault_99c5d06ac82f2f84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99c5d06ac82f2f84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99c5d06ac82f2f84)]
    fn reference_99c5d06ac82f2f84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99c5d06ac82f2f84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4ec7c92e886e7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4EC7C92E886E7B9,
        GROUP_NAME,
        "count_java_pattern_d4ec7c92e886e7b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4ec7c92e886e7b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4ec7c92e886e7b9)]
    fn native_d4ec7c92e886e7b9(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4ec7c92e886e7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4ec7c92e886e7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4EC7C92E886E7B9,
        GROUP_NAME,
        "count_rust_pattern_d4ec7c92e886e7b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4ec7c92e886e7b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4ec7c92e886e7b9)]
    fn rust_d4ec7c92e886e7b9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4ec7c92e886e7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4ec7c92e886e7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4EC7C92E886E7B9,
        GROUP_NAME,
        "count_rust_pattern_d4ec7c92e886e7b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4ec7c92e886e7b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4ec7c92e886e7b9)]
    fn reference_d4ec7c92e886e7b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4ec7c92e886e7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f6e2d13af3c3394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F6E2D13AF3C3394,
        GROUP_NAME,
        "count_java_applications_0f6e2d13af3c3394"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f6e2d13af3c3394)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f6e2d13af3c3394)]
    fn native_0f6e2d13af3c3394(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f6e2d13af3c3394"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f6e2d13af3c3394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F6E2D13AF3C3394,
        GROUP_NAME,
        "count_rust_applications_0f6e2d13af3c3394"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f6e2d13af3c3394)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f6e2d13af3c3394)]
    fn rust_0f6e2d13af3c3394(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f6e2d13af3c3394"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f6e2d13af3c3394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F6E2D13AF3C3394,
        GROUP_NAME,
        "count_rust_applications_0f6e2d13af3c3394"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f6e2d13af3c3394)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f6e2d13af3c3394)]
    fn reference_0f6e2d13af3c3394(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f6e2d13af3c3394"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35d12ce9e5171031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_35D12CE9E5171031, GROUP_NAME, "count_java_v_d_35d12ce9e5171031")]
    #[bench::empty(args = (0usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::space_run(args = (8usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::alternating(args = (10usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35d12ce9e5171031)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35d12ce9e5171031)]
    fn native_35d12ce9e5171031(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35d12ce9e5171031"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35d12ce9e5171031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_35D12CE9E5171031, GROUP_NAME, "count_rust_v_d_35d12ce9e5171031")]
    #[bench::empty(args = (0usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35d12ce9e5171031)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35d12ce9e5171031)]
    fn rust_35d12ce9e5171031(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35d12ce9e5171031"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35d12ce9e5171031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35D12CE9E5171031,
        GROUP_NAME,
        "count_rust_v_d_35d12ce9e5171031"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35d12ce9e5171031)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35d12ce9e5171031)]
    fn reference_35d12ce9e5171031(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35d12ce9e5171031"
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
                criterion::BenchmarkId::new(NATIVE_3130E120D135B4C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3130e120d135b4c4(regime);
                    bencher.iter(|| native_3130e120d135b4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3130E120D135B4C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3130e120d135b4c4(regime);
                    bencher.iter(|| rust_3130e120d135b4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3130E120D135B4C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3130e120d135b4c4(regime);
                    bencher.iter(|| reference_3130e120d135b4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1014E2F158B63872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1014e2f158b63872(regime);
                    bencher.iter(|| native_1014e2f158b63872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1014E2F158B63872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1014e2f158b63872(regime);
                    bencher.iter(|| rust_1014e2f158b63872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1014E2F158B63872.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1014e2f158b63872(regime);
                    bencher.iter(|| reference_1014e2f158b63872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D8AF73AED995E5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d8af73aed995e5c(regime);
                    bencher.iter(|| native_7d8af73aed995e5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D8AF73AED995E5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d8af73aed995e5c(regime);
                    bencher.iter(|| rust_7d8af73aed995e5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D8AF73AED995E5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d8af73aed995e5c(regime);
                    bencher.iter(|| reference_7d8af73aed995e5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1D63B7008397B37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1d63b7008397b37(regime);
                    bencher.iter(|| native_f1d63b7008397b37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1D63B7008397B37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1d63b7008397b37(regime);
                    bencher.iter(|| rust_f1d63b7008397b37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1D63B7008397B37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1d63b7008397b37(regime);
                    bencher.iter(|| reference_f1d63b7008397b37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_873995DD405B53AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_873995dd405b53ac(regime);
                    bencher.iter(|| native_873995dd405b53ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_873995DD405B53AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_873995dd405b53ac(regime);
                    bencher.iter(|| rust_873995dd405b53ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_873995DD405B53AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_873995dd405b53ac(regime);
                    bencher.iter(|| reference_873995dd405b53ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7957052BDCE3BA81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7957052bdce3ba81(regime);
                    bencher.iter(|| native_7957052bdce3ba81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7957052BDCE3BA81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7957052bdce3ba81(regime);
                    bencher.iter(|| rust_7957052bdce3ba81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7957052BDCE3BA81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7957052bdce3ba81(regime);
                    bencher.iter(|| reference_7957052bdce3ba81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F009864D82BBFE4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f009864d82bbfe4c(regime);
                    bencher.iter(|| native_f009864d82bbfe4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F009864D82BBFE4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f009864d82bbfe4c(regime);
                    bencher.iter(|| rust_f009864d82bbfe4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F009864D82BBFE4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f009864d82bbfe4c(regime);
                    bencher.iter(|| reference_f009864d82bbfe4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FF283BD7CE01840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ff283bd7ce01840(regime);
                    bencher.iter(|| native_4ff283bd7ce01840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FF283BD7CE01840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ff283bd7ce01840(regime);
                    bencher.iter(|| rust_4ff283bd7ce01840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FF283BD7CE01840.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ff283bd7ce01840(regime);
                    bencher.iter(|| reference_4ff283bd7ce01840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3058F2AC130ECD94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3058f2ac130ecd94(regime);
                    bencher.iter(|| native_3058f2ac130ecd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3058F2AC130ECD94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3058f2ac130ecd94(regime);
                    bencher.iter(|| rust_3058f2ac130ecd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3058F2AC130ECD94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3058f2ac130ecd94(regime);
                    bencher.iter(|| reference_3058f2ac130ecd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAEA87ED73D37842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaea87ed73d37842(regime);
                    bencher.iter(|| native_eaea87ed73d37842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAEA87ED73D37842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaea87ed73d37842(regime);
                    bencher.iter(|| rust_eaea87ed73d37842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAEA87ED73D37842.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaea87ed73d37842(regime);
                    bencher.iter(|| reference_eaea87ed73d37842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E1242CA16422FCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e1242ca16422fcc(regime);
                    bencher.iter(|| native_1e1242ca16422fcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1242CA16422FCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1242ca16422fcc(regime);
                    bencher.iter(|| rust_1e1242ca16422fcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1242CA16422FCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1242ca16422fcc(regime);
                    bencher.iter(|| reference_1e1242ca16422fcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1728DF708EC54302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1728df708ec54302(regime);
                    bencher.iter(|| native_1728df708ec54302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1728DF708EC54302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1728df708ec54302(regime);
                    bencher.iter(|| rust_1728df708ec54302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1728DF708EC54302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1728df708ec54302(regime);
                    bencher.iter(|| reference_1728df708ec54302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC6A5B1C8815C747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec6a5b1c8815c747(regime);
                    bencher.iter(|| native_ec6a5b1c8815c747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC6A5B1C8815C747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec6a5b1c8815c747(regime);
                    bencher.iter(|| rust_ec6a5b1c8815c747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC6A5B1C8815C747.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec6a5b1c8815c747(regime);
                    bencher.iter(|| reference_ec6a5b1c8815c747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_649D300B62D000D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_649d300b62d000d3(regime);
                    bencher.iter(|| native_649d300b62d000d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_649D300B62D000D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_649d300b62d000d3(regime);
                    bencher.iter(|| rust_649d300b62d000d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_649D300B62D000D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_649d300b62d000d3(regime);
                    bencher.iter(|| reference_649d300b62d000d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83D7A24199CF31BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83d7a24199cf31be(regime);
                    bencher.iter(|| native_83d7a24199cf31be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83D7A24199CF31BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83d7a24199cf31be(regime);
                    bencher.iter(|| rust_83d7a24199cf31be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83D7A24199CF31BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83d7a24199cf31be(regime);
                    bencher.iter(|| reference_83d7a24199cf31be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C45B8531C2C02DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c45b8531c2c02db2(regime);
                    bencher.iter(|| native_c45b8531c2c02db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C45B8531C2C02DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c45b8531c2c02db2(regime);
                    bencher.iter(|| rust_c45b8531c2c02db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C45B8531C2C02DB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c45b8531c2c02db2(regime);
                    bencher.iter(|| reference_c45b8531c2c02db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DCED9DD6E033623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dced9dd6e033623(regime);
                    bencher.iter(|| native_6dced9dd6e033623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DCED9DD6E033623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dced9dd6e033623(regime);
                    bencher.iter(|| rust_6dced9dd6e033623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DCED9DD6E033623.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dced9dd6e033623(regime);
                    bencher.iter(|| reference_6dced9dd6e033623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF0F4E0A4758115E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf0f4e0a4758115e(regime);
                    bencher.iter(|| native_cf0f4e0a4758115e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF0F4E0A4758115E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf0f4e0a4758115e(regime);
                    bencher.iter(|| rust_cf0f4e0a4758115e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF0F4E0A4758115E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf0f4e0a4758115e(regime);
                    bencher.iter(|| reference_cf0f4e0a4758115e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8DDA4D1405C4AD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8dda4d1405c4ad0(regime);
                    bencher.iter(|| native_d8dda4d1405c4ad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8DDA4D1405C4AD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8dda4d1405c4ad0(regime);
                    bencher.iter(|| rust_d8dda4d1405c4ad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8DDA4D1405C4AD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8dda4d1405c4ad0(regime);
                    bencher.iter(|| reference_d8dda4d1405c4ad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11FD87D46838D7A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11fd87d46838d7a4(regime);
                    bencher.iter(|| native_11fd87d46838d7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11FD87D46838D7A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11fd87d46838d7a4(regime);
                    bencher.iter(|| rust_11fd87d46838d7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11FD87D46838D7A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11fd87d46838d7a4(regime);
                    bencher.iter(|| reference_11fd87d46838d7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_803B5CF2849DB52B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_803b5cf2849db52b(regime);
                    bencher.iter(|| native_803b5cf2849db52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_803B5CF2849DB52B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_803b5cf2849db52b(regime);
                    bencher.iter(|| rust_803b5cf2849db52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_803B5CF2849DB52B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_803b5cf2849db52b(regime);
                    bencher.iter(|| reference_803b5cf2849db52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BC092CF0F2B6CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bc092cf0f2b6cdf(regime);
                    bencher.iter(|| native_8bc092cf0f2b6cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BC092CF0F2B6CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bc092cf0f2b6cdf(regime);
                    bencher.iter(|| rust_8bc092cf0f2b6cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BC092CF0F2B6CDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bc092cf0f2b6cdf(regime);
                    bencher.iter(|| reference_8bc092cf0f2b6cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDCC30C9250A787C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdcc30c9250a787c(regime);
                    bencher.iter(|| native_cdcc30c9250a787c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDCC30C9250A787C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdcc30c9250a787c(regime);
                    bencher.iter(|| rust_cdcc30c9250a787c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDCC30C9250A787C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdcc30c9250a787c(regime);
                    bencher.iter(|| reference_cdcc30c9250a787c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB47B9F484E5D6E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb47b9f484e5d6e9(regime);
                    bencher.iter(|| native_fb47b9f484e5d6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB47B9F484E5D6E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb47b9f484e5d6e9(regime);
                    bencher.iter(|| rust_fb47b9f484e5d6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB47B9F484E5D6E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb47b9f484e5d6e9(regime);
                    bencher.iter(|| reference_fb47b9f484e5d6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_997E74D44184F0BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_997e74d44184f0ba(regime);
                    bencher.iter(|| native_997e74d44184f0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_997E74D44184F0BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_997e74d44184f0ba(regime);
                    bencher.iter(|| rust_997e74d44184f0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_997E74D44184F0BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_997e74d44184f0ba(regime);
                    bencher.iter(|| reference_997e74d44184f0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8E05B3F52942260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8e05b3f52942260(regime);
                    bencher.iter(|| native_f8e05b3f52942260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8E05B3F52942260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8e05b3f52942260(regime);
                    bencher.iter(|| rust_f8e05b3f52942260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8E05B3F52942260.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8e05b3f52942260(regime);
                    bencher.iter(|| reference_f8e05b3f52942260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D61B1992FEC1CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d61b1992fec1ce0(regime);
                    bencher.iter(|| native_3d61b1992fec1ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D61B1992FEC1CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d61b1992fec1ce0(regime);
                    bencher.iter(|| rust_3d61b1992fec1ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D61B1992FEC1CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d61b1992fec1ce0(regime);
                    bencher.iter(|| reference_3d61b1992fec1ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A2F2091A06AB14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a2f2091a06ab14e(regime);
                    bencher.iter(|| native_6a2f2091a06ab14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A2F2091A06AB14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a2f2091a06ab14e(regime);
                    bencher.iter(|| rust_6a2f2091a06ab14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A2F2091A06AB14E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a2f2091a06ab14e(regime);
                    bencher.iter(|| reference_6a2f2091a06ab14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99C5D06AC82F2F84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99c5d06ac82f2f84(regime);
                    bencher.iter(|| native_99c5d06ac82f2f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99C5D06AC82F2F84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99c5d06ac82f2f84(regime);
                    bencher.iter(|| rust_99c5d06ac82f2f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99C5D06AC82F2F84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99c5d06ac82f2f84(regime);
                    bencher.iter(|| reference_99c5d06ac82f2f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4EC7C92E886E7B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4ec7c92e886e7b9(regime);
                    bencher.iter(|| native_d4ec7c92e886e7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4EC7C92E886E7B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4ec7c92e886e7b9(regime);
                    bencher.iter(|| rust_d4ec7c92e886e7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4EC7C92E886E7B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4ec7c92e886e7b9(regime);
                    bencher.iter(|| reference_d4ec7c92e886e7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F6E2D13AF3C3394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f6e2d13af3c3394(regime);
                    bencher.iter(|| native_0f6e2d13af3c3394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F6E2D13AF3C3394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f6e2d13af3c3394(regime);
                    bencher.iter(|| rust_0f6e2d13af3c3394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F6E2D13AF3C3394.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f6e2d13af3c3394(regime);
                    bencher.iter(|| reference_0f6e2d13af3c3394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35D12CE9E5171031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35d12ce9e5171031(regime);
                    bencher.iter(|| native_35d12ce9e5171031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35D12CE9E5171031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35d12ce9e5171031(regime);
                    bencher.iter(|| rust_35d12ce9e5171031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35D12CE9E5171031.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35d12ce9e5171031(regime);
                    bencher.iter(|| reference_35d12ce9e5171031(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3130E120D135B4C4 , RUST_3130E120D135B4C4 , REFERENCE_3130E120D135B4C4 , NATIVE_1014E2F158B63872 , RUST_1014E2F158B63872 , REFERENCE_1014E2F158B63872 , NATIVE_7D8AF73AED995E5C , RUST_7D8AF73AED995E5C , REFERENCE_7D8AF73AED995E5C , NATIVE_F1D63B7008397B37 , RUST_F1D63B7008397B37 , REFERENCE_F1D63B7008397B37 , NATIVE_873995DD405B53AC , RUST_873995DD405B53AC , REFERENCE_873995DD405B53AC , NATIVE_7957052BDCE3BA81 , RUST_7957052BDCE3BA81 , REFERENCE_7957052BDCE3BA81 , NATIVE_F009864D82BBFE4C , RUST_F009864D82BBFE4C , REFERENCE_F009864D82BBFE4C , NATIVE_4FF283BD7CE01840 , RUST_4FF283BD7CE01840 , REFERENCE_4FF283BD7CE01840 , NATIVE_3058F2AC130ECD94 , RUST_3058F2AC130ECD94 , REFERENCE_3058F2AC130ECD94 , NATIVE_EAEA87ED73D37842 , RUST_EAEA87ED73D37842 , REFERENCE_EAEA87ED73D37842 , NATIVE_1E1242CA16422FCC , RUST_1E1242CA16422FCC , REFERENCE_1E1242CA16422FCC , NATIVE_1728DF708EC54302 , RUST_1728DF708EC54302 , REFERENCE_1728DF708EC54302 , NATIVE_EC6A5B1C8815C747 , RUST_EC6A5B1C8815C747 , REFERENCE_EC6A5B1C8815C747 , NATIVE_649D300B62D000D3 , RUST_649D300B62D000D3 , REFERENCE_649D300B62D000D3 , NATIVE_83D7A24199CF31BE , RUST_83D7A24199CF31BE , REFERENCE_83D7A24199CF31BE , NATIVE_C45B8531C2C02DB2 , RUST_C45B8531C2C02DB2 , REFERENCE_C45B8531C2C02DB2 , NATIVE_6DCED9DD6E033623 , RUST_6DCED9DD6E033623 , REFERENCE_6DCED9DD6E033623 , NATIVE_CF0F4E0A4758115E , RUST_CF0F4E0A4758115E , REFERENCE_CF0F4E0A4758115E , NATIVE_D8DDA4D1405C4AD0 , RUST_D8DDA4D1405C4AD0 , REFERENCE_D8DDA4D1405C4AD0 , NATIVE_11FD87D46838D7A4 , RUST_11FD87D46838D7A4 , REFERENCE_11FD87D46838D7A4 , NATIVE_803B5CF2849DB52B , RUST_803B5CF2849DB52B , REFERENCE_803B5CF2849DB52B , NATIVE_8BC092CF0F2B6CDF , RUST_8BC092CF0F2B6CDF , REFERENCE_8BC092CF0F2B6CDF , NATIVE_CDCC30C9250A787C , RUST_CDCC30C9250A787C , REFERENCE_CDCC30C9250A787C , NATIVE_FB47B9F484E5D6E9 , RUST_FB47B9F484E5D6E9 , REFERENCE_FB47B9F484E5D6E9 , NATIVE_997E74D44184F0BA , RUST_997E74D44184F0BA , REFERENCE_997E74D44184F0BA , NATIVE_F8E05B3F52942260 , RUST_F8E05B3F52942260 , REFERENCE_F8E05B3F52942260 , NATIVE_3D61B1992FEC1CE0 , RUST_3D61B1992FEC1CE0 , REFERENCE_3D61B1992FEC1CE0 , NATIVE_6A2F2091A06AB14E , RUST_6A2F2091A06AB14E , REFERENCE_6A2F2091A06AB14E , NATIVE_99C5D06AC82F2F84 , RUST_99C5D06AC82F2F84 , REFERENCE_99C5D06AC82F2F84 , NATIVE_D4EC7C92E886E7B9 , RUST_D4EC7C92E886E7B9 , REFERENCE_D4EC7C92E886E7B9 , NATIVE_0F6E2D13AF3C3394 , RUST_0F6E2D13AF3C3394 , REFERENCE_0F6E2D13AF3C3394 , NATIVE_35D12CE9E5171031 , RUST_35D12CE9E5171031 , REFERENCE_35D12CE9E5171031] , } , } ,);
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
