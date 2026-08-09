//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^users/([^/]+)$", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^users/([^/]+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^mapred\\.join\\.define\\.(\\w+)$", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^mapred\\.join\\.define\\.(\\w+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^users/([^/]+)/credentials/([^/]+)$",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^users/([^/]+)/credentials/([^/]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^IceWM (\\d+)\\.(\\d+)\\.(\\d+).*$",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^IceWM (\\d+)\\.(\\d+)\\.(\\d+).*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^Thread (\\d+): \\(state = (.+)\\)",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^Thread (\\d+): \\(state = (.+)\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^config_(.+)\\.xml$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^config_(.+)\\.xml$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^users/([^/]+)/logout$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^users/([^/]+)/logout$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^users/([^/]+)/reset-password$", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^users/([^/]+)/reset-password$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\$2a\\$([0-9]{2})\\$.{53}$", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\$2a\\$([0-9]{2})\\$.{53}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\[([0-9.]*)\\](.+)$", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\[([0-9.]*)\\](.+)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\[\\*\\](.*)", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\[\\*\\](.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\[(\\w*)\\](.+)$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\[(\\w*)\\](.+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^/([^/]*)/", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^/([^/]*)/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^data_frame_analytics-(.*)-progress$",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^data_frame_analytics-(.*)-progress$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\{(?<plurals>.*)}$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\{(?<plurals>.*)}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^Class ([^ ]*) cannot be resolved.*$",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^Class ([^ ]*) cannot be resolved.*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^set[A-Z].*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^set[A-Z].*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^Link[\\s]+(\\S+)\\s+(\\S+).*", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^Link[\\s]+(\\S+)\\s+(\\S+).*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^/[\\w]+", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^/[\\w]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^Abstract.+$", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^Abstract.+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^<.+>", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^<.+>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^7\\.0\\.\\d+\\.GA$", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^7\\.0\\.\\d+\\.GA$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^7\\.1\\.\\d+\\.GA$", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^7\\.1\\.\\d+\\.GA$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^7\\.4\\.\\d+\\.GA$", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^7\\.4\\.\\d+\\.GA$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^7\\.2\\.\\d+\\.GA$", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^7\\.2\\.\\d+\\.GA$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\".+\"$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\".+\"$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^7\\.3\\.\\d+\\.GA$", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^7\\.3\\.\\d+\\.GA$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^data:[^/]+/[^,]+;base64,", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^data:[^/]+/[^,]+;base64,", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^<stdin>:\\d+:.*", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^<stdin>:\\d+:.*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\[.*?]\\[-?\\d+:-?\\d+] ", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\[.*?]\\[-?\\d+:-?\\d+] ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^cpu[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t].*",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^cpu[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t].*",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^MemTotal:\\s*(\\d+)\\s+kB$", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^MemTotal:\\s*(\\d+)\\s+kB$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12904usize,
        id: "5c41f56d90d79e33",
        pattern: "^users/([^/]+)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/ssf/transmitter/src/main/java/org/keycloak/ssf/transmitter/event/SecurityEventTokenMapper.java",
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
        index: 12713usize,
        id: "8f667ecbc2d24002",
        pattern: "^mapred\\.join\\.define\\.(\\w+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-mapreduce-project/hadoop-mapreduce-client/hadoop-mapreduce-client-core/src/main/java/org/apache/hadoop/mapred/join/CompositeInputFormat.java",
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
        index: 12905usize,
        id: "9a208c2bc2c68bee",
        pattern: "^users/([^/]+)/credentials/([^/]+)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/ssf/transmitter/src/main/java/org/keycloak/ssf/transmitter/event/SecurityEventTokenMapper.java",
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
        index: 10781usize,
        id: "8d46c1ab945c3280",
        pattern: "^IceWM (\\d+)\\.(\\d+)\\.(\\d+).*$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.desktop/unix/classes/sun/awt/X11/XWM.java",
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
        index: 10866usize,
        id: "749f00cf24aa8814",
        pattern: "^Thread (\\d+): \\(state = (.+)\\)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 12424usize,
        id: "5aaaf7caa2b7044b",
        pattern: "^config_(.+)\\.xml$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/site/SearchIndexGenerator.java",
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
        index: 12906usize,
        id: "a2058ed7c8712334",
        pattern: "^users/([^/]+)/logout$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/ssf/transmitter/src/main/java/org/keycloak/ssf/transmitter/event/SecurityEventTokenMapper.java",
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
        index: 12907usize,
        id: "d932969a6bd0c323",
        pattern: "^users/([^/]+)/reset-password$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/ssf/transmitter/src/main/java/org/keycloak/ssf/transmitter/event/SecurityEventTokenMapper.java",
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
        index: 11700usize,
        id: "cfe3c65756a66a59",
        pattern: "^\\$2a\\$([0-9]{2})\\$.{53}$",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/security/HudsonPrivateSecurityRealm.java",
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
        index: 11895usize,
        id: "72d95dbcd239aed0",
        pattern: "^\\[([0-9.]*)\\](.+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/server/datanode/StorageLocation.java",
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
        index: 11920usize,
        id: "3885fb797451a6ea",
        pattern: "^\\[\\*\\](.*)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/inference/src/main/java/org/elasticsearch/xpack/inference/common/MapPathExtractor.java",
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
        index: 11906usize,
        id: "3707c1317a3c50c3",
        pattern: "^\\[(\\w*)\\](.+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/server/datanode/StorageLocation.java",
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
        index: 10425usize,
        id: "4efbad5bdbe2321b",
        pattern: "^/([^/]*)/",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs-rbf/src/main/java/org/apache/hadoop/hdfs/server/federation/router/RouterWebHdfsMethods.java",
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
        index: 12461usize,
        id: "136443bf7c50ee28",
        pattern: "^data_frame_analytics-(.*)-progress$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/ml/src/main/java/org/elasticsearch/xpack/ml/dataframe/StoredProgress.java",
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
        index: 12320usize,
        id: "f16516f92884ef96",
        pattern: "^\\{(?<plurals>.*)}$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/text/CompactNumberFormat.java",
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
        index: 10693usize,
        id: "5dcfd985f104d05c",
        pattern: "^Class ([^ ]*) cannot be resolved.*$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/ba/ClassNotFoundExceptionParser.java",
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
        index: 12846usize,
        id: "d3ca477cc778894f",
        pattern: "^set[A-Z].*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/MissingJavadocMethodCheck.java",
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
        index: 10794usize,
        id: "157eb1d0306a028f",
        pattern: "^Link[\\s]+(\\S+)\\s+(\\S+).*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 10452usize,
        id: "bc3e81462d15c426",
        pattern: "^/[\\w]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-auth/src/main/java/org/apache/hadoop/security/authentication/server/KerberosAuthenticationHandler.java",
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
        index: 10670usize,
        id: "6676947b49848824",
        pattern: "^Abstract.+$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/AbstractClassNameCheck.java",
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
        index: 10576usize,
        id: "a2a7e412df7e9f7a",
        pattern: "^<.+>",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/EndOfSentenceFormat.kt",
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
        index: 10527usize,
        id: "2893cfe255b853ef",
        pattern: "^7\\.0\\.\\d+\\.GA$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/storage-private/src/main/java/org/keycloak/storage/datastore/DefaultMigrationManager.java",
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
        index: 10528usize,
        id: "32ffc2550e1a5984",
        pattern: "^7\\.1\\.\\d+\\.GA$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/storage-private/src/main/java/org/keycloak/storage/datastore/DefaultMigrationManager.java",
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
        index: 10531usize,
        id: "58567cf300c27a33",
        pattern: "^7\\.4\\.\\d+\\.GA$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/storage-private/src/main/java/org/keycloak/storage/datastore/DefaultMigrationManager.java",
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
        index: 10529usize,
        id: "926db42e1744da75",
        pattern: "^7\\.2\\.\\d+\\.GA$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/storage-private/src/main/java/org/keycloak/storage/datastore/DefaultMigrationManager.java",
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
        index: 8624usize,
        id: "c5e483a013bd56e4",
        pattern: "^\".+\"$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.sql/share/classes/java/sql/SQLUtils.java",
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
        index: 10530usize,
        id: "c7f9f9fc9accc692",
        pattern: "^7\\.3\\.\\d+\\.GA$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/storage-private/src/main/java/org/keycloak/storage/datastore/DefaultMigrationManager.java",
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
        index: 12455usize,
        id: "215a47b088bcc313",
        pattern: "^data:[^/]+/[^,]+;base64,",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/inference/InferenceString.java",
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
        index: 10601usize,
        id: "e59ea02340db3a32",
        pattern: "^<stdin>:\\d+:.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 11907usize,
        id: "fa6908d8c616d6b8",
        pattern: "^\\[.*?]\\[-?\\d+:-?\\d+] ",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/logging/HeaderWarning.java",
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
        index: 12428usize,
        id: "f0ea44175f724a4e",
        pattern: "^cpu[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t]*([0-9]*)[ \t].*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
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
        index: 10798usize,
        id: "d9afbcfe919dd368",
        pattern: "^MemTotal:\\s*(\\d+)\\s+kB$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime/src/main/java/org/apache/flink/runtime/util/Hardware.java",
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
    fn setup_native_5c41f56d90d79e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C41F56D90D79E33,
        GROUP_NAME,
        "count_java_users_5c41f56d90d79e33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c41f56d90d79e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c41f56d90d79e33)]
    fn native_5c41f56d90d79e33(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c41f56d90d79e33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c41f56d90d79e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5C41F56D90D79E33, GROUP_NAME, "count_rust_users_5c41f56d90d79e33")]
    #[bench::empty(args = (0usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c41f56d90d79e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c41f56d90d79e33)]
    fn rust_5c41f56d90d79e33(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c41f56d90d79e33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c41f56d90d79e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C41F56D90D79E33,
        GROUP_NAME,
        "count_rust_users_5c41f56d90d79e33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c41f56d90d79e33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c41f56d90d79e33)]
    fn reference_5c41f56d90d79e33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c41f56d90d79e33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f667ecbc2d24002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F667ECBC2D24002,
        GROUP_NAME,
        "count_java_mapred_join_define_w_8f667ecbc2d24002"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f667ecbc2d24002)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f667ecbc2d24002)]
    fn native_8f667ecbc2d24002(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f667ecbc2d24002"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f667ecbc2d24002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F667ECBC2D24002,
        GROUP_NAME,
        "count_rust_mapred_join_define_w_8f667ecbc2d24002"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f667ecbc2d24002)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f667ecbc2d24002)]
    fn rust_8f667ecbc2d24002(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f667ecbc2d24002"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f667ecbc2d24002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F667ECBC2D24002,
        GROUP_NAME,
        "count_rust_mapred_join_define_w_8f667ecbc2d24002"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f667ecbc2d24002)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f667ecbc2d24002)]
    fn reference_8f667ecbc2d24002(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f667ecbc2d24002"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a208c2bc2c68bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A208C2BC2C68BEE,
        GROUP_NAME,
        "count_java_users_credentials_9a208c2bc2c68bee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a208c2bc2c68bee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a208c2bc2c68bee)]
    fn native_9a208c2bc2c68bee(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a208c2bc2c68bee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a208c2bc2c68bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A208C2BC2C68BEE,
        GROUP_NAME,
        "count_rust_users_credentials_9a208c2bc2c68bee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a208c2bc2c68bee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a208c2bc2c68bee)]
    fn rust_9a208c2bc2c68bee(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a208c2bc2c68bee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a208c2bc2c68bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A208C2BC2C68BEE,
        GROUP_NAME,
        "count_rust_users_credentials_9a208c2bc2c68bee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a208c2bc2c68bee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a208c2bc2c68bee)]
    fn reference_9a208c2bc2c68bee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a208c2bc2c68bee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d46c1ab945c3280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D46C1AB945C3280,
        GROUP_NAME,
        "count_java_icewm_d_d_d_8d46c1ab945c3280"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d46c1ab945c3280)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d46c1ab945c3280)]
    fn native_8d46c1ab945c3280(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d46c1ab945c3280"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d46c1ab945c3280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D46C1AB945C3280,
        GROUP_NAME,
        "count_rust_icewm_d_d_d_8d46c1ab945c3280"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d46c1ab945c3280)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d46c1ab945c3280)]
    fn rust_8d46c1ab945c3280(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d46c1ab945c3280"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d46c1ab945c3280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D46C1AB945C3280,
        GROUP_NAME,
        "count_rust_icewm_d_d_d_8d46c1ab945c3280"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d46c1ab945c3280)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d46c1ab945c3280)]
    fn reference_8d46c1ab945c3280(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d46c1ab945c3280"
        );
        std::hint::black_box(result)
    }
    fn setup_native_749f00cf24aa8814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_749F00CF24AA8814,
        GROUP_NAME,
        "count_java_thread_d_state_749f00cf24aa8814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::space_run(args = (8usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::alternating(args = (10usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_749f00cf24aa8814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_749f00cf24aa8814)]
    fn native_749f00cf24aa8814(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_749f00cf24aa8814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_749f00cf24aa8814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_749F00CF24AA8814,
        GROUP_NAME,
        "count_rust_thread_d_state_749f00cf24aa8814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_749f00cf24aa8814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_749f00cf24aa8814)]
    fn rust_749f00cf24aa8814(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_749f00cf24aa8814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_749f00cf24aa8814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_749F00CF24AA8814,
        GROUP_NAME,
        "count_rust_thread_d_state_749f00cf24aa8814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_749f00cf24aa8814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_749f00cf24aa8814)]
    fn reference_749f00cf24aa8814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_749f00cf24aa8814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5aaaf7caa2b7044b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AAAF7CAA2B7044B,
        GROUP_NAME,
        "count_java_config_xml_5aaaf7caa2b7044b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5aaaf7caa2b7044b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5aaaf7caa2b7044b)]
    fn native_5aaaf7caa2b7044b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5aaaf7caa2b7044b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5aaaf7caa2b7044b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AAAF7CAA2B7044B,
        GROUP_NAME,
        "count_rust_config_xml_5aaaf7caa2b7044b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5aaaf7caa2b7044b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5aaaf7caa2b7044b)]
    fn rust_5aaaf7caa2b7044b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5aaaf7caa2b7044b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5aaaf7caa2b7044b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AAAF7CAA2B7044B,
        GROUP_NAME,
        "count_rust_config_xml_5aaaf7caa2b7044b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5aaaf7caa2b7044b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5aaaf7caa2b7044b)]
    fn reference_5aaaf7caa2b7044b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5aaaf7caa2b7044b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2058ed7c8712334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2058ED7C8712334,
        GROUP_NAME,
        "count_java_users_logout_a2058ed7c8712334"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2058ed7c8712334)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2058ed7c8712334)]
    fn native_a2058ed7c8712334(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2058ed7c8712334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2058ed7c8712334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2058ED7C8712334,
        GROUP_NAME,
        "count_rust_users_logout_a2058ed7c8712334"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2058ed7c8712334)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2058ed7c8712334)]
    fn rust_a2058ed7c8712334(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2058ed7c8712334"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2058ed7c8712334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2058ED7C8712334,
        GROUP_NAME,
        "count_rust_users_logout_a2058ed7c8712334"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2058ed7c8712334)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2058ed7c8712334)]
    fn reference_a2058ed7c8712334(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2058ed7c8712334"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d932969a6bd0c323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D932969A6BD0C323,
        GROUP_NAME,
        "count_java_users_reset_password_d932969a6bd0c323"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::space_run(args = (8usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::alternating(args = (10usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d932969a6bd0c323)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d932969a6bd0c323)]
    fn native_d932969a6bd0c323(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d932969a6bd0c323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d932969a6bd0c323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D932969A6BD0C323,
        GROUP_NAME,
        "count_rust_users_reset_password_d932969a6bd0c323"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d932969a6bd0c323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d932969a6bd0c323)]
    fn rust_d932969a6bd0c323(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d932969a6bd0c323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d932969a6bd0c323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D932969A6BD0C323,
        GROUP_NAME,
        "count_rust_users_reset_password_d932969a6bd0c323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d932969a6bd0c323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d932969a6bd0c323)]
    fn reference_d932969a6bd0c323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d932969a6bd0c323"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfe3c65756a66a59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFE3C65756A66A59,
        GROUP_NAME,
        "count_java_2a_0_9_2_cfe3c65756a66a59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfe3c65756a66a59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfe3c65756a66a59)]
    fn native_cfe3c65756a66a59(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfe3c65756a66a59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfe3c65756a66a59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFE3C65756A66A59,
        GROUP_NAME,
        "count_rust_2a_0_9_2_cfe3c65756a66a59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfe3c65756a66a59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfe3c65756a66a59)]
    fn rust_cfe3c65756a66a59(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfe3c65756a66a59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfe3c65756a66a59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFE3C65756A66A59,
        GROUP_NAME,
        "count_rust_2a_0_9_2_cfe3c65756a66a59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfe3c65756a66a59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfe3c65756a66a59)]
    fn reference_cfe3c65756a66a59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfe3c65756a66a59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72d95dbcd239aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_72D95DBCD239AED0, GROUP_NAME, "count_java_0_9_72d95dbcd239aed0")]
    #[bench::empty(args = (0usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::space_run(args = (8usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::alternating(args = (10usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72d95dbcd239aed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72d95dbcd239aed0)]
    fn native_72d95dbcd239aed0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72d95dbcd239aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72d95dbcd239aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_72D95DBCD239AED0, GROUP_NAME, "count_rust_0_9_72d95dbcd239aed0")]
    #[bench::empty(args = (0usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72d95dbcd239aed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72d95dbcd239aed0)]
    fn rust_72d95dbcd239aed0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72d95dbcd239aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72d95dbcd239aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72D95DBCD239AED0,
        GROUP_NAME,
        "count_rust_0_9_72d95dbcd239aed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72d95dbcd239aed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72d95dbcd239aed0)]
    fn reference_72d95dbcd239aed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72d95dbcd239aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3885fb797451a6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3885FB797451A6EA,
        GROUP_NAME,
        "count_java_pattern_3885fb797451a6ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3885fb797451a6ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3885fb797451a6ea)]
    fn native_3885fb797451a6ea(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3885fb797451a6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3885fb797451a6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3885FB797451A6EA,
        GROUP_NAME,
        "count_rust_pattern_3885fb797451a6ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3885fb797451a6ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3885fb797451a6ea)]
    fn rust_3885fb797451a6ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3885fb797451a6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3885fb797451a6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3885FB797451A6EA,
        GROUP_NAME,
        "count_rust_pattern_3885fb797451a6ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3885fb797451a6ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3885fb797451a6ea)]
    fn reference_3885fb797451a6ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3885fb797451a6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3707c1317a3c50c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3707C1317A3C50C3, GROUP_NAME, "count_java_w_3707c1317a3c50c3")]
    #[bench::empty(args = (0usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3707c1317a3c50c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3707c1317a3c50c3)]
    fn native_3707c1317a3c50c3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3707c1317a3c50c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3707c1317a3c50c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3707C1317A3C50C3, GROUP_NAME, "count_rust_w_3707c1317a3c50c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3707c1317a3c50c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3707c1317a3c50c3)]
    fn rust_3707c1317a3c50c3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3707c1317a3c50c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3707c1317a3c50c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3707C1317A3C50C3,
        GROUP_NAME,
        "count_rust_w_3707c1317a3c50c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3707c1317a3c50c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3707c1317a3c50c3)]
    fn reference_3707c1317a3c50c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3707c1317a3c50c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4efbad5bdbe2321b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EFBAD5BDBE2321B,
        GROUP_NAME,
        "count_rust_pattern_4efbad5bdbe2321b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4efbad5bdbe2321b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4efbad5bdbe2321b)]
    fn rust_4efbad5bdbe2321b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4efbad5bdbe2321b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4efbad5bdbe2321b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EFBAD5BDBE2321B,
        GROUP_NAME,
        "count_rust_pattern_4efbad5bdbe2321b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4efbad5bdbe2321b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4efbad5bdbe2321b)]
    fn reference_4efbad5bdbe2321b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4efbad5bdbe2321b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_136443bf7c50ee28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_136443BF7C50EE28,
        GROUP_NAME,
        "count_java_data_frame_analytics_progres_136443bf7c50ee28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::space_run(args = (8usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::alternating(args = (10usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_136443bf7c50ee28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_136443bf7c50ee28)]
    fn native_136443bf7c50ee28(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_136443bf7c50ee28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_136443bf7c50ee28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_136443BF7C50EE28,
        GROUP_NAME,
        "count_rust_data_frame_analytics_progres_136443bf7c50ee28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_136443bf7c50ee28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_136443bf7c50ee28)]
    fn rust_136443bf7c50ee28(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_136443bf7c50ee28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_136443bf7c50ee28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_136443BF7C50EE28,
        GROUP_NAME,
        "count_rust_data_frame_analytics_progres_136443bf7c50ee28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_136443bf7c50ee28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_136443bf7c50ee28)]
    fn reference_136443bf7c50ee28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_136443bf7c50ee28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f16516f92884ef96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F16516F92884EF96,
        GROUP_NAME,
        "count_java_plurals_f16516f92884ef96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f16516f92884ef96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f16516f92884ef96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f16516f92884ef96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f16516f92884ef96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f16516f92884ef96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f16516f92884ef96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f16516f92884ef96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f16516f92884ef96)]
    #[bench::space_run(args = (8usize), setup = setup_native_f16516f92884ef96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f16516f92884ef96)]
    #[bench::alternating(args = (10usize), setup = setup_native_f16516f92884ef96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f16516f92884ef96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f16516f92884ef96)]
    fn native_f16516f92884ef96(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f16516f92884ef96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f16516f92884ef96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F16516F92884EF96,
        GROUP_NAME,
        "count_rust_plurals_f16516f92884ef96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f16516f92884ef96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f16516f92884ef96)]
    fn rust_f16516f92884ef96(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f16516f92884ef96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f16516f92884ef96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F16516F92884EF96,
        GROUP_NAME,
        "count_rust_plurals_f16516f92884ef96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f16516f92884ef96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f16516f92884ef96)]
    fn reference_f16516f92884ef96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f16516f92884ef96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dcfd985f104d05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DCFD985F104D05C,
        GROUP_NAME,
        "count_java_class_cannot_be_resolved_5dcfd985f104d05c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dcfd985f104d05c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dcfd985f104d05c)]
    fn native_5dcfd985f104d05c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dcfd985f104d05c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dcfd985f104d05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DCFD985F104D05C,
        GROUP_NAME,
        "count_rust_class_cannot_be_resolved_5dcfd985f104d05c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dcfd985f104d05c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dcfd985f104d05c)]
    fn rust_5dcfd985f104d05c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dcfd985f104d05c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dcfd985f104d05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DCFD985F104D05C,
        GROUP_NAME,
        "count_rust_class_cannot_be_resolved_5dcfd985f104d05c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dcfd985f104d05c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dcfd985f104d05c)]
    fn reference_5dcfd985f104d05c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dcfd985f104d05c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3ca477cc778894f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3CA477CC778894F,
        GROUP_NAME,
        "count_java_set_a_z_d3ca477cc778894f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3ca477cc778894f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3ca477cc778894f)]
    fn native_d3ca477cc778894f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3ca477cc778894f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3ca477cc778894f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3CA477CC778894F,
        GROUP_NAME,
        "count_rust_set_a_z_d3ca477cc778894f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3ca477cc778894f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3ca477cc778894f)]
    fn rust_d3ca477cc778894f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3ca477cc778894f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3ca477cc778894f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3CA477CC778894F,
        GROUP_NAME,
        "count_rust_set_a_z_d3ca477cc778894f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3ca477cc778894f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3ca477cc778894f)]
    fn reference_d3ca477cc778894f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3ca477cc778894f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_157eb1d0306a028f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_157EB1D0306A028F,
        GROUP_NAME,
        "count_java_link_s_s_s_157eb1d0306a028f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::space_run(args = (8usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::alternating(args = (10usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_157eb1d0306a028f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_157eb1d0306a028f)]
    fn native_157eb1d0306a028f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_157eb1d0306a028f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_157eb1d0306a028f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_157EB1D0306A028F,
        GROUP_NAME,
        "count_rust_link_s_s_s_157eb1d0306a028f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_157eb1d0306a028f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_157eb1d0306a028f)]
    fn rust_157eb1d0306a028f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_157eb1d0306a028f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_157eb1d0306a028f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_157EB1D0306A028F,
        GROUP_NAME,
        "count_rust_link_s_s_s_157eb1d0306a028f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_157eb1d0306a028f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_157eb1d0306a028f)]
    fn reference_157eb1d0306a028f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_157eb1d0306a028f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc3e81462d15c426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BC3E81462D15C426, GROUP_NAME, "count_java_w_bc3e81462d15c426")]
    #[bench::empty(args = (0usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc3e81462d15c426)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc3e81462d15c426)]
    fn native_bc3e81462d15c426(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc3e81462d15c426"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3e81462d15c426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC3E81462D15C426, GROUP_NAME, "count_rust_w_bc3e81462d15c426")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3e81462d15c426)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3e81462d15c426)]
    fn rust_bc3e81462d15c426(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3e81462d15c426"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3e81462d15c426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3E81462D15C426,
        GROUP_NAME,
        "count_rust_w_bc3e81462d15c426"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3e81462d15c426)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3e81462d15c426)]
    fn reference_bc3e81462d15c426(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3e81462d15c426"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6676947b49848824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6676947B49848824,
        GROUP_NAME,
        "count_java_abstract_6676947b49848824"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6676947b49848824)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6676947b49848824)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6676947b49848824)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6676947b49848824)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6676947b49848824)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6676947b49848824)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6676947b49848824)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6676947b49848824)]
    #[bench::space_run(args = (8usize), setup = setup_native_6676947b49848824)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6676947b49848824)]
    #[bench::alternating(args = (10usize), setup = setup_native_6676947b49848824)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6676947b49848824)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6676947b49848824)]
    fn native_6676947b49848824(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6676947b49848824"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6676947b49848824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6676947B49848824,
        GROUP_NAME,
        "count_rust_abstract_6676947b49848824"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6676947b49848824)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6676947b49848824)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6676947b49848824)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6676947b49848824)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6676947b49848824)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6676947b49848824)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6676947b49848824)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6676947b49848824)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6676947b49848824)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6676947b49848824)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6676947b49848824)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6676947b49848824)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6676947b49848824)]
    fn rust_6676947b49848824(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6676947b49848824"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6676947b49848824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6676947B49848824,
        GROUP_NAME,
        "count_rust_abstract_6676947b49848824"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6676947b49848824)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6676947b49848824)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6676947b49848824)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6676947b49848824)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6676947b49848824)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6676947b49848824)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6676947b49848824)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6676947b49848824)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6676947b49848824)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6676947b49848824)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6676947b49848824)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6676947b49848824)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6676947b49848824)]
    fn reference_6676947b49848824(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6676947b49848824"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2a7e412df7e9f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2A7E412DF7E9F7A,
        GROUP_NAME,
        "count_java_pattern_a2a7e412df7e9f7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2a7e412df7e9f7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2a7e412df7e9f7a)]
    fn native_a2a7e412df7e9f7a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2a7e412df7e9f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a7e412df7e9f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2A7E412DF7E9F7A,
        GROUP_NAME,
        "count_rust_pattern_a2a7e412df7e9f7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a7e412df7e9f7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a7e412df7e9f7a)]
    fn rust_a2a7e412df7e9f7a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a7e412df7e9f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a7e412df7e9f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A7E412DF7E9F7A,
        GROUP_NAME,
        "count_rust_pattern_a2a7e412df7e9f7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a7e412df7e9f7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a7e412df7e9f7a)]
    fn reference_a2a7e412df7e9f7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a7e412df7e9f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2893cfe255b853ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2893CFE255B853EF,
        GROUP_NAME,
        "count_java_7_0_d_ga_2893cfe255b853ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2893cfe255b853ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2893cfe255b853ef)]
    fn native_2893cfe255b853ef(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2893cfe255b853ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2893cfe255b853ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2893CFE255B853EF,
        GROUP_NAME,
        "count_rust_7_0_d_ga_2893cfe255b853ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2893cfe255b853ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2893cfe255b853ef)]
    fn rust_2893cfe255b853ef(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2893cfe255b853ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2893cfe255b853ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2893CFE255B853EF,
        GROUP_NAME,
        "count_rust_7_0_d_ga_2893cfe255b853ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2893cfe255b853ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2893cfe255b853ef)]
    fn reference_2893cfe255b853ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2893cfe255b853ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32ffc2550e1a5984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32FFC2550E1A5984,
        GROUP_NAME,
        "count_java_7_1_d_ga_32ffc2550e1a5984"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::space_run(args = (8usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::alternating(args = (10usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32ffc2550e1a5984)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32ffc2550e1a5984)]
    fn native_32ffc2550e1a5984(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32ffc2550e1a5984"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32ffc2550e1a5984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32FFC2550E1A5984,
        GROUP_NAME,
        "count_rust_7_1_d_ga_32ffc2550e1a5984"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32ffc2550e1a5984)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32ffc2550e1a5984)]
    fn rust_32ffc2550e1a5984(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32ffc2550e1a5984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32ffc2550e1a5984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32FFC2550E1A5984,
        GROUP_NAME,
        "count_rust_7_1_d_ga_32ffc2550e1a5984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32ffc2550e1a5984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32ffc2550e1a5984)]
    fn reference_32ffc2550e1a5984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32ffc2550e1a5984"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58567cf300c27a33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58567CF300C27A33,
        GROUP_NAME,
        "count_java_7_4_d_ga_58567cf300c27a33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58567cf300c27a33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58567cf300c27a33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58567cf300c27a33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58567cf300c27a33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58567cf300c27a33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58567cf300c27a33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58567cf300c27a33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58567cf300c27a33)]
    #[bench::space_run(args = (8usize), setup = setup_native_58567cf300c27a33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58567cf300c27a33)]
    #[bench::alternating(args = (10usize), setup = setup_native_58567cf300c27a33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58567cf300c27a33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58567cf300c27a33)]
    fn native_58567cf300c27a33(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58567cf300c27a33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58567cf300c27a33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58567CF300C27A33,
        GROUP_NAME,
        "count_rust_7_4_d_ga_58567cf300c27a33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58567cf300c27a33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58567cf300c27a33)]
    fn rust_58567cf300c27a33(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58567cf300c27a33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58567cf300c27a33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58567CF300C27A33,
        GROUP_NAME,
        "count_rust_7_4_d_ga_58567cf300c27a33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58567cf300c27a33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58567cf300c27a33)]
    fn reference_58567cf300c27a33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58567cf300c27a33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926db42e1744da75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926DB42E1744DA75,
        GROUP_NAME,
        "count_java_7_2_d_ga_926db42e1744da75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926db42e1744da75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926db42e1744da75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926db42e1744da75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926db42e1744da75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926db42e1744da75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926db42e1744da75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926db42e1744da75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926db42e1744da75)]
    #[bench::space_run(args = (8usize), setup = setup_native_926db42e1744da75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926db42e1744da75)]
    #[bench::alternating(args = (10usize), setup = setup_native_926db42e1744da75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926db42e1744da75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926db42e1744da75)]
    fn native_926db42e1744da75(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926db42e1744da75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_926db42e1744da75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_926DB42E1744DA75,
        GROUP_NAME,
        "count_rust_7_2_d_ga_926db42e1744da75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_926db42e1744da75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_926db42e1744da75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_926db42e1744da75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_926db42e1744da75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_926db42e1744da75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_926db42e1744da75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_926db42e1744da75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_926db42e1744da75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_926db42e1744da75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_926db42e1744da75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_926db42e1744da75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_926db42e1744da75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_926db42e1744da75)]
    fn rust_926db42e1744da75(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_926db42e1744da75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_926db42e1744da75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_926DB42E1744DA75,
        GROUP_NAME,
        "count_rust_7_2_d_ga_926db42e1744da75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_926db42e1744da75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_926db42e1744da75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_926db42e1744da75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_926db42e1744da75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_926db42e1744da75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_926db42e1744da75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_926db42e1744da75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_926db42e1744da75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_926db42e1744da75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_926db42e1744da75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_926db42e1744da75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_926db42e1744da75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_926db42e1744da75)]
    fn reference_926db42e1744da75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_926db42e1744da75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5e483a013bd56e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5E483A013BD56E4,
        GROUP_NAME,
        "count_java_pattern_c5e483a013bd56e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5e483a013bd56e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5e483a013bd56e4)]
    fn native_c5e483a013bd56e4(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5e483a013bd56e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5e483a013bd56e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5E483A013BD56E4,
        GROUP_NAME,
        "count_rust_pattern_c5e483a013bd56e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5e483a013bd56e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5e483a013bd56e4)]
    fn rust_c5e483a013bd56e4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5e483a013bd56e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5e483a013bd56e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5E483A013BD56E4,
        GROUP_NAME,
        "count_rust_pattern_c5e483a013bd56e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5e483a013bd56e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5e483a013bd56e4)]
    fn reference_c5e483a013bd56e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5e483a013bd56e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7f9f9fc9accc692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7F9F9FC9ACCC692,
        GROUP_NAME,
        "count_java_7_3_d_ga_c7f9f9fc9accc692"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7f9f9fc9accc692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7f9f9fc9accc692)]
    fn native_c7f9f9fc9accc692(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7f9f9fc9accc692"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7f9f9fc9accc692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7F9F9FC9ACCC692,
        GROUP_NAME,
        "count_rust_7_3_d_ga_c7f9f9fc9accc692"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7f9f9fc9accc692)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7f9f9fc9accc692)]
    fn rust_c7f9f9fc9accc692(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7f9f9fc9accc692"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7f9f9fc9accc692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7F9F9FC9ACCC692,
        GROUP_NAME,
        "count_rust_7_3_d_ga_c7f9f9fc9accc692"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7f9f9fc9accc692)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7f9f9fc9accc692)]
    fn reference_c7f9f9fc9accc692(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7f9f9fc9accc692"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_215a47b088bcc313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_215A47B088BCC313,
        GROUP_NAME,
        "count_rust_data_base64_215a47b088bcc313"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_215a47b088bcc313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_215a47b088bcc313)]
    fn rust_215a47b088bcc313(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_215a47b088bcc313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_215a47b088bcc313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_215A47B088BCC313,
        GROUP_NAME,
        "count_rust_data_base64_215a47b088bcc313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_215a47b088bcc313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_215a47b088bcc313)]
    fn reference_215a47b088bcc313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_215a47b088bcc313"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e59ea02340db3a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E59EA02340DB3A32,
        GROUP_NAME,
        "count_java_stdin_d_e59ea02340db3a32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::space_run(args = (8usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::alternating(args = (10usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e59ea02340db3a32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e59ea02340db3a32)]
    fn native_e59ea02340db3a32(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e59ea02340db3a32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e59ea02340db3a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E59EA02340DB3A32,
        GROUP_NAME,
        "count_rust_stdin_d_e59ea02340db3a32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e59ea02340db3a32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e59ea02340db3a32)]
    fn rust_e59ea02340db3a32(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e59ea02340db3a32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e59ea02340db3a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E59EA02340DB3A32,
        GROUP_NAME,
        "count_rust_stdin_d_e59ea02340db3a32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e59ea02340db3a32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e59ea02340db3a32)]
    fn reference_e59ea02340db3a32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e59ea02340db3a32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa6908d8c616d6b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FA6908D8C616D6B8, GROUP_NAME, "count_java_d_d_fa6908d8c616d6b8")]
    #[bench::empty(args = (0usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa6908d8c616d6b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa6908d8c616d6b8)]
    fn native_fa6908d8c616d6b8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa6908d8c616d6b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa6908d8c616d6b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA6908D8C616D6B8, GROUP_NAME, "count_rust_d_d_fa6908d8c616d6b8")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa6908d8c616d6b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa6908d8c616d6b8)]
    fn rust_fa6908d8c616d6b8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa6908d8c616d6b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa6908d8c616d6b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA6908D8C616D6B8,
        GROUP_NAME,
        "count_rust_d_d_fa6908d8c616d6b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa6908d8c616d6b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa6908d8c616d6b8)]
    fn reference_fa6908d8c616d6b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa6908d8c616d6b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0ea44175f724a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0EA44175F724A4E,
        GROUP_NAME,
        "count_java_cpu_0_9_0_f0ea44175f724a4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0ea44175f724a4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0ea44175f724a4e)]
    fn native_f0ea44175f724a4e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0ea44175f724a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0ea44175f724a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0EA44175F724A4E,
        GROUP_NAME,
        "count_rust_cpu_0_9_0_f0ea44175f724a4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0ea44175f724a4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0ea44175f724a4e)]
    fn rust_f0ea44175f724a4e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0ea44175f724a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0ea44175f724a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0EA44175F724A4E,
        GROUP_NAME,
        "count_rust_cpu_0_9_0_f0ea44175f724a4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0ea44175f724a4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0ea44175f724a4e)]
    fn reference_f0ea44175f724a4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0ea44175f724a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9afbcfe919dd368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9AFBCFE919DD368,
        GROUP_NAME,
        "count_java_memtotal_s_d_s_d9afbcfe919dd368"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9afbcfe919dd368)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9afbcfe919dd368)]
    fn native_d9afbcfe919dd368(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9afbcfe919dd368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9afbcfe919dd368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9AFBCFE919DD368,
        GROUP_NAME,
        "count_rust_memtotal_s_d_s_d9afbcfe919dd368"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9afbcfe919dd368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9afbcfe919dd368)]
    fn rust_d9afbcfe919dd368(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9afbcfe919dd368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9afbcfe919dd368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9AFBCFE919DD368,
        GROUP_NAME,
        "count_rust_memtotal_s_d_s_d9afbcfe919dd368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9afbcfe919dd368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9afbcfe919dd368)]
    fn reference_d9afbcfe919dd368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9afbcfe919dd368"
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
                criterion::BenchmarkId::new(NATIVE_5C41F56D90D79E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c41f56d90d79e33(regime);
                    bencher.iter(|| native_5c41f56d90d79e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C41F56D90D79E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c41f56d90d79e33(regime);
                    bencher.iter(|| rust_5c41f56d90d79e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C41F56D90D79E33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c41f56d90d79e33(regime);
                    bencher.iter(|| reference_5c41f56d90d79e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F667ECBC2D24002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f667ecbc2d24002(regime);
                    bencher.iter(|| native_8f667ecbc2d24002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F667ECBC2D24002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f667ecbc2d24002(regime);
                    bencher.iter(|| rust_8f667ecbc2d24002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F667ECBC2D24002.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f667ecbc2d24002(regime);
                    bencher.iter(|| reference_8f667ecbc2d24002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A208C2BC2C68BEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a208c2bc2c68bee(regime);
                    bencher.iter(|| native_9a208c2bc2c68bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A208C2BC2C68BEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a208c2bc2c68bee(regime);
                    bencher.iter(|| rust_9a208c2bc2c68bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A208C2BC2C68BEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a208c2bc2c68bee(regime);
                    bencher.iter(|| reference_9a208c2bc2c68bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D46C1AB945C3280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d46c1ab945c3280(regime);
                    bencher.iter(|| native_8d46c1ab945c3280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D46C1AB945C3280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d46c1ab945c3280(regime);
                    bencher.iter(|| rust_8d46c1ab945c3280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D46C1AB945C3280.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d46c1ab945c3280(regime);
                    bencher.iter(|| reference_8d46c1ab945c3280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_749F00CF24AA8814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_749f00cf24aa8814(regime);
                    bencher.iter(|| native_749f00cf24aa8814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_749F00CF24AA8814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_749f00cf24aa8814(regime);
                    bencher.iter(|| rust_749f00cf24aa8814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_749F00CF24AA8814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_749f00cf24aa8814(regime);
                    bencher.iter(|| reference_749f00cf24aa8814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AAAF7CAA2B7044B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5aaaf7caa2b7044b(regime);
                    bencher.iter(|| native_5aaaf7caa2b7044b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AAAF7CAA2B7044B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5aaaf7caa2b7044b(regime);
                    bencher.iter(|| rust_5aaaf7caa2b7044b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AAAF7CAA2B7044B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5aaaf7caa2b7044b(regime);
                    bencher.iter(|| reference_5aaaf7caa2b7044b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2058ED7C8712334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2058ed7c8712334(regime);
                    bencher.iter(|| native_a2058ed7c8712334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2058ED7C8712334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2058ed7c8712334(regime);
                    bencher.iter(|| rust_a2058ed7c8712334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2058ED7C8712334.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2058ed7c8712334(regime);
                    bencher.iter(|| reference_a2058ed7c8712334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D932969A6BD0C323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d932969a6bd0c323(regime);
                    bencher.iter(|| native_d932969a6bd0c323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D932969A6BD0C323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d932969a6bd0c323(regime);
                    bencher.iter(|| rust_d932969a6bd0c323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D932969A6BD0C323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d932969a6bd0c323(regime);
                    bencher.iter(|| reference_d932969a6bd0c323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFE3C65756A66A59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfe3c65756a66a59(regime);
                    bencher.iter(|| native_cfe3c65756a66a59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFE3C65756A66A59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfe3c65756a66a59(regime);
                    bencher.iter(|| rust_cfe3c65756a66a59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFE3C65756A66A59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfe3c65756a66a59(regime);
                    bencher.iter(|| reference_cfe3c65756a66a59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72D95DBCD239AED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72d95dbcd239aed0(regime);
                    bencher.iter(|| native_72d95dbcd239aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72D95DBCD239AED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72d95dbcd239aed0(regime);
                    bencher.iter(|| rust_72d95dbcd239aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72D95DBCD239AED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72d95dbcd239aed0(regime);
                    bencher.iter(|| reference_72d95dbcd239aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3885FB797451A6EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3885fb797451a6ea(regime);
                    bencher.iter(|| native_3885fb797451a6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3885FB797451A6EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3885fb797451a6ea(regime);
                    bencher.iter(|| rust_3885fb797451a6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3885FB797451A6EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3885fb797451a6ea(regime);
                    bencher.iter(|| reference_3885fb797451a6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3707C1317A3C50C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3707c1317a3c50c3(regime);
                    bencher.iter(|| native_3707c1317a3c50c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3707C1317A3C50C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3707c1317a3c50c3(regime);
                    bencher.iter(|| rust_3707c1317a3c50c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3707C1317A3C50C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3707c1317a3c50c3(regime);
                    bencher.iter(|| reference_3707c1317a3c50c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EFBAD5BDBE2321B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4efbad5bdbe2321b(regime);
                    bencher.iter(|| rust_4efbad5bdbe2321b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EFBAD5BDBE2321B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4efbad5bdbe2321b(regime);
                    bencher.iter(|| reference_4efbad5bdbe2321b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_136443BF7C50EE28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_136443bf7c50ee28(regime);
                    bencher.iter(|| native_136443bf7c50ee28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_136443BF7C50EE28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_136443bf7c50ee28(regime);
                    bencher.iter(|| rust_136443bf7c50ee28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_136443BF7C50EE28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_136443bf7c50ee28(regime);
                    bencher.iter(|| reference_136443bf7c50ee28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F16516F92884EF96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f16516f92884ef96(regime);
                    bencher.iter(|| native_f16516f92884ef96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F16516F92884EF96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f16516f92884ef96(regime);
                    bencher.iter(|| rust_f16516f92884ef96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F16516F92884EF96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f16516f92884ef96(regime);
                    bencher.iter(|| reference_f16516f92884ef96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DCFD985F104D05C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dcfd985f104d05c(regime);
                    bencher.iter(|| native_5dcfd985f104d05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DCFD985F104D05C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dcfd985f104d05c(regime);
                    bencher.iter(|| rust_5dcfd985f104d05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DCFD985F104D05C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dcfd985f104d05c(regime);
                    bencher.iter(|| reference_5dcfd985f104d05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3CA477CC778894F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3ca477cc778894f(regime);
                    bencher.iter(|| native_d3ca477cc778894f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3CA477CC778894F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3ca477cc778894f(regime);
                    bencher.iter(|| rust_d3ca477cc778894f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3CA477CC778894F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3ca477cc778894f(regime);
                    bencher.iter(|| reference_d3ca477cc778894f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_157EB1D0306A028F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_157eb1d0306a028f(regime);
                    bencher.iter(|| native_157eb1d0306a028f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_157EB1D0306A028F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_157eb1d0306a028f(regime);
                    bencher.iter(|| rust_157eb1d0306a028f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_157EB1D0306A028F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_157eb1d0306a028f(regime);
                    bencher.iter(|| reference_157eb1d0306a028f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC3E81462D15C426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc3e81462d15c426(regime);
                    bencher.iter(|| native_bc3e81462d15c426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3E81462D15C426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3e81462d15c426(regime);
                    bencher.iter(|| rust_bc3e81462d15c426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3E81462D15C426.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3e81462d15c426(regime);
                    bencher.iter(|| reference_bc3e81462d15c426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6676947B49848824.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6676947b49848824(regime);
                    bencher.iter(|| native_6676947b49848824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6676947B49848824.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6676947b49848824(regime);
                    bencher.iter(|| rust_6676947b49848824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6676947B49848824.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6676947b49848824(regime);
                    bencher.iter(|| reference_6676947b49848824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2A7E412DF7E9F7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2a7e412df7e9f7a(regime);
                    bencher.iter(|| native_a2a7e412df7e9f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A7E412DF7E9F7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a7e412df7e9f7a(regime);
                    bencher.iter(|| rust_a2a7e412df7e9f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A7E412DF7E9F7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a7e412df7e9f7a(regime);
                    bencher.iter(|| reference_a2a7e412df7e9f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2893CFE255B853EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2893cfe255b853ef(regime);
                    bencher.iter(|| native_2893cfe255b853ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2893CFE255B853EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2893cfe255b853ef(regime);
                    bencher.iter(|| rust_2893cfe255b853ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2893CFE255B853EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2893cfe255b853ef(regime);
                    bencher.iter(|| reference_2893cfe255b853ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32FFC2550E1A5984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32ffc2550e1a5984(regime);
                    bencher.iter(|| native_32ffc2550e1a5984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32FFC2550E1A5984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32ffc2550e1a5984(regime);
                    bencher.iter(|| rust_32ffc2550e1a5984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32FFC2550E1A5984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32ffc2550e1a5984(regime);
                    bencher.iter(|| reference_32ffc2550e1a5984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58567CF300C27A33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58567cf300c27a33(regime);
                    bencher.iter(|| native_58567cf300c27a33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58567CF300C27A33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58567cf300c27a33(regime);
                    bencher.iter(|| rust_58567cf300c27a33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58567CF300C27A33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58567cf300c27a33(regime);
                    bencher.iter(|| reference_58567cf300c27a33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926DB42E1744DA75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926db42e1744da75(regime);
                    bencher.iter(|| native_926db42e1744da75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_926DB42E1744DA75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_926db42e1744da75(regime);
                    bencher.iter(|| rust_926db42e1744da75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_926DB42E1744DA75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_926db42e1744da75(regime);
                    bencher.iter(|| reference_926db42e1744da75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5E483A013BD56E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5e483a013bd56e4(regime);
                    bencher.iter(|| native_c5e483a013bd56e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5E483A013BD56E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5e483a013bd56e4(regime);
                    bencher.iter(|| rust_c5e483a013bd56e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5E483A013BD56E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5e483a013bd56e4(regime);
                    bencher.iter(|| reference_c5e483a013bd56e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7F9F9FC9ACCC692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7f9f9fc9accc692(regime);
                    bencher.iter(|| native_c7f9f9fc9accc692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7F9F9FC9ACCC692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7f9f9fc9accc692(regime);
                    bencher.iter(|| rust_c7f9f9fc9accc692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7F9F9FC9ACCC692.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7f9f9fc9accc692(regime);
                    bencher.iter(|| reference_c7f9f9fc9accc692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_215A47B088BCC313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_215a47b088bcc313(regime);
                    bencher.iter(|| rust_215a47b088bcc313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_215A47B088BCC313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_215a47b088bcc313(regime);
                    bencher.iter(|| reference_215a47b088bcc313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E59EA02340DB3A32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e59ea02340db3a32(regime);
                    bencher.iter(|| native_e59ea02340db3a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E59EA02340DB3A32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e59ea02340db3a32(regime);
                    bencher.iter(|| rust_e59ea02340db3a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E59EA02340DB3A32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e59ea02340db3a32(regime);
                    bencher.iter(|| reference_e59ea02340db3a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA6908D8C616D6B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa6908d8c616d6b8(regime);
                    bencher.iter(|| native_fa6908d8c616d6b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA6908D8C616D6B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa6908d8c616d6b8(regime);
                    bencher.iter(|| rust_fa6908d8c616d6b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA6908D8C616D6B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa6908d8c616d6b8(regime);
                    bencher.iter(|| reference_fa6908d8c616d6b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0EA44175F724A4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0ea44175f724a4e(regime);
                    bencher.iter(|| native_f0ea44175f724a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0EA44175F724A4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0ea44175f724a4e(regime);
                    bencher.iter(|| rust_f0ea44175f724a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0EA44175F724A4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0ea44175f724a4e(regime);
                    bencher.iter(|| reference_f0ea44175f724a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9AFBCFE919DD368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9afbcfe919dd368(regime);
                    bencher.iter(|| native_d9afbcfe919dd368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9AFBCFE919DD368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9afbcfe919dd368(regime);
                    bencher.iter(|| rust_d9afbcfe919dd368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9AFBCFE919DD368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9afbcfe919dd368(regime);
                    bencher.iter(|| reference_d9afbcfe919dd368(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5C41F56D90D79E33 , RUST_5C41F56D90D79E33 , REFERENCE_5C41F56D90D79E33 , NATIVE_8F667ECBC2D24002 , RUST_8F667ECBC2D24002 , REFERENCE_8F667ECBC2D24002 , NATIVE_9A208C2BC2C68BEE , RUST_9A208C2BC2C68BEE , REFERENCE_9A208C2BC2C68BEE , NATIVE_8D46C1AB945C3280 , RUST_8D46C1AB945C3280 , REFERENCE_8D46C1AB945C3280 , NATIVE_749F00CF24AA8814 , RUST_749F00CF24AA8814 , REFERENCE_749F00CF24AA8814 , NATIVE_5AAAF7CAA2B7044B , RUST_5AAAF7CAA2B7044B , REFERENCE_5AAAF7CAA2B7044B , NATIVE_A2058ED7C8712334 , RUST_A2058ED7C8712334 , REFERENCE_A2058ED7C8712334 , NATIVE_D932969A6BD0C323 , RUST_D932969A6BD0C323 , REFERENCE_D932969A6BD0C323 , NATIVE_CFE3C65756A66A59 , RUST_CFE3C65756A66A59 , REFERENCE_CFE3C65756A66A59 , NATIVE_72D95DBCD239AED0 , RUST_72D95DBCD239AED0 , REFERENCE_72D95DBCD239AED0 , NATIVE_3885FB797451A6EA , RUST_3885FB797451A6EA , REFERENCE_3885FB797451A6EA , NATIVE_3707C1317A3C50C3 , RUST_3707C1317A3C50C3 , REFERENCE_3707C1317A3C50C3 , RUST_4EFBAD5BDBE2321B , REFERENCE_4EFBAD5BDBE2321B , NATIVE_136443BF7C50EE28 , RUST_136443BF7C50EE28 , REFERENCE_136443BF7C50EE28 , NATIVE_F16516F92884EF96 , RUST_F16516F92884EF96 , REFERENCE_F16516F92884EF96 , NATIVE_5DCFD985F104D05C , RUST_5DCFD985F104D05C , REFERENCE_5DCFD985F104D05C , NATIVE_D3CA477CC778894F , RUST_D3CA477CC778894F , REFERENCE_D3CA477CC778894F , NATIVE_157EB1D0306A028F , RUST_157EB1D0306A028F , REFERENCE_157EB1D0306A028F , NATIVE_BC3E81462D15C426 , RUST_BC3E81462D15C426 , REFERENCE_BC3E81462D15C426 , NATIVE_6676947B49848824 , RUST_6676947B49848824 , REFERENCE_6676947B49848824 , NATIVE_A2A7E412DF7E9F7A , RUST_A2A7E412DF7E9F7A , REFERENCE_A2A7E412DF7E9F7A , NATIVE_2893CFE255B853EF , RUST_2893CFE255B853EF , REFERENCE_2893CFE255B853EF , NATIVE_32FFC2550E1A5984 , RUST_32FFC2550E1A5984 , REFERENCE_32FFC2550E1A5984 , NATIVE_58567CF300C27A33 , RUST_58567CF300C27A33 , REFERENCE_58567CF300C27A33 , NATIVE_926DB42E1744DA75 , RUST_926DB42E1744DA75 , REFERENCE_926DB42E1744DA75 , NATIVE_C5E483A013BD56E4 , RUST_C5E483A013BD56E4 , REFERENCE_C5E483A013BD56E4 , NATIVE_C7F9F9FC9ACCC692 , RUST_C7F9F9FC9ACCC692 , REFERENCE_C7F9F9FC9ACCC692 , RUST_215A47B088BCC313 , REFERENCE_215A47B088BCC313 , NATIVE_E59EA02340DB3A32 , RUST_E59EA02340DB3A32 , REFERENCE_E59EA02340DB3A32 , NATIVE_FA6908D8C616D6B8 , RUST_FA6908D8C616D6B8 , REFERENCE_FA6908D8C616D6B8 , NATIVE_F0EA44175F724A4E , RUST_F0EA44175F724A4E , REFERENCE_F0EA44175F724A4E , NATIVE_D9AFBCFE919DD368 , RUST_D9AFBCFE919DD368 , REFERENCE_D9AFBCFE919DD368] , } , } ,);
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
