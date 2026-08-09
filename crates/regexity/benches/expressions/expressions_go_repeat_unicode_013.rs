//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_013";
regexity::regex!(Native0, "\"vramUsedBytes\"\\s*=\\s*(\\d+)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\"vramUsedBytes\"\\s*=\\s*(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "send\\s*\\[\\s*(\\S+)\\s+(\\d+)\\s*\\]",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "send\\s*\\[\\s*(\\S+)\\s+(\\d+)\\s*\\]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "distribute\\s*\\[\\s*(\\S+)\\s+\\d+\\s*\\]",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "distribute\\s*\\[\\s*(\\S+)\\s+\\d+\\s*\\]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "model_reasoning_effort\\s*=\\s*", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "model_reasoning_effort\\s*=\\s*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\$config\\s*\\[\\s*['\"]db['\"]\\s*\\]\\s*\\[\\s*['\"]",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\$config\\s*\\[\\s*['\"]db['\"]\\s*\\]\\s*\\[\\s*['\"]",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\[exit_code\\s*:\\s*-?\\d+\\]", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\[exit_code\\s*:\\s*-?\\d+\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "http(?:.*)://(?:.*)/vhds/(.+)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "http(?:.*)://(?:.*)/vhds/(.+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\"apiUrl\"\\s*:\\s*\"([^\"]+)\"", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\"apiUrl\"\\s*:\\s*\"([^\"]+)\"", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\"API_TOKEN\"\\s*:\\s*\"([^\"]+)\"", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\"API_TOKEN\"\\s*:\\s*\"([^\"]+)\"", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\.licenses\\s*=\\s*\\[(?P<licenses>.+)\\]",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\.licenses\\s*=\\s*\\[(?P<licenses>.+)\\]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "BUILTIN_TIME_ZONE_VERSION\\s*=\\s*\"([^\"]+)\"",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "BUILTIN_TIME_ZONE_VERSION\\s*=\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "<a class=\"result__snippet[^\"]*\"[^>]*>([\\s\\S]*?)</a>",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "<a class=\"result__snippet[^\"]*\"[^>]*>([\\s\\S]*?)</a>",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\"csrfToken\"\\s*:\\s*\"([^\"]*)\"", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\"csrfToken\"\\s*:\\s*\"([^\"]*)\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "InsertGameTx\\(\\s*tx\\s*,", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "InsertGameTx\\(\\s*tx\\s*,", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "!\\[[^\\]]*\\]\\([^)]*\\)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "!\\[[^\\]]*\\]\\([^)]*\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?s)Service created but refresh failed.*Could not read service.*partial Terraform state was saved",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?s)Service created but refresh failed.*Could not read service.*partial Terraform state was saved",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\[[^\\]]*\\]\\([^)]*\\)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\[[^\\]]*\\]\\([^)]*\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\"isLoggedIn\"\\s*:\\s*false", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\"isLoggedIn\"\\s*:\\s*false", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\{%\\s*raw\\s*%\\}\\s*(.*?)\\s*\\{%\\s*endraw\\s*%\\}",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\{%\\s*raw\\s*%\\}\\s*(.*?)\\s*\\{%\\s*endraw\\s*%\\}",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "<a[^>]*class=\"[^\"]*result__a[^\"]*\"[^>]*href=\"([^\"]+)\"[^>]*>([\\s\\S]*?)</a>",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "<a[^>]*class=\"[^\"]*result__a[^\"]*\"[^>]*href=\"([^\"]+)\"[^>]*>([\\s\\S]*?)</a>",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\"recaptchaV3PublicKey\"\\s*:\\s*\\{\\s*\"value\"\\s*:\\s*\"([^\"]+)\"",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\"recaptchaV3PublicKey\"\\s*:\\s*\\{\\s*\"value\"\\s*:\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?:Error): *([\\s\\S]*)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?:Error): *([\\s\\S]*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\}\\}([^'\"])?", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\}\\}([^'\"])?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\]\\]([^'\"])?", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\]\\]([^'\"])?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "USt[- ]?IdNr\\.?\\s*:?\\s*DE\\d{9}", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "USt[- ]?IdNr\\.?\\s*:?\\s*DE\\d{9}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "stty: .?standard input.?: Inappropriate ioctl for device\n",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "stty: .?standard input.?: Inappropriate ioctl for device\n",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "on:?[\\w-]+\\s*=\\s*\\{\\s*(\\w+)", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "on:?[\\w-]+\\s*=\\s*\\{\\s*(\\w+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\/records?\\/(.+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\/records?\\/(.+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "https?://[^\\s<>\"'`]+", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "https?://[^\\s<>\"'`]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "https?://[^\\s<>\"'\\x{3000}-\\x{303F}\\x{FF00}-\\x{FFEF}]+",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "https?://[^\\s<>\"'\\x{3000}-\\x{303F}\\x{FF00}-\\x{FFEF}]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "https?://[^\\s>]+", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "https?://[^\\s>]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, ", _ (?::)?= \\w+\\.", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, ", _ (?::)?= \\w+\\.", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16033usize,
        id: "f3b4891b4e329cfa",
        pattern: "\"vramUsedBytes\"\\s*=\\s*(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/OpenCSGs/csglite/blob/acbdf209edca1c6eb3b5fd79a28f95c75772be44/internal/server/handlers_system.go#L824",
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
        index: 16002usize,
        id: "3ef677977df2cf95",
        pattern: "send\\s*\\[\\s*(\\S+)\\s+(\\d+)\\s*\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/generator/dsl_convert.go#L13",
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
        index: 16003usize,
        id: "3eabf27b07c6800b",
        pattern: "distribute\\s*\\[\\s*(\\S+)\\s+\\d+\\s*\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/generator/dsl_convert.go#L14",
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
        index: 16158usize,
        id: "dc1f748b19383b61",
        pattern: "model_reasoning_effort\\s*=\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/cli-printing-press/blob/691921b6da5eceb76c4ba032706300b9901fd2b1/internal/cli/codex_model_invariant_test.go#L47",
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
        index: 16208usize,
        id: "bf58372662f78140",
        pattern: "\\$config\\s*\\[\\s*['\"]db['\"]\\s*\\]\\s*\\[\\s*['\"]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/tasima/aktar.go#L778",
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
        index: 16231usize,
        id: "ab36057411743d74",
        pattern: "\\[exit_code\\s*:\\s*-?\\d+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/naamfung/dsc/blob/25faa18b9d2cdfb022d286cbcbb64d736a192f55/tui/tui.go#L1446",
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
        index: 13367usize,
        id: "9dbc689176023e12",
        pattern: "http(?:.*)://(?:.*)/vhds/(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/csi-translation-lib/plugins/azure_disk.go",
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
        index: 16043usize,
        id: "36cbcfb8f1621424",
        pattern: "\"apiUrl\"\\s*:\\s*\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/beeper/tumblr-dms/blob/c43d9ba7ba3125505684fe430a0c8c68aed5f957/pkg/tumblr/client.go#L44",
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
        index: 16044usize,
        id: "7bbb2f419b7e83f7",
        pattern: "\"API_TOKEN\"\\s*:\\s*\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/beeper/tumblr-dms/blob/c43d9ba7ba3125505684fe430a0c8c68aed5f957/pkg/tumblr/client.go#L45",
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
        index: 6742usize,
        id: "ce89cf3c858c2333",
        pattern: "\\.licenses\\s*=\\s*\\[(?P<licenses>.+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/ruby/gemspec/parse.go",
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
        index: 15783usize,
        id: "fafabbbb0d73069b",
        pattern: "BUILTIN_TIME_ZONE_VERSION\\s*=\\s*\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nakagami/firebirdsql/blob/525d187b86865f0d07548c26c7e71131802c134e/_attic/timezonemap/main.go#L54",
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
        index: 16475usize,
        id: "1a3f5f499ff0339f",
        pattern: "<a class=\"result__snippet[^\"]*\"[^>]*>([\\s\\S]*?)</a>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/agalue/sherpa-voice-assistant/blob/a798fea628e84305355a9d7ec35bb492803ecf6a/internal/llm/websearch.go#L20",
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
        index: 16045usize,
        id: "e8bef2a3831e90b7",
        pattern: "\"csrfToken\"\\s*:\\s*\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/beeper/tumblr-dms/blob/c43d9ba7ba3125505684fe430a0c8c68aed5f957/pkg/tumblr/client.go#L46",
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
        index: 16379usize,
        id: "18b89bf396e96be8",
        pattern: "InsertGameTx\\(\\s*tx\\s*,",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LeGeRyChEeSe/vrhub-server/blob/abc5e368deea981da049c1e322aaef3d300a4bbc/internal/api/setup_test.go#L1762",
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
        index: 15821usize,
        id: "56c9f86b1708224d",
        pattern: "!\\[[^\\]]*\\]\\([^)]*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L52",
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
        index: 16619usize,
        id: "6ba40b5896c67817",
        pattern: "(?s)Service created but refresh failed.*Could not read service.*partial Terraform state was saved",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L306",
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
        index: 15822usize,
        id: "8c99760efab85222",
        pattern: "\\[[^\\]]*\\]\\([^)]*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L54",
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
        index: 16047usize,
        id: "c3af4f326fdc98a7",
        pattern: "\"isLoggedIn\"\\s*:\\s*false",
        engine: "Go regexp (RE2)",
        url: "https://github.com/beeper/tumblr-dms/blob/c43d9ba7ba3125505684fe430a0c8c68aed5f957/pkg/tumblr/client.go#L48",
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
        index: 8435usize,
        id: "8dfd13c45ee281d4",
        pattern: "\\{%\\s*raw\\s*%\\}\\s*(.*?)\\s*\\{%\\s*endraw\\s*%\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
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
        index: 16474usize,
        id: "a253900e7063426f",
        pattern: "<a[^>]*class=\"[^\"]*result__a[^\"]*\"[^>]*href=\"([^\"]+)\"[^>]*>([\\s\\S]*?)</a>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/agalue/sherpa-voice-assistant/blob/a798fea628e84305355a9d7ec35bb492803ecf6a/internal/llm/websearch.go#L19",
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
        index: 16046usize,
        id: "6c8792ce88a8c644",
        pattern: "\"recaptchaV3PublicKey\"\\s*:\\s*\\{\\s*\"value\"\\s*:\\s*\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/beeper/tumblr-dms/blob/c43d9ba7ba3125505684fe430a0c8c68aed5f957/pkg/tumblr/client.go#L47",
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
        index: 15890usize,
        id: "99e144657bc3ca7a",
        pattern: "(?:Error): *([\\s\\S]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gardener/gardener/blob/1ed15711c68a58b33254cb120544857becc304e4/extensions/pkg/terraformer/errors.go#L14",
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
        index: 8560usize,
        id: "7d38ed62e4278b1a",
        pattern: "\\}\\}([^'\"])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 7559usize,
        id: "a49e85c6fbf4955a",
        pattern: "\\]\\]([^'\"])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 16269usize,
        id: "bacaa2c44b702116",
        pattern: "USt[- ]?IdNr\\.?\\s*:?\\s*DE\\d{9}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L86",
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
        index: 13777usize,
        id: "44e5fdbc75601884",
        pattern: "stty: .?standard input.?: Inappropriate ioctl for device\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/plugins/drivers/testutils/exec_testing.go",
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
        index: 16551usize,
        id: "f5e8a7f608b946e6",
        pattern: "on:?[\\w-]+\\s*=\\s*\\{\\s*(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/framework_suppress.go#L103",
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
        index: 6892usize,
        id: "25a3e8f6ad97bc74",
        pattern: "\\/records?\\/(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/doi/invenio.go",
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
        index: 15622usize,
        id: "5d5fdf13a035d9c0",
        pattern: "https?://[^\\s<>\"'`]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/app/tools/url_policy.go#L13",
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
        index: 16008usize,
        id: "8f61fbc695150124",
        pattern: "https?://[^\\s<>\"'\\x{3000}-\\x{303F}\\x{FF00}-\\x{FFEF}]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L1484",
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
        index: 16650usize,
        id: "ce0f583a278b5e89",
        pattern: "https?://[^\\s>]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/MetrolistGroup/metrobot/blob/a1bc6a1675c70a6345602eb7e90c8b754ba2b7c7/discord/ephemeral.go#L13",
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
        index: 16169usize,
        id: "91d78ef1dd8f00c2",
        pattern: ", _ (?::)?= \\w+\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/Momento/blob/201c1eaca1c096432638c9de5a36990437562402/internal/httpapi/row_error_guard_test.go#L47",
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
    fn setup_rust_f3b4891b4e329cfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3B4891B4E329CFA,
        GROUP_NAME,
        "count_rust_vramusedbytes_s_s_d_f3b4891b4e329cfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3b4891b4e329cfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3b4891b4e329cfa)]
    fn rust_f3b4891b4e329cfa(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3b4891b4e329cfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3b4891b4e329cfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3B4891B4E329CFA,
        GROUP_NAME,
        "count_rust_vramusedbytes_s_s_d_f3b4891b4e329cfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3b4891b4e329cfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3b4891b4e329cfa)]
    fn reference_f3b4891b4e329cfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3b4891b4e329cfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ef677977df2cf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EF677977DF2CF95,
        GROUP_NAME,
        "count_rust_send_s_s_s_3ef677977df2cf95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ef677977df2cf95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ef677977df2cf95)]
    fn rust_3ef677977df2cf95(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ef677977df2cf95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ef677977df2cf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EF677977DF2CF95,
        GROUP_NAME,
        "count_rust_send_s_s_s_3ef677977df2cf95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ef677977df2cf95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ef677977df2cf95)]
    fn reference_3ef677977df2cf95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ef677977df2cf95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eabf27b07c6800b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EABF27B07C6800B,
        GROUP_NAME,
        "count_rust_distribute_s_s_s_3eabf27b07c6800b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eabf27b07c6800b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eabf27b07c6800b)]
    fn rust_3eabf27b07c6800b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eabf27b07c6800b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eabf27b07c6800b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EABF27B07C6800B,
        GROUP_NAME,
        "count_rust_distribute_s_s_s_3eabf27b07c6800b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eabf27b07c6800b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eabf27b07c6800b)]
    fn reference_3eabf27b07c6800b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eabf27b07c6800b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc1f748b19383b61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC1F748B19383B61,
        GROUP_NAME,
        "count_rust_model_reasoning_effort_s_dc1f748b19383b61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc1f748b19383b61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc1f748b19383b61)]
    fn rust_dc1f748b19383b61(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc1f748b19383b61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc1f748b19383b61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC1F748B19383B61,
        GROUP_NAME,
        "count_rust_model_reasoning_effort_s_dc1f748b19383b61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc1f748b19383b61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc1f748b19383b61)]
    fn reference_dc1f748b19383b61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc1f748b19383b61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf58372662f78140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF58372662F78140,
        GROUP_NAME,
        "count_rust_config_s_s_db_bf58372662f78140"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf58372662f78140)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf58372662f78140)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf58372662f78140)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf58372662f78140)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf58372662f78140)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf58372662f78140)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf58372662f78140)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf58372662f78140)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf58372662f78140)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf58372662f78140)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf58372662f78140)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf58372662f78140)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf58372662f78140)]
    fn rust_bf58372662f78140(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf58372662f78140"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf58372662f78140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF58372662F78140,
        GROUP_NAME,
        "count_rust_config_s_s_db_bf58372662f78140"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf58372662f78140)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf58372662f78140)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf58372662f78140)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf58372662f78140)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf58372662f78140)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf58372662f78140)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf58372662f78140)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf58372662f78140)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf58372662f78140)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf58372662f78140)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf58372662f78140)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf58372662f78140)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf58372662f78140)]
    fn reference_bf58372662f78140(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf58372662f78140"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab36057411743d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB36057411743D74,
        GROUP_NAME,
        "count_rust_exit_code_s_s_ab36057411743d74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab36057411743d74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab36057411743d74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab36057411743d74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab36057411743d74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab36057411743d74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab36057411743d74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab36057411743d74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab36057411743d74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab36057411743d74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab36057411743d74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab36057411743d74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab36057411743d74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab36057411743d74)]
    fn rust_ab36057411743d74(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab36057411743d74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab36057411743d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB36057411743D74,
        GROUP_NAME,
        "count_rust_exit_code_s_s_ab36057411743d74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab36057411743d74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab36057411743d74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab36057411743d74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab36057411743d74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab36057411743d74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab36057411743d74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab36057411743d74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab36057411743d74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab36057411743d74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab36057411743d74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab36057411743d74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab36057411743d74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab36057411743d74)]
    fn reference_ab36057411743d74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab36057411743d74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dbc689176023e12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DBC689176023E12,
        GROUP_NAME,
        "count_rust_http_vhds_9dbc689176023e12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dbc689176023e12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dbc689176023e12)]
    fn rust_9dbc689176023e12(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dbc689176023e12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dbc689176023e12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DBC689176023E12,
        GROUP_NAME,
        "count_rust_http_vhds_9dbc689176023e12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dbc689176023e12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dbc689176023e12)]
    fn reference_9dbc689176023e12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dbc689176023e12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36cbcfb8f1621424(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36CBCFB8F1621424,
        GROUP_NAME,
        "count_rust_apiurl_s_s_36cbcfb8f1621424"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36cbcfb8f1621424)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36cbcfb8f1621424)]
    fn rust_36cbcfb8f1621424(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36cbcfb8f1621424"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36cbcfb8f1621424(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36CBCFB8F1621424,
        GROUP_NAME,
        "count_rust_apiurl_s_s_36cbcfb8f1621424"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36cbcfb8f1621424)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36cbcfb8f1621424)]
    fn reference_36cbcfb8f1621424(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36cbcfb8f1621424"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bbb2f419b7e83f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BBB2F419B7E83F7,
        GROUP_NAME,
        "count_rust_api_token_s_s_7bbb2f419b7e83f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bbb2f419b7e83f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bbb2f419b7e83f7)]
    fn rust_7bbb2f419b7e83f7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bbb2f419b7e83f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bbb2f419b7e83f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BBB2F419B7E83F7,
        GROUP_NAME,
        "count_rust_api_token_s_s_7bbb2f419b7e83f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bbb2f419b7e83f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bbb2f419b7e83f7)]
    fn reference_7bbb2f419b7e83f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bbb2f419b7e83f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce89cf3c858c2333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE89CF3C858C2333,
        GROUP_NAME,
        "count_rust_licenses_s_s_p_ce89cf3c858c2333"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce89cf3c858c2333)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce89cf3c858c2333)]
    fn rust_ce89cf3c858c2333(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce89cf3c858c2333"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce89cf3c858c2333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE89CF3C858C2333,
        GROUP_NAME,
        "count_rust_licenses_s_s_p_ce89cf3c858c2333"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce89cf3c858c2333)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce89cf3c858c2333)]
    fn reference_ce89cf3c858c2333(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce89cf3c858c2333"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fafabbbb0d73069b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAFABBBB0D73069B,
        GROUP_NAME,
        "count_rust_builtin_time_zone_version_fafabbbb0d73069b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fafabbbb0d73069b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fafabbbb0d73069b)]
    fn rust_fafabbbb0d73069b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fafabbbb0d73069b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fafabbbb0d73069b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAFABBBB0D73069B,
        GROUP_NAME,
        "count_rust_builtin_time_zone_version_fafabbbb0d73069b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fafabbbb0d73069b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fafabbbb0d73069b)]
    fn reference_fafabbbb0d73069b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fafabbbb0d73069b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a3f5f499ff0339f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A3F5F499FF0339F,
        GROUP_NAME,
        "count_rust_a_class_result_snippet_1a3f5f499ff0339f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a3f5f499ff0339f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a3f5f499ff0339f)]
    fn rust_1a3f5f499ff0339f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a3f5f499ff0339f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a3f5f499ff0339f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A3F5F499FF0339F,
        GROUP_NAME,
        "count_rust_a_class_result_snippet_1a3f5f499ff0339f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a3f5f499ff0339f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a3f5f499ff0339f)]
    fn reference_1a3f5f499ff0339f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a3f5f499ff0339f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8bef2a3831e90b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8BEF2A3831E90B7,
        GROUP_NAME,
        "count_rust_csrftoken_s_s_e8bef2a3831e90b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8bef2a3831e90b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8bef2a3831e90b7)]
    fn rust_e8bef2a3831e90b7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8bef2a3831e90b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8bef2a3831e90b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8BEF2A3831E90B7,
        GROUP_NAME,
        "count_rust_csrftoken_s_s_e8bef2a3831e90b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8bef2a3831e90b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8bef2a3831e90b7)]
    fn reference_e8bef2a3831e90b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8bef2a3831e90b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18b89bf396e96be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18B89BF396E96BE8,
        GROUP_NAME,
        "count_rust_insertgametx_s_tx_s_18b89bf396e96be8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18b89bf396e96be8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18b89bf396e96be8)]
    fn rust_18b89bf396e96be8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18b89bf396e96be8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18b89bf396e96be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18B89BF396E96BE8,
        GROUP_NAME,
        "count_rust_insertgametx_s_tx_s_18b89bf396e96be8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18b89bf396e96be8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18b89bf396e96be8)]
    fn reference_18b89bf396e96be8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18b89bf396e96be8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56c9f86b1708224d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56C9F86B1708224D,
        GROUP_NAME,
        "count_rust_pattern_56c9f86b1708224d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56c9f86b1708224d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56c9f86b1708224d)]
    fn rust_56c9f86b1708224d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56c9f86b1708224d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56c9f86b1708224d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56C9F86B1708224D,
        GROUP_NAME,
        "count_rust_pattern_56c9f86b1708224d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56c9f86b1708224d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56c9f86b1708224d)]
    fn reference_56c9f86b1708224d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56c9f86b1708224d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ba40b5896c67817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BA40B5896C67817,
        GROUP_NAME,
        "count_rust_s_service_created_but_6ba40b5896c67817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ba40b5896c67817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ba40b5896c67817)]
    fn rust_6ba40b5896c67817(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ba40b5896c67817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ba40b5896c67817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BA40B5896C67817,
        GROUP_NAME,
        "count_rust_s_service_created_but_6ba40b5896c67817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ba40b5896c67817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ba40b5896c67817)]
    fn reference_6ba40b5896c67817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ba40b5896c67817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c99760efab85222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C99760EFAB85222,
        GROUP_NAME,
        "count_rust_pattern_8c99760efab85222"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c99760efab85222)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c99760efab85222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c99760efab85222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c99760efab85222)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c99760efab85222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c99760efab85222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c99760efab85222)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c99760efab85222)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c99760efab85222)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c99760efab85222)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c99760efab85222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c99760efab85222)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c99760efab85222)]
    fn rust_8c99760efab85222(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c99760efab85222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c99760efab85222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C99760EFAB85222,
        GROUP_NAME,
        "count_rust_pattern_8c99760efab85222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c99760efab85222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c99760efab85222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c99760efab85222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c99760efab85222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c99760efab85222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c99760efab85222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c99760efab85222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c99760efab85222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c99760efab85222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c99760efab85222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c99760efab85222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c99760efab85222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c99760efab85222)]
    fn reference_8c99760efab85222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c99760efab85222"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3af4f326fdc98a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3AF4F326FDC98A7,
        GROUP_NAME,
        "count_rust_isloggedin_s_s_false_c3af4f326fdc98a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3af4f326fdc98a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3af4f326fdc98a7)]
    fn rust_c3af4f326fdc98a7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3af4f326fdc98a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3af4f326fdc98a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3AF4F326FDC98A7,
        GROUP_NAME,
        "count_rust_isloggedin_s_s_false_c3af4f326fdc98a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3af4f326fdc98a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3af4f326fdc98a7)]
    fn reference_c3af4f326fdc98a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3af4f326fdc98a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dfd13c45ee281d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DFD13C45EE281D4,
        GROUP_NAME,
        "count_rust_s_raw_s_s_8dfd13c45ee281d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dfd13c45ee281d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dfd13c45ee281d4)]
    fn rust_8dfd13c45ee281d4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dfd13c45ee281d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dfd13c45ee281d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DFD13C45EE281D4,
        GROUP_NAME,
        "count_rust_s_raw_s_s_8dfd13c45ee281d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dfd13c45ee281d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dfd13c45ee281d4)]
    fn reference_8dfd13c45ee281d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dfd13c45ee281d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a253900e7063426f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A253900E7063426F,
        GROUP_NAME,
        "count_rust_a_class_result_a_a253900e7063426f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a253900e7063426f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a253900e7063426f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a253900e7063426f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a253900e7063426f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a253900e7063426f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a253900e7063426f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a253900e7063426f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a253900e7063426f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a253900e7063426f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a253900e7063426f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a253900e7063426f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a253900e7063426f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a253900e7063426f)]
    fn rust_a253900e7063426f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a253900e7063426f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a253900e7063426f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A253900E7063426F,
        GROUP_NAME,
        "count_rust_a_class_result_a_a253900e7063426f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a253900e7063426f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a253900e7063426f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a253900e7063426f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a253900e7063426f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a253900e7063426f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a253900e7063426f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a253900e7063426f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a253900e7063426f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a253900e7063426f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a253900e7063426f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a253900e7063426f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a253900e7063426f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a253900e7063426f)]
    fn reference_a253900e7063426f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a253900e7063426f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c8792ce88a8c644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C8792CE88A8C644,
        GROUP_NAME,
        "count_rust_recaptchav3publickey_s_s_s_6c8792ce88a8c644"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c8792ce88a8c644)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c8792ce88a8c644)]
    fn rust_6c8792ce88a8c644(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c8792ce88a8c644"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c8792ce88a8c644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C8792CE88A8C644,
        GROUP_NAME,
        "count_rust_recaptchav3publickey_s_s_s_6c8792ce88a8c644"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c8792ce88a8c644)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c8792ce88a8c644)]
    fn reference_6c8792ce88a8c644(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c8792ce88a8c644"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99e144657bc3ca7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99E144657BC3CA7A,
        GROUP_NAME,
        "count_rust_error_s_s_99e144657bc3ca7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99e144657bc3ca7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99e144657bc3ca7a)]
    fn rust_99e144657bc3ca7a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99e144657bc3ca7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e144657bc3ca7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E144657BC3CA7A,
        GROUP_NAME,
        "count_rust_error_s_s_99e144657bc3ca7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e144657bc3ca7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e144657bc3ca7a)]
    fn reference_99e144657bc3ca7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e144657bc3ca7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d38ed62e4278b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D38ED62E4278B1A,
        GROUP_NAME,
        "count_rust_pattern_7d38ed62e4278b1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d38ed62e4278b1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d38ed62e4278b1a)]
    fn rust_7d38ed62e4278b1a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d38ed62e4278b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d38ed62e4278b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D38ED62E4278B1A,
        GROUP_NAME,
        "count_rust_pattern_7d38ed62e4278b1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d38ed62e4278b1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d38ed62e4278b1a)]
    fn reference_7d38ed62e4278b1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d38ed62e4278b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a49e85c6fbf4955a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A49E85C6FBF4955A,
        GROUP_NAME,
        "count_rust_pattern_a49e85c6fbf4955a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a49e85c6fbf4955a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a49e85c6fbf4955a)]
    fn rust_a49e85c6fbf4955a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a49e85c6fbf4955a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a49e85c6fbf4955a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A49E85C6FBF4955A,
        GROUP_NAME,
        "count_rust_pattern_a49e85c6fbf4955a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a49e85c6fbf4955a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a49e85c6fbf4955a)]
    fn reference_a49e85c6fbf4955a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a49e85c6fbf4955a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bacaa2c44b702116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BACAA2C44B702116,
        GROUP_NAME,
        "count_rust_ust_idnr_s_s_bacaa2c44b702116"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bacaa2c44b702116)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bacaa2c44b702116)]
    fn rust_bacaa2c44b702116(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bacaa2c44b702116"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bacaa2c44b702116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BACAA2C44B702116,
        GROUP_NAME,
        "count_rust_ust_idnr_s_s_bacaa2c44b702116"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bacaa2c44b702116)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bacaa2c44b702116)]
    fn reference_bacaa2c44b702116(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bacaa2c44b702116"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44e5fdbc75601884(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44E5FDBC75601884,
        GROUP_NAME,
        "count_rust_stty_standard_input_inapprop_44e5fdbc75601884"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44e5fdbc75601884)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44e5fdbc75601884)]
    fn rust_44e5fdbc75601884(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44e5fdbc75601884"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44e5fdbc75601884(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44E5FDBC75601884,
        GROUP_NAME,
        "count_rust_stty_standard_input_inapprop_44e5fdbc75601884"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44e5fdbc75601884)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44e5fdbc75601884)]
    fn reference_44e5fdbc75601884(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44e5fdbc75601884"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5e8a7f608b946e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5E8A7F608B946E6,
        GROUP_NAME,
        "count_rust_on_w_s_s_f5e8a7f608b946e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5e8a7f608b946e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5e8a7f608b946e6)]
    fn rust_f5e8a7f608b946e6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5e8a7f608b946e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5e8a7f608b946e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5E8A7F608B946E6,
        GROUP_NAME,
        "count_rust_on_w_s_s_f5e8a7f608b946e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5e8a7f608b946e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5e8a7f608b946e6)]
    fn reference_f5e8a7f608b946e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5e8a7f608b946e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25a3e8f6ad97bc74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25A3E8F6AD97BC74,
        GROUP_NAME,
        "count_rust_records_25a3e8f6ad97bc74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25a3e8f6ad97bc74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25a3e8f6ad97bc74)]
    fn rust_25a3e8f6ad97bc74(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25a3e8f6ad97bc74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25a3e8f6ad97bc74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25A3E8F6AD97BC74,
        GROUP_NAME,
        "count_rust_records_25a3e8f6ad97bc74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25a3e8f6ad97bc74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25a3e8f6ad97bc74)]
    fn reference_25a3e8f6ad97bc74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25a3e8f6ad97bc74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d5fdf13a035d9c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D5FDF13A035D9C0,
        GROUP_NAME,
        "count_rust_https_s_5d5fdf13a035d9c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d5fdf13a035d9c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d5fdf13a035d9c0)]
    fn rust_5d5fdf13a035d9c0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d5fdf13a035d9c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d5fdf13a035d9c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D5FDF13A035D9C0,
        GROUP_NAME,
        "count_rust_https_s_5d5fdf13a035d9c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d5fdf13a035d9c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d5fdf13a035d9c0)]
    fn reference_5d5fdf13a035d9c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d5fdf13a035d9c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f61fbc695150124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F61FBC695150124,
        GROUP_NAME,
        "count_rust_https_s_x_3000_8f61fbc695150124"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f61fbc695150124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f61fbc695150124)]
    fn rust_8f61fbc695150124(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f61fbc695150124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f61fbc695150124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F61FBC695150124,
        GROUP_NAME,
        "count_rust_https_s_x_3000_8f61fbc695150124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f61fbc695150124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f61fbc695150124)]
    fn reference_8f61fbc695150124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f61fbc695150124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce0f583a278b5e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE0F583A278B5E89,
        GROUP_NAME,
        "count_rust_https_s_ce0f583a278b5e89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce0f583a278b5e89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce0f583a278b5e89)]
    fn rust_ce0f583a278b5e89(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce0f583a278b5e89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce0f583a278b5e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE0F583A278B5E89,
        GROUP_NAME,
        "count_rust_https_s_ce0f583a278b5e89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce0f583a278b5e89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce0f583a278b5e89)]
    fn reference_ce0f583a278b5e89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce0f583a278b5e89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91d78ef1dd8f00c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_91D78EF1DD8F00C2, GROUP_NAME, "count_rust_w_91d78ef1dd8f00c2")]
    #[bench::empty(args = (0usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91d78ef1dd8f00c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91d78ef1dd8f00c2)]
    fn rust_91d78ef1dd8f00c2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91d78ef1dd8f00c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91d78ef1dd8f00c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91D78EF1DD8F00C2,
        GROUP_NAME,
        "count_rust_w_91d78ef1dd8f00c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91d78ef1dd8f00c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91d78ef1dd8f00c2)]
    fn reference_91d78ef1dd8f00c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91d78ef1dd8f00c2"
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
                criterion::BenchmarkId::new(RUST_F3B4891B4E329CFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3b4891b4e329cfa(regime);
                    bencher.iter(|| rust_f3b4891b4e329cfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3B4891B4E329CFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3b4891b4e329cfa(regime);
                    bencher.iter(|| reference_f3b4891b4e329cfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EF677977DF2CF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ef677977df2cf95(regime);
                    bencher.iter(|| rust_3ef677977df2cf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EF677977DF2CF95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ef677977df2cf95(regime);
                    bencher.iter(|| reference_3ef677977df2cf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EABF27B07C6800B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eabf27b07c6800b(regime);
                    bencher.iter(|| rust_3eabf27b07c6800b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EABF27B07C6800B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eabf27b07c6800b(regime);
                    bencher.iter(|| reference_3eabf27b07c6800b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC1F748B19383B61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc1f748b19383b61(regime);
                    bencher.iter(|| rust_dc1f748b19383b61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC1F748B19383B61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc1f748b19383b61(regime);
                    bencher.iter(|| reference_dc1f748b19383b61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF58372662F78140.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf58372662f78140(regime);
                    bencher.iter(|| rust_bf58372662f78140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF58372662F78140.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf58372662f78140(regime);
                    bencher.iter(|| reference_bf58372662f78140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB36057411743D74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab36057411743d74(regime);
                    bencher.iter(|| rust_ab36057411743d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB36057411743D74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab36057411743d74(regime);
                    bencher.iter(|| reference_ab36057411743d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DBC689176023E12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dbc689176023e12(regime);
                    bencher.iter(|| rust_9dbc689176023e12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DBC689176023E12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dbc689176023e12(regime);
                    bencher.iter(|| reference_9dbc689176023e12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36CBCFB8F1621424.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36cbcfb8f1621424(regime);
                    bencher.iter(|| rust_36cbcfb8f1621424(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36CBCFB8F1621424.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36cbcfb8f1621424(regime);
                    bencher.iter(|| reference_36cbcfb8f1621424(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BBB2F419B7E83F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bbb2f419b7e83f7(regime);
                    bencher.iter(|| rust_7bbb2f419b7e83f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BBB2F419B7E83F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bbb2f419b7e83f7(regime);
                    bencher.iter(|| reference_7bbb2f419b7e83f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE89CF3C858C2333.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce89cf3c858c2333(regime);
                    bencher.iter(|| rust_ce89cf3c858c2333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE89CF3C858C2333.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce89cf3c858c2333(regime);
                    bencher.iter(|| reference_ce89cf3c858c2333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAFABBBB0D73069B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fafabbbb0d73069b(regime);
                    bencher.iter(|| rust_fafabbbb0d73069b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAFABBBB0D73069B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fafabbbb0d73069b(regime);
                    bencher.iter(|| reference_fafabbbb0d73069b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A3F5F499FF0339F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a3f5f499ff0339f(regime);
                    bencher.iter(|| rust_1a3f5f499ff0339f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A3F5F499FF0339F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a3f5f499ff0339f(regime);
                    bencher.iter(|| reference_1a3f5f499ff0339f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8BEF2A3831E90B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8bef2a3831e90b7(regime);
                    bencher.iter(|| rust_e8bef2a3831e90b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8BEF2A3831E90B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8bef2a3831e90b7(regime);
                    bencher.iter(|| reference_e8bef2a3831e90b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18B89BF396E96BE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18b89bf396e96be8(regime);
                    bencher.iter(|| rust_18b89bf396e96be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18B89BF396E96BE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18b89bf396e96be8(regime);
                    bencher.iter(|| reference_18b89bf396e96be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56C9F86B1708224D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56c9f86b1708224d(regime);
                    bencher.iter(|| rust_56c9f86b1708224d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56C9F86B1708224D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56c9f86b1708224d(regime);
                    bencher.iter(|| reference_56c9f86b1708224d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BA40B5896C67817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ba40b5896c67817(regime);
                    bencher.iter(|| rust_6ba40b5896c67817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BA40B5896C67817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ba40b5896c67817(regime);
                    bencher.iter(|| reference_6ba40b5896c67817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C99760EFAB85222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c99760efab85222(regime);
                    bencher.iter(|| rust_8c99760efab85222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C99760EFAB85222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c99760efab85222(regime);
                    bencher.iter(|| reference_8c99760efab85222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3AF4F326FDC98A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3af4f326fdc98a7(regime);
                    bencher.iter(|| rust_c3af4f326fdc98a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3AF4F326FDC98A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3af4f326fdc98a7(regime);
                    bencher.iter(|| reference_c3af4f326fdc98a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DFD13C45EE281D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dfd13c45ee281d4(regime);
                    bencher.iter(|| rust_8dfd13c45ee281d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DFD13C45EE281D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dfd13c45ee281d4(regime);
                    bencher.iter(|| reference_8dfd13c45ee281d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A253900E7063426F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a253900e7063426f(regime);
                    bencher.iter(|| rust_a253900e7063426f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A253900E7063426F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a253900e7063426f(regime);
                    bencher.iter(|| reference_a253900e7063426f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C8792CE88A8C644.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c8792ce88a8c644(regime);
                    bencher.iter(|| rust_6c8792ce88a8c644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C8792CE88A8C644.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c8792ce88a8c644(regime);
                    bencher.iter(|| reference_6c8792ce88a8c644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99E144657BC3CA7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99e144657bc3ca7a(regime);
                    bencher.iter(|| rust_99e144657bc3ca7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E144657BC3CA7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e144657bc3ca7a(regime);
                    bencher.iter(|| reference_99e144657bc3ca7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D38ED62E4278B1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d38ed62e4278b1a(regime);
                    bencher.iter(|| rust_7d38ed62e4278b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D38ED62E4278B1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d38ed62e4278b1a(regime);
                    bencher.iter(|| reference_7d38ed62e4278b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A49E85C6FBF4955A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a49e85c6fbf4955a(regime);
                    bencher.iter(|| rust_a49e85c6fbf4955a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A49E85C6FBF4955A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a49e85c6fbf4955a(regime);
                    bencher.iter(|| reference_a49e85c6fbf4955a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BACAA2C44B702116.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bacaa2c44b702116(regime);
                    bencher.iter(|| rust_bacaa2c44b702116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BACAA2C44B702116.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bacaa2c44b702116(regime);
                    bencher.iter(|| reference_bacaa2c44b702116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44E5FDBC75601884.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44e5fdbc75601884(regime);
                    bencher.iter(|| rust_44e5fdbc75601884(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44E5FDBC75601884.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44e5fdbc75601884(regime);
                    bencher.iter(|| reference_44e5fdbc75601884(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5E8A7F608B946E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5e8a7f608b946e6(regime);
                    bencher.iter(|| rust_f5e8a7f608b946e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5E8A7F608B946E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5e8a7f608b946e6(regime);
                    bencher.iter(|| reference_f5e8a7f608b946e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25A3E8F6AD97BC74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25a3e8f6ad97bc74(regime);
                    bencher.iter(|| rust_25a3e8f6ad97bc74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25A3E8F6AD97BC74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25a3e8f6ad97bc74(regime);
                    bencher.iter(|| reference_25a3e8f6ad97bc74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D5FDF13A035D9C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d5fdf13a035d9c0(regime);
                    bencher.iter(|| rust_5d5fdf13a035d9c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D5FDF13A035D9C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d5fdf13a035d9c0(regime);
                    bencher.iter(|| reference_5d5fdf13a035d9c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F61FBC695150124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f61fbc695150124(regime);
                    bencher.iter(|| rust_8f61fbc695150124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F61FBC695150124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f61fbc695150124(regime);
                    bencher.iter(|| reference_8f61fbc695150124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE0F583A278B5E89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce0f583a278b5e89(regime);
                    bencher.iter(|| rust_ce0f583a278b5e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE0F583A278B5E89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce0f583a278b5e89(regime);
                    bencher.iter(|| reference_ce0f583a278b5e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91D78EF1DD8F00C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91d78ef1dd8f00c2(regime);
                    bencher.iter(|| rust_91d78ef1dd8f00c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91D78EF1DD8F00C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91d78ef1dd8f00c2(regime);
                    bencher.iter(|| reference_91d78ef1dd8f00c2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F3B4891B4E329CFA , REFERENCE_F3B4891B4E329CFA , RUST_3EF677977DF2CF95 , REFERENCE_3EF677977DF2CF95 , RUST_3EABF27B07C6800B , REFERENCE_3EABF27B07C6800B , RUST_DC1F748B19383B61 , REFERENCE_DC1F748B19383B61 , RUST_BF58372662F78140 , REFERENCE_BF58372662F78140 , RUST_AB36057411743D74 , REFERENCE_AB36057411743D74 , RUST_9DBC689176023E12 , REFERENCE_9DBC689176023E12 , RUST_36CBCFB8F1621424 , REFERENCE_36CBCFB8F1621424 , RUST_7BBB2F419B7E83F7 , REFERENCE_7BBB2F419B7E83F7 , RUST_CE89CF3C858C2333 , REFERENCE_CE89CF3C858C2333 , RUST_FAFABBBB0D73069B , REFERENCE_FAFABBBB0D73069B , RUST_1A3F5F499FF0339F , REFERENCE_1A3F5F499FF0339F , RUST_E8BEF2A3831E90B7 , REFERENCE_E8BEF2A3831E90B7 , RUST_18B89BF396E96BE8 , REFERENCE_18B89BF396E96BE8 , RUST_56C9F86B1708224D , REFERENCE_56C9F86B1708224D , RUST_6BA40B5896C67817 , REFERENCE_6BA40B5896C67817 , RUST_8C99760EFAB85222 , REFERENCE_8C99760EFAB85222 , RUST_C3AF4F326FDC98A7 , REFERENCE_C3AF4F326FDC98A7 , RUST_8DFD13C45EE281D4 , REFERENCE_8DFD13C45EE281D4 , RUST_A253900E7063426F , REFERENCE_A253900E7063426F , RUST_6C8792CE88A8C644 , REFERENCE_6C8792CE88A8C644 , RUST_99E144657BC3CA7A , REFERENCE_99E144657BC3CA7A , RUST_7D38ED62E4278B1A , REFERENCE_7D38ED62E4278B1A , RUST_A49E85C6FBF4955A , REFERENCE_A49E85C6FBF4955A , RUST_BACAA2C44B702116 , REFERENCE_BACAA2C44B702116 , RUST_44E5FDBC75601884 , REFERENCE_44E5FDBC75601884 , RUST_F5E8A7F608B946E6 , REFERENCE_F5E8A7F608B946E6 , RUST_25A3E8F6AD97BC74 , REFERENCE_25A3E8F6AD97BC74 , RUST_5D5FDF13A035D9C0 , REFERENCE_5D5FDF13A035D9C0 , RUST_8F61FBC695150124 , REFERENCE_8F61FBC695150124 , RUST_CE0F583A278B5E89 , REFERENCE_CE0F583A278B5E89 , RUST_91D78EF1DD8F00C2 , REFERENCE_91D78EF1DD8F00C2] , } , } ,);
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
