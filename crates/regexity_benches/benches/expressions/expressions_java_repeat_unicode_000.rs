//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_000";
regexity::regex!(Native0, "([\\p{Punct}&&[^;]]+\\w)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([\\p{Punct}&&[^;]]+\\w)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([A-Z\\d][^A-Z\\d]*)", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([A-Z\\d][^A-Z\\d]*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\{([^{}]+)\\})", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\{([^{}]+)\\})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\{\\s*(\\d+)\\s*\\})", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\{\\s*(\\d+)\\s*\\})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\d+)", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([^,]+)", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([^,]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(.{64})", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(.{64})", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?<win>([^:]+:[^:]+)):(?<java>[^:]+):",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?<win>([^:]+:[^:]+)):(?<java>[^:]+):",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\d+\\.\\d+\\.\\d+),(\\d+)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\d+\\.\\d+\\.\\d+),(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*:)([\\d.]+)(.*)", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*:)([\\d.]+)(.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?s)(?<before>.*style=\")(?<style>[^\"]*)(?<after>\".*)",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?s)(?<before>.*style=\")(?<style>[^\"]*)(?<after>\".*)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\S[ \\t\\x0B\\f\\r]+)(at\\s+)", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\S[ \\t\\x0B\\f\\r]+)(at\\s+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(update site\\s+).*?(\\s+Path)", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(update site\\s+).*?(\\s+Path)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(file:/.+/)WEB-INF/lib/classes[.]jar",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(file:/.+/)WEB-INF/lib/classes[.]jar",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(content=\"[^\"]*)(\")", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(content=\"[^\"]*)(\")", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?<scheme>[\\w]+)[ ]+(?<token>[-_~+/\\.a-zA-Z0-9]+([=]*))",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?<scheme>[\\w]+)[ ]+(?<token>[-_~+/\\.a-zA-Z0-9]+([=]*))",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(\\w+)\\s*:\\s*([\\w]+)", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(\\w+)\\s*:\\s*([\\w]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(.+)\\s([0-9]+):([0-9a-f]+).*", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(.+)\\s([0-9]+):([0-9a-f]+).*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\w+)[\\p{Punct}\\s](\\w+)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\w+)[\\p{Punct}\\s](\\w+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "([^/]+)=(,*[^,].*)", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "([^/]+)=(,*[^,].*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "([^=]+)=(,*[^,].*)", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "([^=]+)=(,*[^,].*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([^/]+)=([^/]+)", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([^/]+)=([^/]+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(.+)\\.(.+)", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(.+)\\.(.+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "([^:]+):v(\\d+)", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "([^:]+):v(\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "([^/:]+):(\\d+)", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "([^/:]+):(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "([^/]+)/([^=]+)=(,*[^,].*)", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "([^/]+)/([^=]+)=(,*[^,].*)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "([^:]+):([^=]+)=(.*)", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "([^:]+):([^=]+)=(.*)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\w+)\\((\\w+)\\)", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\w+)\\((\\w+)\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(\\d+)\\.(\\d+)\\.(\\d)+", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(\\d+)\\.(\\d+)\\.(\\d)+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(.+) \\[([A-Z_, ]*)]", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(.+) \\[([A-Z_, ]*)]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(\\w+) key fingerprint is (.*)\\.\\s?",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(\\w+) key fingerprint is (.*)\\.\\s?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "([^.*]+)\\..+", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "([^.*]+)\\..+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2422usize,
        id: "d60ed0a081677ae1",
        pattern: "([\\p{Punct}&&[^;]]+\\w)",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/Functions.java",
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
        index: 2359usize,
        id: "9a00fed5554d1b04",
        pattern: "([A-Z\\d][^A-Z\\d]*)",
        engine: "Java Pattern",
        url: "https://github.com/mockito/mockito/blob/5a676bcd9ef9a10db46e1dc34e190eb46faa2687/mockito-core/src/main/java/org/mockito/internal/util/StringUtil.java",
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
        index: 2878usize,
        id: "5c90b6aec2823078",
        pattern: "(\\{([^{}]+)\\})",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/PathHelper.java",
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
        index: 2881usize,
        id: "1903669e8e80c614",
        pattern: "(\\{\\s*(\\d+)\\s*\\})",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/resources/account/AccountConsole.java",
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
        index: 2722usize,
        id: "15c7b88d24c8ba9f",
        pattern: "(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/qjournal/server/JNStorage.java",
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
        index: 2471usize,
        id: "453f8a96c35f0c55",
        pattern: "([^,]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/OptionMulti.java",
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
        index: 734usize,
        id: "aeda21c229bf6dcc",
        pattern: "(.{64})",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/util/Pem.java",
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
        index: 1378usize,
        id: "5e60180a204bdd01",
        pattern: "(?<win>([^:]+:[^:]+)):(?<java>[^:]+):",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 2765usize,
        id: "7cd587f546945cad",
        pattern: "(\\d+\\.\\d+\\.\\d+),(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/ReleaseVersions.java",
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
        index: 664usize,
        id: "f20e61cf6943dded",
        pattern: "(.*:)([\\d.]+)(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/lombok/src/main/java/de/plushnikov/intellij/plugin/Version.java",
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
        index: 1710usize,
        id: "865ac5624b322f18",
        pattern: "(?s)(?<before>.*style=\")(?<style>[^\"]*)(?<after>\".*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/fixuppandoc/Main.java",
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
        index: 2674usize,
        id: "f37e65e8365d12ce",
        pattern: "(\\S[ \\t\\x0B\\f\\r]+)(at\\s+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 3226usize,
        id: "e5df871ded35c9b7",
        pattern: "(update site\\s+).*?(\\s+Path)",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/UpdateSite.java",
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
        index: 3057usize,
        id: "460ffe1c82a7fe99",
        pattern: "(file:/.+/)WEB-INF/lib/classes[.]jar",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 3032usize,
        id: "06cd7ded43bba7b3",
        pattern: "(content=\"[^\"]*)(\")",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/fixuppandoc/Main.java",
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
        index: 1356usize,
        id: "ef30551e0eb107a9",
        pattern: "(?<scheme>[\\w]+)[ ]+(?<token>[-_~+/\\.a-zA-Z0-9]+([=]*))",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/security/oauthbearer/internals/OAuthBearerClientInitialResponse.java",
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
        index: 2865usize,
        id: "619cd85992663e63",
        pattern: "(\\w+)\\s*:\\s*([\\w]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-impl/src/main/java/org/apache/maven/impl/cache/CacheSelectorParser.java",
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
        index: 715usize,
        id: "0e1b0bf635c00942",
        pattern: "(.+)\\s([0-9]+):([0-9a-f]+).*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/hg4idea/src/org/zmlx/hg4idea/command/HgBranchesCommand.java",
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
        index: 2861usize,
        id: "7bde9f2a1a6e837e",
        pattern: "(\\w+)[\\p{Punct}\\s](\\w+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/shared/src/com/intellij/vcs/log/util/VcsUserUtil.java",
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
        index: 2484usize,
        id: "38f3d647b3ef4bce",
        pattern: "([^/]+)=(,*[^,].*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
        index: 2499usize,
        id: "6431d552f841ebdc",
        pattern: "([^=]+)=(,*[^,].*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
        index: 2485usize,
        id: "0a7eedf01447c442",
        pattern: "([^/]+)=([^/]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-common/src/main/java/org/apache/flink/table/utils/PartitionPathUtils.java",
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
        index: 706usize,
        id: "2a1b1d71ea1e0c5f",
        pattern: "(.+)\\.(.+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/SettingsCommandUser.java",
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
        index: 2494usize,
        id: "a2b2885e14713b29",
        pattern: "([^:]+):v(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/quarkus/runtime/src/main/java/org/keycloak/quarkus/runtime/configuration/mappers/FeaturePropertyMappers.java",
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
        index: 2478usize,
        id: "b495b245758c3f2c",
        pattern: "([^/:]+):(\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/KeycloakUriBuilder.java",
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
        index: 2483usize,
        id: "e36b1e70767ff9fa",
        pattern: "([^/]+)/([^=]+)=(,*[^,].*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
        index: 2493usize,
        id: "b6d8554bd116a14e",
        pattern: "([^:]+):([^=]+)=(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/kotlin/blob/53616838930b578c1df97c3ebc072ce48a89776b/libraries/tools/kotlin-maven-plugin/src/main/java/org/jetbrains/kotlin/maven/KotlinCompileMojoBase.java",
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
        index: 2862usize,
        id: "d29ef59f62786bac",
        pattern: "(\\w+)\\((\\w+)\\)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/server/common/HdfsServerConstants.java",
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
        index: 2742usize,
        id: "56e751bccdcd85fb",
        pattern: "(\\d+)\\.(\\d+)\\.(\\d)+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/ReferenceDocs.java",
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
        index: 698usize,
        id: "b80ba0c62689ab8d",
        pattern: "(.+) \\[([A-Z_, ]*)]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 2852usize,
        id: "63eb26e7c0a09c72",
        pattern: "(\\w+) key fingerprint is (.*)\\.\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalSshModule.java",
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
        index: 2474usize,
        id: "73c49018322c5110",
        pattern: "([^.*]+)\\..+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/impl/MetricsConfig.java",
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
    fn setup_native_d60ed0a081677ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D60ED0A081677AE1,
        GROUP_NAME,
        "count_java_p_punct_w_d60ed0a081677ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d60ed0a081677ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d60ed0a081677ae1)]
    fn native_d60ed0a081677ae1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d60ed0a081677ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d60ed0a081677ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D60ED0A081677AE1,
        GROUP_NAME,
        "count_rust_p_punct_w_d60ed0a081677ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d60ed0a081677ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d60ed0a081677ae1)]
    fn rust_d60ed0a081677ae1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d60ed0a081677ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d60ed0a081677ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D60ED0A081677AE1,
        GROUP_NAME,
        "count_rust_p_punct_w_d60ed0a081677ae1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d60ed0a081677ae1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d60ed0a081677ae1)]
    fn reference_d60ed0a081677ae1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d60ed0a081677ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a00fed5554d1b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A00FED5554D1B04,
        GROUP_NAME,
        "count_java_a_z_d_a_9a00fed5554d1b04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a00fed5554d1b04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a00fed5554d1b04)]
    fn native_9a00fed5554d1b04(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a00fed5554d1b04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a00fed5554d1b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A00FED5554D1B04,
        GROUP_NAME,
        "count_rust_a_z_d_a_9a00fed5554d1b04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a00fed5554d1b04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a00fed5554d1b04)]
    fn rust_9a00fed5554d1b04(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a00fed5554d1b04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a00fed5554d1b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A00FED5554D1B04,
        GROUP_NAME,
        "count_rust_a_z_d_a_9a00fed5554d1b04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a00fed5554d1b04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a00fed5554d1b04)]
    fn reference_9a00fed5554d1b04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a00fed5554d1b04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c90b6aec2823078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C90B6AEC2823078,
        GROUP_NAME,
        "count_rust_pattern_5c90b6aec2823078"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c90b6aec2823078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c90b6aec2823078)]
    fn rust_5c90b6aec2823078(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c90b6aec2823078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c90b6aec2823078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C90B6AEC2823078,
        GROUP_NAME,
        "count_rust_pattern_5c90b6aec2823078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c90b6aec2823078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c90b6aec2823078)]
    fn reference_5c90b6aec2823078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c90b6aec2823078"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1903669e8e80c614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1903669E8E80C614,
        GROUP_NAME,
        "count_java_s_d_s_1903669e8e80c614"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1903669e8e80c614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1903669e8e80c614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1903669e8e80c614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1903669e8e80c614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1903669e8e80c614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1903669e8e80c614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1903669e8e80c614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1903669e8e80c614)]
    #[bench::space_run(args = (8usize), setup = setup_native_1903669e8e80c614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1903669e8e80c614)]
    #[bench::alternating(args = (10usize), setup = setup_native_1903669e8e80c614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1903669e8e80c614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1903669e8e80c614)]
    fn native_1903669e8e80c614(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1903669e8e80c614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1903669e8e80c614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1903669E8E80C614, GROUP_NAME, "count_rust_s_d_s_1903669e8e80c614")]
    #[bench::empty(args = (0usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1903669e8e80c614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1903669e8e80c614)]
    fn rust_1903669e8e80c614(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1903669e8e80c614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1903669e8e80c614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1903669E8E80C614,
        GROUP_NAME,
        "count_rust_s_d_s_1903669e8e80c614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1903669e8e80c614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1903669e8e80c614)]
    fn reference_1903669e8e80c614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1903669e8e80c614"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15c7b88d24c8ba9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_15C7B88D24C8BA9F, GROUP_NAME, "count_java_d_15c7b88d24c8ba9f")]
    #[bench::empty(args = (0usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15c7b88d24c8ba9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15c7b88d24c8ba9f)]
    fn native_15c7b88d24c8ba9f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15c7b88d24c8ba9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15c7b88d24c8ba9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_15C7B88D24C8BA9F, GROUP_NAME, "count_rust_d_15c7b88d24c8ba9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15c7b88d24c8ba9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15c7b88d24c8ba9f)]
    fn rust_15c7b88d24c8ba9f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15c7b88d24c8ba9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15c7b88d24c8ba9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15C7B88D24C8BA9F,
        GROUP_NAME,
        "count_rust_d_15c7b88d24c8ba9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15c7b88d24c8ba9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15c7b88d24c8ba9f)]
    fn reference_15c7b88d24c8ba9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15c7b88d24c8ba9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_453f8a96c35f0c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_453F8A96C35F0C55,
        GROUP_NAME,
        "count_rust_pattern_453f8a96c35f0c55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_453f8a96c35f0c55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_453f8a96c35f0c55)]
    fn rust_453f8a96c35f0c55(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_453f8a96c35f0c55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_453f8a96c35f0c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_453F8A96C35F0C55,
        GROUP_NAME,
        "count_rust_pattern_453f8a96c35f0c55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_453f8a96c35f0c55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_453f8a96c35f0c55)]
    fn reference_453f8a96c35f0c55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_453f8a96c35f0c55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aeda21c229bf6dcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AEDA21C229BF6DCC, GROUP_NAME, "count_java_64_aeda21c229bf6dcc")]
    #[bench::empty(args = (0usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aeda21c229bf6dcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aeda21c229bf6dcc)]
    fn native_aeda21c229bf6dcc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aeda21c229bf6dcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeda21c229bf6dcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AEDA21C229BF6DCC, GROUP_NAME, "count_rust_64_aeda21c229bf6dcc")]
    #[bench::empty(args = (0usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeda21c229bf6dcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeda21c229bf6dcc)]
    fn rust_aeda21c229bf6dcc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeda21c229bf6dcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeda21c229bf6dcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEDA21C229BF6DCC,
        GROUP_NAME,
        "count_rust_64_aeda21c229bf6dcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeda21c229bf6dcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeda21c229bf6dcc)]
    fn reference_aeda21c229bf6dcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeda21c229bf6dcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e60180a204bdd01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E60180A204BDD01,
        GROUP_NAME,
        "count_rust_win_java_5e60180a204bdd01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e60180a204bdd01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e60180a204bdd01)]
    fn rust_5e60180a204bdd01(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e60180a204bdd01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e60180a204bdd01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E60180A204BDD01,
        GROUP_NAME,
        "count_rust_win_java_5e60180a204bdd01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e60180a204bdd01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e60180a204bdd01)]
    fn reference_5e60180a204bdd01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e60180a204bdd01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cd587f546945cad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CD587F546945CAD,
        GROUP_NAME,
        "count_java_d_d_d_d_7cd587f546945cad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cd587f546945cad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cd587f546945cad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cd587f546945cad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cd587f546945cad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cd587f546945cad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cd587f546945cad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cd587f546945cad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cd587f546945cad)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cd587f546945cad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cd587f546945cad)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cd587f546945cad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cd587f546945cad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cd587f546945cad)]
    fn native_7cd587f546945cad(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cd587f546945cad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cd587f546945cad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CD587F546945CAD,
        GROUP_NAME,
        "count_rust_d_d_d_d_7cd587f546945cad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cd587f546945cad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cd587f546945cad)]
    fn rust_7cd587f546945cad(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cd587f546945cad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cd587f546945cad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CD587F546945CAD,
        GROUP_NAME,
        "count_rust_d_d_d_d_7cd587f546945cad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cd587f546945cad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cd587f546945cad)]
    fn reference_7cd587f546945cad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cd587f546945cad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f20e61cf6943dded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F20E61CF6943DDED, GROUP_NAME, "count_java_d_f20e61cf6943dded")]
    #[bench::empty(args = (0usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::space_run(args = (8usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::alternating(args = (10usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f20e61cf6943dded)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f20e61cf6943dded)]
    fn native_f20e61cf6943dded(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f20e61cf6943dded"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f20e61cf6943dded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F20E61CF6943DDED, GROUP_NAME, "count_rust_d_f20e61cf6943dded")]
    #[bench::empty(args = (0usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f20e61cf6943dded)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f20e61cf6943dded)]
    fn rust_f20e61cf6943dded(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f20e61cf6943dded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f20e61cf6943dded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F20E61CF6943DDED,
        GROUP_NAME,
        "count_rust_d_f20e61cf6943dded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f20e61cf6943dded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f20e61cf6943dded)]
    fn reference_f20e61cf6943dded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f20e61cf6943dded"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_865ac5624b322f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_865AC5624B322F18,
        GROUP_NAME,
        "count_rust_s_before_style_style_865ac5624b322f18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_865ac5624b322f18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_865ac5624b322f18)]
    fn rust_865ac5624b322f18(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_865ac5624b322f18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_865ac5624b322f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_865AC5624B322F18,
        GROUP_NAME,
        "count_rust_s_before_style_style_865ac5624b322f18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_865ac5624b322f18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_865ac5624b322f18)]
    fn reference_865ac5624b322f18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_865ac5624b322f18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f37e65e8365d12ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F37E65E8365D12CE,
        GROUP_NAME,
        "count_java_s_t_x0b_f_f37e65e8365d12ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f37e65e8365d12ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f37e65e8365d12ce)]
    fn native_f37e65e8365d12ce(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f37e65e8365d12ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f37e65e8365d12ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F37E65E8365D12CE,
        GROUP_NAME,
        "count_rust_s_t_x0b_f_f37e65e8365d12ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f37e65e8365d12ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f37e65e8365d12ce)]
    fn rust_f37e65e8365d12ce(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f37e65e8365d12ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f37e65e8365d12ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F37E65E8365D12CE,
        GROUP_NAME,
        "count_rust_s_t_x0b_f_f37e65e8365d12ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f37e65e8365d12ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f37e65e8365d12ce)]
    fn reference_f37e65e8365d12ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f37e65e8365d12ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5df871ded35c9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5DF871DED35C9B7,
        GROUP_NAME,
        "count_java_update_site_s_s_e5df871ded35c9b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5df871ded35c9b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5df871ded35c9b7)]
    fn native_e5df871ded35c9b7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5df871ded35c9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5df871ded35c9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5DF871DED35C9B7,
        GROUP_NAME,
        "count_rust_update_site_s_s_e5df871ded35c9b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5df871ded35c9b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5df871ded35c9b7)]
    fn rust_e5df871ded35c9b7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5df871ded35c9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5df871ded35c9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5DF871DED35C9B7,
        GROUP_NAME,
        "count_rust_update_site_s_s_e5df871ded35c9b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5df871ded35c9b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5df871ded35c9b7)]
    fn reference_e5df871ded35c9b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5df871ded35c9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_460ffe1c82a7fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_460FFE1C82A7FE99,
        GROUP_NAME,
        "count_java_file_web_inf_lib_460ffe1c82a7fe99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::space_run(args = (8usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::alternating(args = (10usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_460ffe1c82a7fe99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_460ffe1c82a7fe99)]
    fn native_460ffe1c82a7fe99(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_460ffe1c82a7fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_460ffe1c82a7fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_460FFE1C82A7FE99,
        GROUP_NAME,
        "count_rust_file_web_inf_lib_460ffe1c82a7fe99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_460ffe1c82a7fe99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_460ffe1c82a7fe99)]
    fn rust_460ffe1c82a7fe99(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_460ffe1c82a7fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_460ffe1c82a7fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_460FFE1C82A7FE99,
        GROUP_NAME,
        "count_rust_file_web_inf_lib_460ffe1c82a7fe99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_460ffe1c82a7fe99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_460ffe1c82a7fe99)]
    fn reference_460ffe1c82a7fe99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_460ffe1c82a7fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06cd7ded43bba7b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06CD7DED43BBA7B3,
        GROUP_NAME,
        "count_rust_content_06cd7ded43bba7b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06cd7ded43bba7b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06cd7ded43bba7b3)]
    fn rust_06cd7ded43bba7b3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06cd7ded43bba7b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06cd7ded43bba7b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06CD7DED43BBA7B3,
        GROUP_NAME,
        "count_rust_content_06cd7ded43bba7b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06cd7ded43bba7b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06cd7ded43bba7b3)]
    fn reference_06cd7ded43bba7b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06cd7ded43bba7b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef30551e0eb107a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF30551E0EB107A9,
        GROUP_NAME,
        "count_java_scheme_w_token_a_ef30551e0eb107a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef30551e0eb107a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef30551e0eb107a9)]
    fn native_ef30551e0eb107a9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef30551e0eb107a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef30551e0eb107a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF30551E0EB107A9,
        GROUP_NAME,
        "count_rust_scheme_w_token_a_ef30551e0eb107a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef30551e0eb107a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef30551e0eb107a9)]
    fn rust_ef30551e0eb107a9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef30551e0eb107a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef30551e0eb107a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF30551E0EB107A9,
        GROUP_NAME,
        "count_rust_scheme_w_token_a_ef30551e0eb107a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef30551e0eb107a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef30551e0eb107a9)]
    fn reference_ef30551e0eb107a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef30551e0eb107a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_619cd85992663e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_619CD85992663E63,
        GROUP_NAME,
        "count_java_w_s_s_w_619cd85992663e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_619cd85992663e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_619cd85992663e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_619cd85992663e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_619cd85992663e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_619cd85992663e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_619cd85992663e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_619cd85992663e63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_619cd85992663e63)]
    #[bench::space_run(args = (8usize), setup = setup_native_619cd85992663e63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_619cd85992663e63)]
    #[bench::alternating(args = (10usize), setup = setup_native_619cd85992663e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_619cd85992663e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_619cd85992663e63)]
    fn native_619cd85992663e63(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_619cd85992663e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_619cd85992663e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_619CD85992663E63,
        GROUP_NAME,
        "count_rust_w_s_s_w_619cd85992663e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_619cd85992663e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_619cd85992663e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_619cd85992663e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_619cd85992663e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_619cd85992663e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_619cd85992663e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_619cd85992663e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_619cd85992663e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_619cd85992663e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_619cd85992663e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_619cd85992663e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_619cd85992663e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_619cd85992663e63)]
    fn rust_619cd85992663e63(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_619cd85992663e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_619cd85992663e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_619CD85992663E63,
        GROUP_NAME,
        "count_rust_w_s_s_w_619cd85992663e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_619cd85992663e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_619cd85992663e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_619cd85992663e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_619cd85992663e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_619cd85992663e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_619cd85992663e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_619cd85992663e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_619cd85992663e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_619cd85992663e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_619cd85992663e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_619cd85992663e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_619cd85992663e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_619cd85992663e63)]
    fn reference_619cd85992663e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_619cd85992663e63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e1b0bf635c00942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E1B0BF635C00942,
        GROUP_NAME,
        "count_java_s_0_9_0_0e1b0bf635c00942"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e1b0bf635c00942)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e1b0bf635c00942)]
    fn native_0e1b0bf635c00942(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e1b0bf635c00942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e1b0bf635c00942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E1B0BF635C00942,
        GROUP_NAME,
        "count_rust_s_0_9_0_0e1b0bf635c00942"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e1b0bf635c00942)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e1b0bf635c00942)]
    fn rust_0e1b0bf635c00942(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e1b0bf635c00942"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e1b0bf635c00942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E1B0BF635C00942,
        GROUP_NAME,
        "count_rust_s_0_9_0_0e1b0bf635c00942"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e1b0bf635c00942)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e1b0bf635c00942)]
    fn reference_0e1b0bf635c00942(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e1b0bf635c00942"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bde9f2a1a6e837e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BDE9F2A1A6E837E,
        GROUP_NAME,
        "count_java_w_p_punct_s_7bde9f2a1a6e837e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bde9f2a1a6e837e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bde9f2a1a6e837e)]
    fn native_7bde9f2a1a6e837e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bde9f2a1a6e837e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bde9f2a1a6e837e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BDE9F2A1A6E837E,
        GROUP_NAME,
        "count_rust_w_p_punct_s_7bde9f2a1a6e837e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bde9f2a1a6e837e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bde9f2a1a6e837e)]
    fn rust_7bde9f2a1a6e837e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bde9f2a1a6e837e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bde9f2a1a6e837e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDE9F2A1A6E837E,
        GROUP_NAME,
        "count_rust_w_p_punct_s_7bde9f2a1a6e837e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bde9f2a1a6e837e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bde9f2a1a6e837e)]
    fn reference_7bde9f2a1a6e837e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bde9f2a1a6e837e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38f3d647b3ef4bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38F3D647B3EF4BCE,
        GROUP_NAME,
        "count_java_pattern_38f3d647b3ef4bce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::space_run(args = (8usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::alternating(args = (10usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38f3d647b3ef4bce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38f3d647b3ef4bce)]
    fn native_38f3d647b3ef4bce(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38f3d647b3ef4bce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38f3d647b3ef4bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38F3D647B3EF4BCE,
        GROUP_NAME,
        "count_rust_pattern_38f3d647b3ef4bce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38f3d647b3ef4bce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38f3d647b3ef4bce)]
    fn rust_38f3d647b3ef4bce(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38f3d647b3ef4bce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38f3d647b3ef4bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38F3D647B3EF4BCE,
        GROUP_NAME,
        "count_rust_pattern_38f3d647b3ef4bce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38f3d647b3ef4bce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38f3d647b3ef4bce)]
    fn reference_38f3d647b3ef4bce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38f3d647b3ef4bce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6431d552f841ebdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6431D552F841EBDC,
        GROUP_NAME,
        "count_java_pattern_6431d552f841ebdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6431d552f841ebdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6431d552f841ebdc)]
    fn native_6431d552f841ebdc(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6431d552f841ebdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6431d552f841ebdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6431D552F841EBDC,
        GROUP_NAME,
        "count_rust_pattern_6431d552f841ebdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6431d552f841ebdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6431d552f841ebdc)]
    fn rust_6431d552f841ebdc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6431d552f841ebdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6431d552f841ebdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6431D552F841EBDC,
        GROUP_NAME,
        "count_rust_pattern_6431d552f841ebdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6431d552f841ebdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6431d552f841ebdc)]
    fn reference_6431d552f841ebdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6431d552f841ebdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a7eedf01447c442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A7EEDF01447C442,
        GROUP_NAME,
        "count_rust_pattern_0a7eedf01447c442"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a7eedf01447c442)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a7eedf01447c442)]
    fn rust_0a7eedf01447c442(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a7eedf01447c442"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a7eedf01447c442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A7EEDF01447C442,
        GROUP_NAME,
        "count_rust_pattern_0a7eedf01447c442"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a7eedf01447c442)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a7eedf01447c442)]
    fn reference_0a7eedf01447c442(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a7eedf01447c442"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a1b1d71ea1e0c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A1B1D71EA1E0C5F,
        GROUP_NAME,
        "count_java_pattern_2a1b1d71ea1e0c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a1b1d71ea1e0c5f)]
    fn native_2a1b1d71ea1e0c5f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a1b1d71ea1e0c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a1b1d71ea1e0c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A1B1D71EA1E0C5F,
        GROUP_NAME,
        "count_rust_pattern_2a1b1d71ea1e0c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a1b1d71ea1e0c5f)]
    fn rust_2a1b1d71ea1e0c5f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a1b1d71ea1e0c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a1b1d71ea1e0c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A1B1D71EA1E0C5F,
        GROUP_NAME,
        "count_rust_pattern_2a1b1d71ea1e0c5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a1b1d71ea1e0c5f)]
    fn reference_2a1b1d71ea1e0c5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a1b1d71ea1e0c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2b2885e14713b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A2B2885E14713B29, GROUP_NAME, "count_java_v_d_a2b2885e14713b29")]
    #[bench::empty(args = (0usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2b2885e14713b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2b2885e14713b29)]
    fn native_a2b2885e14713b29(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2b2885e14713b29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2b2885e14713b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A2B2885E14713B29, GROUP_NAME, "count_rust_v_d_a2b2885e14713b29")]
    #[bench::empty(args = (0usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2b2885e14713b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2b2885e14713b29)]
    fn rust_a2b2885e14713b29(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2b2885e14713b29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2b2885e14713b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2B2885E14713B29,
        GROUP_NAME,
        "count_rust_v_d_a2b2885e14713b29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2b2885e14713b29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2b2885e14713b29)]
    fn reference_a2b2885e14713b29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2b2885e14713b29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b495b245758c3f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B495B245758C3F2C, GROUP_NAME, "count_java_d_b495b245758c3f2c")]
    #[bench::empty(args = (0usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b495b245758c3f2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b495b245758c3f2c)]
    fn native_b495b245758c3f2c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b495b245758c3f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b495b245758c3f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B495B245758C3F2C, GROUP_NAME, "count_rust_d_b495b245758c3f2c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b495b245758c3f2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b495b245758c3f2c)]
    fn rust_b495b245758c3f2c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b495b245758c3f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b495b245758c3f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B495B245758C3F2C,
        GROUP_NAME,
        "count_rust_d_b495b245758c3f2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b495b245758c3f2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b495b245758c3f2c)]
    fn reference_b495b245758c3f2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b495b245758c3f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e36b1e70767ff9fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E36B1E70767FF9FA,
        GROUP_NAME,
        "count_java_pattern_e36b1e70767ff9fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e36b1e70767ff9fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e36b1e70767ff9fa)]
    fn native_e36b1e70767ff9fa(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e36b1e70767ff9fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e36b1e70767ff9fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E36B1E70767FF9FA,
        GROUP_NAME,
        "count_rust_pattern_e36b1e70767ff9fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e36b1e70767ff9fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e36b1e70767ff9fa)]
    fn rust_e36b1e70767ff9fa(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e36b1e70767ff9fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e36b1e70767ff9fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E36B1E70767FF9FA,
        GROUP_NAME,
        "count_rust_pattern_e36b1e70767ff9fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e36b1e70767ff9fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e36b1e70767ff9fa)]
    fn reference_e36b1e70767ff9fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e36b1e70767ff9fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6d8554bd116a14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6D8554BD116A14E,
        GROUP_NAME,
        "count_java_pattern_b6d8554bd116a14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6d8554bd116a14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6d8554bd116a14e)]
    fn native_b6d8554bd116a14e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6d8554bd116a14e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6d8554bd116a14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6D8554BD116A14E,
        GROUP_NAME,
        "count_rust_pattern_b6d8554bd116a14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6d8554bd116a14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6d8554bd116a14e)]
    fn rust_b6d8554bd116a14e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6d8554bd116a14e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6d8554bd116a14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6D8554BD116A14E,
        GROUP_NAME,
        "count_rust_pattern_b6d8554bd116a14e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6d8554bd116a14e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6d8554bd116a14e)]
    fn reference_b6d8554bd116a14e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6d8554bd116a14e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d29ef59f62786bac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D29EF59F62786BAC, GROUP_NAME, "count_java_w_w_d29ef59f62786bac")]
    #[bench::empty(args = (0usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::space_run(args = (8usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::alternating(args = (10usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d29ef59f62786bac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d29ef59f62786bac)]
    fn native_d29ef59f62786bac(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d29ef59f62786bac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d29ef59f62786bac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D29EF59F62786BAC, GROUP_NAME, "count_rust_w_w_d29ef59f62786bac")]
    #[bench::empty(args = (0usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d29ef59f62786bac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d29ef59f62786bac)]
    fn rust_d29ef59f62786bac(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d29ef59f62786bac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d29ef59f62786bac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D29EF59F62786BAC,
        GROUP_NAME,
        "count_rust_w_w_d29ef59f62786bac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d29ef59f62786bac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d29ef59f62786bac)]
    fn reference_d29ef59f62786bac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d29ef59f62786bac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56e751bccdcd85fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56E751BCCDCD85FB,
        GROUP_NAME,
        "count_java_d_d_d_56e751bccdcd85fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56e751bccdcd85fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56e751bccdcd85fb)]
    fn native_56e751bccdcd85fb(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56e751bccdcd85fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56e751bccdcd85fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56E751BCCDCD85FB, GROUP_NAME, "count_rust_d_d_d_56e751bccdcd85fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56e751bccdcd85fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56e751bccdcd85fb)]
    fn rust_56e751bccdcd85fb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56e751bccdcd85fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56e751bccdcd85fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56E751BCCDCD85FB,
        GROUP_NAME,
        "count_rust_d_d_d_56e751bccdcd85fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56e751bccdcd85fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56e751bccdcd85fb)]
    fn reference_56e751bccdcd85fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56e751bccdcd85fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b80ba0c62689ab8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B80BA0C62689AB8D, GROUP_NAME, "count_java_a_z_b80ba0c62689ab8d")]
    #[bench::empty(args = (0usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b80ba0c62689ab8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b80ba0c62689ab8d)]
    fn native_b80ba0c62689ab8d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b80ba0c62689ab8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b80ba0c62689ab8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B80BA0C62689AB8D, GROUP_NAME, "count_rust_a_z_b80ba0c62689ab8d")]
    #[bench::empty(args = (0usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b80ba0c62689ab8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b80ba0c62689ab8d)]
    fn rust_b80ba0c62689ab8d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b80ba0c62689ab8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b80ba0c62689ab8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B80BA0C62689AB8D,
        GROUP_NAME,
        "count_rust_a_z_b80ba0c62689ab8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b80ba0c62689ab8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b80ba0c62689ab8d)]
    fn reference_b80ba0c62689ab8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b80ba0c62689ab8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63eb26e7c0a09c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63EB26E7C0A09C72,
        GROUP_NAME,
        "count_java_w_key_fingerprint_is_63eb26e7c0a09c72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::space_run(args = (8usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::alternating(args = (10usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63eb26e7c0a09c72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63eb26e7c0a09c72)]
    fn native_63eb26e7c0a09c72(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63eb26e7c0a09c72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63eb26e7c0a09c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63EB26E7C0A09C72,
        GROUP_NAME,
        "count_rust_w_key_fingerprint_is_63eb26e7c0a09c72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63eb26e7c0a09c72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63eb26e7c0a09c72)]
    fn rust_63eb26e7c0a09c72(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63eb26e7c0a09c72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63eb26e7c0a09c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63EB26E7C0A09C72,
        GROUP_NAME,
        "count_rust_w_key_fingerprint_is_63eb26e7c0a09c72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63eb26e7c0a09c72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63eb26e7c0a09c72)]
    fn reference_63eb26e7c0a09c72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63eb26e7c0a09c72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73c49018322c5110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73C49018322C5110,
        GROUP_NAME,
        "count_java_pattern_73c49018322c5110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73c49018322c5110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73c49018322c5110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73c49018322c5110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73c49018322c5110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73c49018322c5110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73c49018322c5110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73c49018322c5110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73c49018322c5110)]
    #[bench::space_run(args = (8usize), setup = setup_native_73c49018322c5110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73c49018322c5110)]
    #[bench::alternating(args = (10usize), setup = setup_native_73c49018322c5110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73c49018322c5110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73c49018322c5110)]
    fn native_73c49018322c5110(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73c49018322c5110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73c49018322c5110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73C49018322C5110,
        GROUP_NAME,
        "count_rust_pattern_73c49018322c5110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73c49018322c5110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73c49018322c5110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73c49018322c5110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73c49018322c5110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73c49018322c5110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73c49018322c5110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73c49018322c5110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73c49018322c5110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73c49018322c5110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73c49018322c5110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73c49018322c5110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73c49018322c5110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73c49018322c5110)]
    fn rust_73c49018322c5110(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73c49018322c5110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73c49018322c5110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73C49018322C5110,
        GROUP_NAME,
        "count_rust_pattern_73c49018322c5110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73c49018322c5110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73c49018322c5110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73c49018322c5110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73c49018322c5110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73c49018322c5110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73c49018322c5110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73c49018322c5110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73c49018322c5110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73c49018322c5110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73c49018322c5110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73c49018322c5110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73c49018322c5110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73c49018322c5110)]
    fn reference_73c49018322c5110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73c49018322c5110"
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
                criterion::BenchmarkId::new(NATIVE_D60ED0A081677AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d60ed0a081677ae1(regime);
                    bencher.iter(|| native_d60ed0a081677ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D60ED0A081677AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d60ed0a081677ae1(regime);
                    bencher.iter(|| rust_d60ed0a081677ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D60ED0A081677AE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d60ed0a081677ae1(regime);
                    bencher.iter(|| reference_d60ed0a081677ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A00FED5554D1B04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a00fed5554d1b04(regime);
                    bencher.iter(|| native_9a00fed5554d1b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A00FED5554D1B04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a00fed5554d1b04(regime);
                    bencher.iter(|| rust_9a00fed5554d1b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A00FED5554D1B04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a00fed5554d1b04(regime);
                    bencher.iter(|| reference_9a00fed5554d1b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C90B6AEC2823078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c90b6aec2823078(regime);
                    bencher.iter(|| rust_5c90b6aec2823078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C90B6AEC2823078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c90b6aec2823078(regime);
                    bencher.iter(|| reference_5c90b6aec2823078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1903669E8E80C614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1903669e8e80c614(regime);
                    bencher.iter(|| native_1903669e8e80c614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1903669E8E80C614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1903669e8e80c614(regime);
                    bencher.iter(|| rust_1903669e8e80c614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1903669E8E80C614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1903669e8e80c614(regime);
                    bencher.iter(|| reference_1903669e8e80c614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15C7B88D24C8BA9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15c7b88d24c8ba9f(regime);
                    bencher.iter(|| native_15c7b88d24c8ba9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15C7B88D24C8BA9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15c7b88d24c8ba9f(regime);
                    bencher.iter(|| rust_15c7b88d24c8ba9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15C7B88D24C8BA9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15c7b88d24c8ba9f(regime);
                    bencher.iter(|| reference_15c7b88d24c8ba9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_453F8A96C35F0C55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_453f8a96c35f0c55(regime);
                    bencher.iter(|| rust_453f8a96c35f0c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_453F8A96C35F0C55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_453f8a96c35f0c55(regime);
                    bencher.iter(|| reference_453f8a96c35f0c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEDA21C229BF6DCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aeda21c229bf6dcc(regime);
                    bencher.iter(|| native_aeda21c229bf6dcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEDA21C229BF6DCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeda21c229bf6dcc(regime);
                    bencher.iter(|| rust_aeda21c229bf6dcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEDA21C229BF6DCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeda21c229bf6dcc(regime);
                    bencher.iter(|| reference_aeda21c229bf6dcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E60180A204BDD01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e60180a204bdd01(regime);
                    bencher.iter(|| rust_5e60180a204bdd01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E60180A204BDD01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e60180a204bdd01(regime);
                    bencher.iter(|| reference_5e60180a204bdd01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CD587F546945CAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cd587f546945cad(regime);
                    bencher.iter(|| native_7cd587f546945cad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CD587F546945CAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cd587f546945cad(regime);
                    bencher.iter(|| rust_7cd587f546945cad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CD587F546945CAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cd587f546945cad(regime);
                    bencher.iter(|| reference_7cd587f546945cad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F20E61CF6943DDED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f20e61cf6943dded(regime);
                    bencher.iter(|| native_f20e61cf6943dded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F20E61CF6943DDED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f20e61cf6943dded(regime);
                    bencher.iter(|| rust_f20e61cf6943dded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F20E61CF6943DDED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f20e61cf6943dded(regime);
                    bencher.iter(|| reference_f20e61cf6943dded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_865AC5624B322F18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_865ac5624b322f18(regime);
                    bencher.iter(|| rust_865ac5624b322f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_865AC5624B322F18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_865ac5624b322f18(regime);
                    bencher.iter(|| reference_865ac5624b322f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F37E65E8365D12CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f37e65e8365d12ce(regime);
                    bencher.iter(|| native_f37e65e8365d12ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F37E65E8365D12CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f37e65e8365d12ce(regime);
                    bencher.iter(|| rust_f37e65e8365d12ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F37E65E8365D12CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f37e65e8365d12ce(regime);
                    bencher.iter(|| reference_f37e65e8365d12ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5DF871DED35C9B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5df871ded35c9b7(regime);
                    bencher.iter(|| native_e5df871ded35c9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5DF871DED35C9B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5df871ded35c9b7(regime);
                    bencher.iter(|| rust_e5df871ded35c9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5DF871DED35C9B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5df871ded35c9b7(regime);
                    bencher.iter(|| reference_e5df871ded35c9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_460FFE1C82A7FE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_460ffe1c82a7fe99(regime);
                    bencher.iter(|| native_460ffe1c82a7fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_460FFE1C82A7FE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_460ffe1c82a7fe99(regime);
                    bencher.iter(|| rust_460ffe1c82a7fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_460FFE1C82A7FE99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_460ffe1c82a7fe99(regime);
                    bencher.iter(|| reference_460ffe1c82a7fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06CD7DED43BBA7B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06cd7ded43bba7b3(regime);
                    bencher.iter(|| rust_06cd7ded43bba7b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06CD7DED43BBA7B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06cd7ded43bba7b3(regime);
                    bencher.iter(|| reference_06cd7ded43bba7b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF30551E0EB107A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef30551e0eb107a9(regime);
                    bencher.iter(|| native_ef30551e0eb107a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF30551E0EB107A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef30551e0eb107a9(regime);
                    bencher.iter(|| rust_ef30551e0eb107a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF30551E0EB107A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef30551e0eb107a9(regime);
                    bencher.iter(|| reference_ef30551e0eb107a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_619CD85992663E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_619cd85992663e63(regime);
                    bencher.iter(|| native_619cd85992663e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_619CD85992663E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_619cd85992663e63(regime);
                    bencher.iter(|| rust_619cd85992663e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_619CD85992663E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_619cd85992663e63(regime);
                    bencher.iter(|| reference_619cd85992663e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E1B0BF635C00942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e1b0bf635c00942(regime);
                    bencher.iter(|| native_0e1b0bf635c00942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E1B0BF635C00942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e1b0bf635c00942(regime);
                    bencher.iter(|| rust_0e1b0bf635c00942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E1B0BF635C00942.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e1b0bf635c00942(regime);
                    bencher.iter(|| reference_0e1b0bf635c00942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BDE9F2A1A6E837E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bde9f2a1a6e837e(regime);
                    bencher.iter(|| native_7bde9f2a1a6e837e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BDE9F2A1A6E837E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bde9f2a1a6e837e(regime);
                    bencher.iter(|| rust_7bde9f2a1a6e837e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDE9F2A1A6E837E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bde9f2a1a6e837e(regime);
                    bencher.iter(|| reference_7bde9f2a1a6e837e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38F3D647B3EF4BCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38f3d647b3ef4bce(regime);
                    bencher.iter(|| native_38f3d647b3ef4bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38F3D647B3EF4BCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38f3d647b3ef4bce(regime);
                    bencher.iter(|| rust_38f3d647b3ef4bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38F3D647B3EF4BCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38f3d647b3ef4bce(regime);
                    bencher.iter(|| reference_38f3d647b3ef4bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6431D552F841EBDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6431d552f841ebdc(regime);
                    bencher.iter(|| native_6431d552f841ebdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6431D552F841EBDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6431d552f841ebdc(regime);
                    bencher.iter(|| rust_6431d552f841ebdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6431D552F841EBDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6431d552f841ebdc(regime);
                    bencher.iter(|| reference_6431d552f841ebdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A7EEDF01447C442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a7eedf01447c442(regime);
                    bencher.iter(|| rust_0a7eedf01447c442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A7EEDF01447C442.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a7eedf01447c442(regime);
                    bencher.iter(|| reference_0a7eedf01447c442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A1B1D71EA1E0C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a1b1d71ea1e0c5f(regime);
                    bencher.iter(|| native_2a1b1d71ea1e0c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A1B1D71EA1E0C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a1b1d71ea1e0c5f(regime);
                    bencher.iter(|| rust_2a1b1d71ea1e0c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A1B1D71EA1E0C5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a1b1d71ea1e0c5f(regime);
                    bencher.iter(|| reference_2a1b1d71ea1e0c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2B2885E14713B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2b2885e14713b29(regime);
                    bencher.iter(|| native_a2b2885e14713b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2B2885E14713B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2b2885e14713b29(regime);
                    bencher.iter(|| rust_a2b2885e14713b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2B2885E14713B29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2b2885e14713b29(regime);
                    bencher.iter(|| reference_a2b2885e14713b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B495B245758C3F2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b495b245758c3f2c(regime);
                    bencher.iter(|| native_b495b245758c3f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B495B245758C3F2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b495b245758c3f2c(regime);
                    bencher.iter(|| rust_b495b245758c3f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B495B245758C3F2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b495b245758c3f2c(regime);
                    bencher.iter(|| reference_b495b245758c3f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E36B1E70767FF9FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e36b1e70767ff9fa(regime);
                    bencher.iter(|| native_e36b1e70767ff9fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E36B1E70767FF9FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e36b1e70767ff9fa(regime);
                    bencher.iter(|| rust_e36b1e70767ff9fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E36B1E70767FF9FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e36b1e70767ff9fa(regime);
                    bencher.iter(|| reference_e36b1e70767ff9fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6D8554BD116A14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6d8554bd116a14e(regime);
                    bencher.iter(|| native_b6d8554bd116a14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6D8554BD116A14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6d8554bd116a14e(regime);
                    bencher.iter(|| rust_b6d8554bd116a14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6D8554BD116A14E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6d8554bd116a14e(regime);
                    bencher.iter(|| reference_b6d8554bd116a14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D29EF59F62786BAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d29ef59f62786bac(regime);
                    bencher.iter(|| native_d29ef59f62786bac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D29EF59F62786BAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d29ef59f62786bac(regime);
                    bencher.iter(|| rust_d29ef59f62786bac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D29EF59F62786BAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d29ef59f62786bac(regime);
                    bencher.iter(|| reference_d29ef59f62786bac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56E751BCCDCD85FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56e751bccdcd85fb(regime);
                    bencher.iter(|| native_56e751bccdcd85fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56E751BCCDCD85FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56e751bccdcd85fb(regime);
                    bencher.iter(|| rust_56e751bccdcd85fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56E751BCCDCD85FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56e751bccdcd85fb(regime);
                    bencher.iter(|| reference_56e751bccdcd85fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B80BA0C62689AB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b80ba0c62689ab8d(regime);
                    bencher.iter(|| native_b80ba0c62689ab8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B80BA0C62689AB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b80ba0c62689ab8d(regime);
                    bencher.iter(|| rust_b80ba0c62689ab8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B80BA0C62689AB8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b80ba0c62689ab8d(regime);
                    bencher.iter(|| reference_b80ba0c62689ab8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63EB26E7C0A09C72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63eb26e7c0a09c72(regime);
                    bencher.iter(|| native_63eb26e7c0a09c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63EB26E7C0A09C72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63eb26e7c0a09c72(regime);
                    bencher.iter(|| rust_63eb26e7c0a09c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63EB26E7C0A09C72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63eb26e7c0a09c72(regime);
                    bencher.iter(|| reference_63eb26e7c0a09c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73C49018322C5110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73c49018322c5110(regime);
                    bencher.iter(|| native_73c49018322c5110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73C49018322C5110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73c49018322c5110(regime);
                    bencher.iter(|| rust_73c49018322c5110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73C49018322C5110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73c49018322c5110(regime);
                    bencher.iter(|| reference_73c49018322c5110(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D60ED0A081677AE1 , RUST_D60ED0A081677AE1 , REFERENCE_D60ED0A081677AE1 , NATIVE_9A00FED5554D1B04 , RUST_9A00FED5554D1B04 , REFERENCE_9A00FED5554D1B04 , RUST_5C90B6AEC2823078 , REFERENCE_5C90B6AEC2823078 , NATIVE_1903669E8E80C614 , RUST_1903669E8E80C614 , REFERENCE_1903669E8E80C614 , NATIVE_15C7B88D24C8BA9F , RUST_15C7B88D24C8BA9F , REFERENCE_15C7B88D24C8BA9F , RUST_453F8A96C35F0C55 , REFERENCE_453F8A96C35F0C55 , NATIVE_AEDA21C229BF6DCC , RUST_AEDA21C229BF6DCC , REFERENCE_AEDA21C229BF6DCC , RUST_5E60180A204BDD01 , REFERENCE_5E60180A204BDD01 , NATIVE_7CD587F546945CAD , RUST_7CD587F546945CAD , REFERENCE_7CD587F546945CAD , NATIVE_F20E61CF6943DDED , RUST_F20E61CF6943DDED , REFERENCE_F20E61CF6943DDED , RUST_865AC5624B322F18 , REFERENCE_865AC5624B322F18 , NATIVE_F37E65E8365D12CE , RUST_F37E65E8365D12CE , REFERENCE_F37E65E8365D12CE , NATIVE_E5DF871DED35C9B7 , RUST_E5DF871DED35C9B7 , REFERENCE_E5DF871DED35C9B7 , NATIVE_460FFE1C82A7FE99 , RUST_460FFE1C82A7FE99 , REFERENCE_460FFE1C82A7FE99 , RUST_06CD7DED43BBA7B3 , REFERENCE_06CD7DED43BBA7B3 , NATIVE_EF30551E0EB107A9 , RUST_EF30551E0EB107A9 , REFERENCE_EF30551E0EB107A9 , NATIVE_619CD85992663E63 , RUST_619CD85992663E63 , REFERENCE_619CD85992663E63 , NATIVE_0E1B0BF635C00942 , RUST_0E1B0BF635C00942 , REFERENCE_0E1B0BF635C00942 , NATIVE_7BDE9F2A1A6E837E , RUST_7BDE9F2A1A6E837E , REFERENCE_7BDE9F2A1A6E837E , NATIVE_38F3D647B3EF4BCE , RUST_38F3D647B3EF4BCE , REFERENCE_38F3D647B3EF4BCE , NATIVE_6431D552F841EBDC , RUST_6431D552F841EBDC , REFERENCE_6431D552F841EBDC , RUST_0A7EEDF01447C442 , REFERENCE_0A7EEDF01447C442 , NATIVE_2A1B1D71EA1E0C5F , RUST_2A1B1D71EA1E0C5F , REFERENCE_2A1B1D71EA1E0C5F , NATIVE_A2B2885E14713B29 , RUST_A2B2885E14713B29 , REFERENCE_A2B2885E14713B29 , NATIVE_B495B245758C3F2C , RUST_B495B245758C3F2C , REFERENCE_B495B245758C3F2C , NATIVE_E36B1E70767FF9FA , RUST_E36B1E70767FF9FA , REFERENCE_E36B1E70767FF9FA , NATIVE_B6D8554BD116A14E , RUST_B6D8554BD116A14E , REFERENCE_B6D8554BD116A14E , NATIVE_D29EF59F62786BAC , RUST_D29EF59F62786BAC , REFERENCE_D29EF59F62786BAC , NATIVE_56E751BCCDCD85FB , RUST_56E751BCCDCD85FB , REFERENCE_56E751BCCDCD85FB , NATIVE_B80BA0C62689AB8D , RUST_B80BA0C62689AB8D , REFERENCE_B80BA0C62689AB8D , NATIVE_63EB26E7C0A09C72 , RUST_63EB26E7C0A09C72 , REFERENCE_63EB26E7C0A09C72 , NATIVE_73C49018322C5110 , RUST_73C49018322C5110 , REFERENCE_73C49018322C5110] , } , } ,);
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
