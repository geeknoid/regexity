//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_002";
regexity::regex!(Native0, "(?i)happy\\s*birthday", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?i)happy\\s*birthday", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)CHECK\\s*\\((.+)\\)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)CHECK\\s*\\((.+)\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?is)your plan lives at exactly this path[^\\r\\n:]*:\\s*",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?is)your plan lives at exactly this path[^\\r\\n:]*:\\s*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?i)file \"[^\"]+\", line \\d+", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?i)file \"[^\"]+\", line \\d+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?i)CONSTRAINT\\s+(\\w+)\\s+(.*)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?i)CONSTRAINT\\s+(\\w+)\\s+(.*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?i)(?:for=)([^(;|,| )]+)(.*)", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?i)(?:for=)([^(;|,| )]+)(.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?i)NO\\s+CYCLE", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?i)NO\\s+CYCLE", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\[\\(].+?[\\]\\)]", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\[\\(].+?[\\]\\)]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[A-Z][^A-Z]*", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[A-Z][^A-Z]*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[$&]\\{([^}]+)\\}", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[$&]\\{([^}]+)\\}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?mi)[a-zA-Z1-9%.]+interact.sh", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?mi)[a-zA-Z1-9%.]+interact.sh", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?is)\\s+DISTKEY\\s*\\([^)]*\\)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?is)\\s+DISTKEY\\s*\\([^)]*\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, ".+/iface-([^/]+)/.+", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, ".+/iface-([^/]+)/.+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\s+\"(.*?)\" \\{\\n", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\s+\"(.*?)\" \\{\\n", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\s+DATATYPE\\s+(\\w.*?)\\n", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\s+DATATYPE\\s+(\\w.*?)\\n", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\s+dataset\\s+(/.*)\\n", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\s+dataset\\s+(/.*)\\n", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\d+\\.\\d+", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\d+\\.\\d+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\S+://\\S+", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\S+://\\S+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s+eq\\s+'", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s+eq\\s+'", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\S+ \\S+ is deprecated in v\\d+\\.\\d+\\+",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\S+ \\S+ is deprecated in v\\d+\\.\\d+\\+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\s+\\([\\S]*", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\s+\\([\\S]*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?s)\\s+class\\s*=\\s*\"", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?s)\\s+class\\s*=\\s*\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(?s)\\s+xmlns\\s*=\\s*\"[^\"]*\"", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(?s)\\s+xmlns\\s*=\\s*\"[^\"]*\"", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\d{6} (\\d+) \\w+\\.go:\\d+\\]", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\d{6} (\\d+) \\w+\\.go:\\d+\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\d{1,5}-\\d{1,5}", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\d{1,5}-\\d{1,5}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\d{4}-\\d{4}-\\d{4}-(\\d{4})", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\d{4}-\\d{4}-\\d{4}-(\\d{4})", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\d{4}-\\d{2}-\\d{2}T", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\d{4}-\\d{2}-\\d{2}T", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ".*(@import \"(.*\\.css)\";).*", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ".*(@import \"(.*\\.css)\";).*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    ".*(\\/\\* HUGO_IMPORT_START (.*) HUGO_IMPORT_END \\*\\/).*",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    ".*(\\/\\* HUGO_IMPORT_START (.*) HUGO_IMPORT_END \\*\\/).*",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\s*['\"](.+?)['\"]\\s*,?", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\s*['\"](.+?)['\"]\\s*,?", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*[;,]\\s*", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*[;,]\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?:.*[0-9a-zA-Z-_])\\s", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?:.*[0-9a-zA-Z-_])\\s", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16011usize,
        id: "801d41af13c7a4dc",
        pattern: "(?i)happy\\s*birthday",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L4993",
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
        index: 15877usize,
        id: "f24f85c63b5731da",
        pattern: "(?i)CHECK\\s*\\((.+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L161",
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
        index: 16132usize,
        id: "8ef7ceff2859f77b",
        pattern: "(?is)your plan lives at exactly this path[^\\r\\n:]*:\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SamSaffron/term-llm/blob/e9523dae6603091f37846bb37a6e1cf1da6ab63c/internal/session/store.go#L873",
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
        index: 15677usize,
        id: "ef5e127cbbcb0944",
        pattern: "(?i)file \"[^\"]+\", line \\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L77",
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
        index: 15878usize,
        id: "86448754bbbe4783",
        pattern: "(?i)CONSTRAINT\\s+(\\w+)\\s+(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L162",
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
        index: 1448usize,
        id: "0eb5d974d3508e35",
        pattern: "(?i)(?:for=)([^(;|,| )]+)(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/handlers/proxy.go",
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
        index: 15857usize,
        id: "22e7880674f74935",
        pattern: "(?i)NO\\s+CYCLE",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L106",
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
        index: 5638usize,
        id: "cb4fa6f69ba6ee3e",
        pattern: "[\\[\\(].+?[\\]\\)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/cran/metadata.go",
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
        index: 5577usize,
        id: "fa4a12ff9e7f1a9b",
        pattern: "[A-Z][^A-Z]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/iac/adapters/cloudformation/aws/s3/bucket.go",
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
        index: 5347usize,
        id: "fa01557eb27ba5de",
        pattern: "[$&]\\{([^}]+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/iac/scanners/cloudformation/parser/file_context.go",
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
        index: 1702usize,
        id: "dd1bc90095b9df33",
        pattern: "(?mi)[a-zA-Z1-9%.]+interact.sh",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/projectfile/project.go",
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
        index: 16603usize,
        id: "bd946be6e89ecbcd",
        pattern: "(?is)\\s+DISTKEY\\s*\\([^)]*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L427",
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
        index: 3533usize,
        id: "51bc3b738737a8db",
        pattern: ".+/iface-([^/]+)/.+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/volume/iscsi/iscsi_util.go",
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
        index: 15780usize,
        id: "d5545a11dc121f72",
        pattern: "\\s+\"(.*?)\" \\{\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gomlx/gomlx/blob/7374859ff9eaac7f4b807bef770e64f75b3b1d7d/examples/inceptionv3/hdf5/hdf5.go#L154",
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
        index: 15781usize,
        id: "9f2844e5a77eaebc",
        pattern: "\\s+DATATYPE\\s+(\\w.*?)\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gomlx/gomlx/blob/7374859ff9eaac7f4b807bef770e64f75b3b1d7d/examples/inceptionv3/hdf5/hdf5.go#L155",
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
        index: 15779usize,
        id: "74dd45665a3a91ff",
        pattern: "\\s+dataset\\s+(/.*)\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gomlx/gomlx/blob/7374859ff9eaac7f4b807bef770e64f75b3b1d7d/examples/inceptionv3/hdf5/hdf5.go#L153",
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
        index: 8031usize,
        id: "4c9592b9451763f5",
        pattern: "\\d+\\.\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/netflow/netflow_decoder.go",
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
        index: 16575usize,
        id: "b95e56f44c188fe7",
        pattern: "\\S+://\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/umbrella/ground.go#L38",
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
        index: 8324usize,
        id: "a7d51ea022aa1d28",
        pattern: "\\s+eq\\s+'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/nuget/nuget.go",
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
        index: 7297usize,
        id: "1eaabae8130c2d22",
        pattern: "\\S+ \\S+ is deprecated in v\\d+\\.\\d+\\+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/util/logging/dedupe.go",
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
        index: 8317usize,
        id: "f9cc24880d904720",
        pattern: "\\s+\\([\\S]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ntpq/ntpq.go",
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
        index: 1726usize,
        id: "d541973d29cbcbbb",
        pattern: "(?s)\\s+class\\s*=\\s*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/svg/processor.go",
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
        index: 1727usize,
        id: "9dbfbba40952c545",
        pattern: "(?s)\\s+xmlns\\s*=\\s*\"[^\"]*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/svg/processor.go",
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
        index: 16595usize,
        id: "9e3ad9e58433fae9",
        pattern: "\\d{6} (\\d+) \\w+\\.go:\\d+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/elastic/beats/blob/8318bae171b520753f5d3227e3c542b71ac74756/x-pack/osquerybeat/ext/osquery-extension/pkg/logger/glog_test.go#L426",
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
        index: 8050usize,
        id: "4be2358ca00c6336",
        pattern: "\\d{1,5}-\\d{1,5}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/k8s-operator/reconciler/proxyclass/proxyclass.go",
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
        index: 16099usize,
        id: "cf21d52e6c1803e1",
        pattern: "\\d{4}-\\d{4}-\\d{4}-(\\d{4})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/GoogleCloudPlatform/service-extensions/blob/96ef4374213d8c816404737080dc02b22fb782be/plugins/samples/check_pii/plugin.go#L45",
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
        index: 16345usize,
        id: "287747dedb0bf5bf",
        pattern: "\\d{4}-\\d{2}-\\d{2}T",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/cmd/roachtest/datadog/datadog.go#L308",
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
        index: 3429usize,
        id: "c463519fc33defa4",
        pattern: ".*(@import \"(.*\\.css)\";).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/tocss/scss/client.go",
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
        index: 3432usize,
        id: "8a38ec942a081e1c",
        pattern: ".*(\\/\\* HUGO_IMPORT_START (.*) HUGO_IMPORT_END \\*\\/).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/tocss/scss/client.go",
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
        index: 8239usize,
        id: "50554249b0bfb785",
        pattern: "\\s*['\"](.+?)['\"]\\s*,?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/conan/conanfile_parser.go",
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
        index: 16059usize,
        id: "895014ea4cfa14dc",
        pattern: "\\s*[;,]\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Ace7753/vibeandroid/blob/514913ebf44bf527629ccf88edc19f8152511daa/engines/merger/backend/spotify_metadata.go#L1559",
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
        index: 878usize,
        id: "7db2f46ccc9ef474",
        pattern: "(?:.*[0-9a-zA-Z-_])\\s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
    fn setup_rust_801d41af13c7a4dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_801D41AF13C7A4DC,
        GROUP_NAME,
        "count_rust_i_happy_s_birthday_801d41af13c7a4dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_801d41af13c7a4dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_801d41af13c7a4dc)]
    fn rust_801d41af13c7a4dc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_801d41af13c7a4dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_801d41af13c7a4dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_801D41AF13C7A4DC,
        GROUP_NAME,
        "count_rust_i_happy_s_birthday_801d41af13c7a4dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_801d41af13c7a4dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_801d41af13c7a4dc)]
    fn reference_801d41af13c7a4dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_801d41af13c7a4dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f24f85c63b5731da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F24F85C63B5731DA,
        GROUP_NAME,
        "count_rust_i_check_s_f24f85c63b5731da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f24f85c63b5731da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f24f85c63b5731da)]
    fn rust_f24f85c63b5731da(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f24f85c63b5731da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f24f85c63b5731da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F24F85C63B5731DA,
        GROUP_NAME,
        "count_rust_i_check_s_f24f85c63b5731da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f24f85c63b5731da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f24f85c63b5731da)]
    fn reference_f24f85c63b5731da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f24f85c63b5731da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef7ceff2859f77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF7CEFF2859F77B,
        GROUP_NAME,
        "count_rust_is_your_plan_lives_8ef7ceff2859f77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef7ceff2859f77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef7ceff2859f77b)]
    fn rust_8ef7ceff2859f77b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef7ceff2859f77b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef7ceff2859f77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF7CEFF2859F77B,
        GROUP_NAME,
        "count_rust_is_your_plan_lives_8ef7ceff2859f77b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef7ceff2859f77b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef7ceff2859f77b)]
    fn reference_8ef7ceff2859f77b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef7ceff2859f77b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef5e127cbbcb0944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF5E127CBBCB0944,
        GROUP_NAME,
        "count_rust_i_file_line_d_ef5e127cbbcb0944"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef5e127cbbcb0944)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef5e127cbbcb0944)]
    fn rust_ef5e127cbbcb0944(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef5e127cbbcb0944"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef5e127cbbcb0944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF5E127CBBCB0944,
        GROUP_NAME,
        "count_rust_i_file_line_d_ef5e127cbbcb0944"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef5e127cbbcb0944)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef5e127cbbcb0944)]
    fn reference_ef5e127cbbcb0944(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef5e127cbbcb0944"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86448754bbbe4783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86448754BBBE4783,
        GROUP_NAME,
        "count_rust_i_constraint_s_w_86448754bbbe4783"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86448754bbbe4783)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86448754bbbe4783)]
    fn rust_86448754bbbe4783(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86448754bbbe4783"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86448754bbbe4783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86448754BBBE4783,
        GROUP_NAME,
        "count_rust_i_constraint_s_w_86448754bbbe4783"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86448754bbbe4783)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86448754bbbe4783)]
    fn reference_86448754bbbe4783(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86448754bbbe4783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eb5d974d3508e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0EB5D974D3508E35, GROUP_NAME, "count_rust_i_for_0eb5d974d3508e35")]
    #[bench::empty(args = (0usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eb5d974d3508e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eb5d974d3508e35)]
    fn rust_0eb5d974d3508e35(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eb5d974d3508e35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eb5d974d3508e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EB5D974D3508E35,
        GROUP_NAME,
        "count_rust_i_for_0eb5d974d3508e35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eb5d974d3508e35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eb5d974d3508e35)]
    fn reference_0eb5d974d3508e35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eb5d974d3508e35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22e7880674f74935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22E7880674F74935,
        GROUP_NAME,
        "count_rust_i_no_s_cycle_22e7880674f74935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22e7880674f74935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22e7880674f74935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22e7880674f74935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22e7880674f74935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22e7880674f74935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22e7880674f74935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22e7880674f74935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22e7880674f74935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22e7880674f74935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22e7880674f74935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22e7880674f74935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22e7880674f74935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22e7880674f74935)]
    fn rust_22e7880674f74935(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22e7880674f74935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22e7880674f74935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22E7880674F74935,
        GROUP_NAME,
        "count_rust_i_no_s_cycle_22e7880674f74935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22e7880674f74935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22e7880674f74935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22e7880674f74935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22e7880674f74935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22e7880674f74935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22e7880674f74935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22e7880674f74935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22e7880674f74935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22e7880674f74935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22e7880674f74935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22e7880674f74935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22e7880674f74935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22e7880674f74935)]
    fn reference_22e7880674f74935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22e7880674f74935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb4fa6f69ba6ee3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB4FA6F69BA6EE3E,
        GROUP_NAME,
        "count_rust_pattern_cb4fa6f69ba6ee3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb4fa6f69ba6ee3e)]
    fn rust_cb4fa6f69ba6ee3e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb4fa6f69ba6ee3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb4fa6f69ba6ee3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB4FA6F69BA6EE3E,
        GROUP_NAME,
        "count_rust_pattern_cb4fa6f69ba6ee3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb4fa6f69ba6ee3e)]
    fn reference_cb4fa6f69ba6ee3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb4fa6f69ba6ee3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa4a12ff9e7f1a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA4A12FF9E7F1A9B,
        GROUP_NAME,
        "count_rust_a_z_a_z_fa4a12ff9e7f1a9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa4a12ff9e7f1a9b)]
    fn rust_fa4a12ff9e7f1a9b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa4a12ff9e7f1a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa4a12ff9e7f1a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA4A12FF9E7F1A9B,
        GROUP_NAME,
        "count_rust_a_z_a_z_fa4a12ff9e7f1a9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa4a12ff9e7f1a9b)]
    fn reference_fa4a12ff9e7f1a9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa4a12ff9e7f1a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa01557eb27ba5de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA01557EB27BA5DE,
        GROUP_NAME,
        "count_rust_pattern_fa01557eb27ba5de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa01557eb27ba5de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa01557eb27ba5de)]
    fn rust_fa01557eb27ba5de(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa01557eb27ba5de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa01557eb27ba5de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA01557EB27BA5DE,
        GROUP_NAME,
        "count_rust_pattern_fa01557eb27ba5de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa01557eb27ba5de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa01557eb27ba5de)]
    fn reference_fa01557eb27ba5de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa01557eb27ba5de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd1bc90095b9df33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD1BC90095B9DF33,
        GROUP_NAME,
        "count_rust_mi_a_za_z1_dd1bc90095b9df33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd1bc90095b9df33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd1bc90095b9df33)]
    fn rust_dd1bc90095b9df33(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd1bc90095b9df33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd1bc90095b9df33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD1BC90095B9DF33,
        GROUP_NAME,
        "count_rust_mi_a_za_z1_dd1bc90095b9df33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd1bc90095b9df33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd1bc90095b9df33)]
    fn reference_dd1bc90095b9df33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd1bc90095b9df33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd946be6e89ecbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD946BE6E89ECBCD,
        GROUP_NAME,
        "count_rust_is_s_distkey_s_bd946be6e89ecbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd946be6e89ecbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd946be6e89ecbcd)]
    fn rust_bd946be6e89ecbcd(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd946be6e89ecbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd946be6e89ecbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD946BE6E89ECBCD,
        GROUP_NAME,
        "count_rust_is_s_distkey_s_bd946be6e89ecbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd946be6e89ecbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd946be6e89ecbcd)]
    fn reference_bd946be6e89ecbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd946be6e89ecbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51bc3b738737a8db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_51BC3B738737A8DB, GROUP_NAME, "count_rust_iface_51bc3b738737a8db")]
    #[bench::empty(args = (0usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51bc3b738737a8db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51bc3b738737a8db)]
    fn rust_51bc3b738737a8db(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51bc3b738737a8db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51bc3b738737a8db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51BC3B738737A8DB,
        GROUP_NAME,
        "count_rust_iface_51bc3b738737a8db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51bc3b738737a8db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51bc3b738737a8db)]
    fn reference_51bc3b738737a8db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51bc3b738737a8db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5545a11dc121f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D5545A11DC121F72, GROUP_NAME, "count_rust_s_n_d5545a11dc121f72")]
    #[bench::empty(args = (0usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5545a11dc121f72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5545a11dc121f72)]
    fn rust_d5545a11dc121f72(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5545a11dc121f72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5545a11dc121f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5545A11DC121F72,
        GROUP_NAME,
        "count_rust_s_n_d5545a11dc121f72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5545a11dc121f72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5545a11dc121f72)]
    fn reference_d5545a11dc121f72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5545a11dc121f72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f2844e5a77eaebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F2844E5A77EAEBC,
        GROUP_NAME,
        "count_rust_s_datatype_s_w_9f2844e5a77eaebc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f2844e5a77eaebc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f2844e5a77eaebc)]
    fn rust_9f2844e5a77eaebc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f2844e5a77eaebc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f2844e5a77eaebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F2844E5A77EAEBC,
        GROUP_NAME,
        "count_rust_s_datatype_s_w_9f2844e5a77eaebc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f2844e5a77eaebc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f2844e5a77eaebc)]
    fn reference_9f2844e5a77eaebc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f2844e5a77eaebc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74dd45665a3a91ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74DD45665A3A91FF,
        GROUP_NAME,
        "count_rust_s_dataset_s_n_74dd45665a3a91ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74dd45665a3a91ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74dd45665a3a91ff)]
    fn rust_74dd45665a3a91ff(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74dd45665a3a91ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74dd45665a3a91ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74DD45665A3A91FF,
        GROUP_NAME,
        "count_rust_s_dataset_s_n_74dd45665a3a91ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74dd45665a3a91ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74dd45665a3a91ff)]
    fn reference_74dd45665a3a91ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74dd45665a3a91ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c9592b9451763f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4C9592B9451763F5, GROUP_NAME, "count_rust_d_d_4c9592b9451763f5")]
    #[bench::empty(args = (0usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c9592b9451763f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c9592b9451763f5)]
    fn rust_4c9592b9451763f5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c9592b9451763f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c9592b9451763f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C9592B9451763F5,
        GROUP_NAME,
        "count_rust_d_d_4c9592b9451763f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c9592b9451763f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c9592b9451763f5)]
    fn reference_4c9592b9451763f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c9592b9451763f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b95e56f44c188fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B95E56F44C188FE7, GROUP_NAME, "count_rust_s_s_b95e56f44c188fe7")]
    #[bench::empty(args = (0usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b95e56f44c188fe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b95e56f44c188fe7)]
    fn rust_b95e56f44c188fe7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b95e56f44c188fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b95e56f44c188fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B95E56F44C188FE7,
        GROUP_NAME,
        "count_rust_s_s_b95e56f44c188fe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b95e56f44c188fe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b95e56f44c188fe7)]
    fn reference_b95e56f44c188fe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b95e56f44c188fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7d51ea022aa1d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7D51EA022AA1D28,
        GROUP_NAME,
        "count_rust_s_eq_s_a7d51ea022aa1d28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7d51ea022aa1d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7d51ea022aa1d28)]
    fn rust_a7d51ea022aa1d28(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7d51ea022aa1d28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7d51ea022aa1d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7D51EA022AA1D28,
        GROUP_NAME,
        "count_rust_s_eq_s_a7d51ea022aa1d28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7d51ea022aa1d28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7d51ea022aa1d28)]
    fn reference_a7d51ea022aa1d28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7d51ea022aa1d28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1eaabae8130c2d22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EAABAE8130C2D22,
        GROUP_NAME,
        "count_rust_s_s_is_deprecated_1eaabae8130c2d22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1eaabae8130c2d22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1eaabae8130c2d22)]
    fn rust_1eaabae8130c2d22(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1eaabae8130c2d22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eaabae8130c2d22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EAABAE8130C2D22,
        GROUP_NAME,
        "count_rust_s_s_is_deprecated_1eaabae8130c2d22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eaabae8130c2d22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eaabae8130c2d22)]
    fn reference_1eaabae8130c2d22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eaabae8130c2d22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9cc24880d904720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F9CC24880D904720, GROUP_NAME, "count_rust_s_s_f9cc24880d904720")]
    #[bench::empty(args = (0usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9cc24880d904720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9cc24880d904720)]
    fn rust_f9cc24880d904720(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9cc24880d904720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9cc24880d904720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9CC24880D904720,
        GROUP_NAME,
        "count_rust_s_s_f9cc24880d904720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9cc24880d904720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9cc24880d904720)]
    fn reference_f9cc24880d904720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9cc24880d904720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d541973d29cbcbbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D541973D29CBCBBB,
        GROUP_NAME,
        "count_rust_s_s_class_s_d541973d29cbcbbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d541973d29cbcbbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d541973d29cbcbbb)]
    fn rust_d541973d29cbcbbb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d541973d29cbcbbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d541973d29cbcbbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D541973D29CBCBBB,
        GROUP_NAME,
        "count_rust_s_s_class_s_d541973d29cbcbbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d541973d29cbcbbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d541973d29cbcbbb)]
    fn reference_d541973d29cbcbbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d541973d29cbcbbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dbfbba40952c545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DBFBBA40952C545,
        GROUP_NAME,
        "count_rust_s_s_xmlns_s_9dbfbba40952c545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dbfbba40952c545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dbfbba40952c545)]
    fn rust_9dbfbba40952c545(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dbfbba40952c545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dbfbba40952c545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DBFBBA40952C545,
        GROUP_NAME,
        "count_rust_s_s_xmlns_s_9dbfbba40952c545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dbfbba40952c545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dbfbba40952c545)]
    fn reference_9dbfbba40952c545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dbfbba40952c545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e3ad9e58433fae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E3AD9E58433FAE9,
        GROUP_NAME,
        "count_rust_d_6_d_w_9e3ad9e58433fae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e3ad9e58433fae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e3ad9e58433fae9)]
    fn rust_9e3ad9e58433fae9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e3ad9e58433fae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e3ad9e58433fae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E3AD9E58433FAE9,
        GROUP_NAME,
        "count_rust_d_6_d_w_9e3ad9e58433fae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e3ad9e58433fae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e3ad9e58433fae9)]
    fn reference_9e3ad9e58433fae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e3ad9e58433fae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4be2358ca00c6336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BE2358CA00C6336,
        GROUP_NAME,
        "count_rust_d_1_5_d_4be2358ca00c6336"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4be2358ca00c6336)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4be2358ca00c6336)]
    fn rust_4be2358ca00c6336(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4be2358ca00c6336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4be2358ca00c6336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BE2358CA00C6336,
        GROUP_NAME,
        "count_rust_d_1_5_d_4be2358ca00c6336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4be2358ca00c6336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4be2358ca00c6336)]
    fn reference_4be2358ca00c6336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4be2358ca00c6336"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf21d52e6c1803e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF21D52E6C1803E1,
        GROUP_NAME,
        "count_rust_d_4_d_4_cf21d52e6c1803e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf21d52e6c1803e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf21d52e6c1803e1)]
    fn rust_cf21d52e6c1803e1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf21d52e6c1803e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf21d52e6c1803e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF21D52E6C1803E1,
        GROUP_NAME,
        "count_rust_d_4_d_4_cf21d52e6c1803e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf21d52e6c1803e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf21d52e6c1803e1)]
    fn reference_cf21d52e6c1803e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf21d52e6c1803e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_287747dedb0bf5bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_287747DEDB0BF5BF,
        GROUP_NAME,
        "count_rust_d_4_d_2_287747dedb0bf5bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_287747dedb0bf5bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_287747dedb0bf5bf)]
    fn rust_287747dedb0bf5bf(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_287747dedb0bf5bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_287747dedb0bf5bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_287747DEDB0BF5BF,
        GROUP_NAME,
        "count_rust_d_4_d_2_287747dedb0bf5bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_287747dedb0bf5bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_287747dedb0bf5bf)]
    fn reference_287747dedb0bf5bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_287747dedb0bf5bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c463519fc33defa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C463519FC33DEFA4,
        GROUP_NAME,
        "count_rust_import_css_c463519fc33defa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c463519fc33defa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c463519fc33defa4)]
    fn rust_c463519fc33defa4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c463519fc33defa4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c463519fc33defa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C463519FC33DEFA4,
        GROUP_NAME,
        "count_rust_import_css_c463519fc33defa4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c463519fc33defa4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c463519fc33defa4)]
    fn reference_c463519fc33defa4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c463519fc33defa4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a38ec942a081e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A38EC942A081E1C,
        GROUP_NAME,
        "count_rust_hugo_import_start_hugo_8a38ec942a081e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a38ec942a081e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a38ec942a081e1c)]
    fn rust_8a38ec942a081e1c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a38ec942a081e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a38ec942a081e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A38EC942A081E1C,
        GROUP_NAME,
        "count_rust_hugo_import_start_hugo_8a38ec942a081e1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a38ec942a081e1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a38ec942a081e1c)]
    fn reference_8a38ec942a081e1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a38ec942a081e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50554249b0bfb785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_50554249B0BFB785, GROUP_NAME, "count_rust_s_s_50554249b0bfb785")]
    #[bench::empty(args = (0usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50554249b0bfb785)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50554249b0bfb785)]
    fn rust_50554249b0bfb785(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50554249b0bfb785"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50554249b0bfb785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50554249B0BFB785,
        GROUP_NAME,
        "count_rust_s_s_50554249b0bfb785"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50554249b0bfb785)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50554249b0bfb785)]
    fn reference_50554249b0bfb785(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50554249b0bfb785"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_895014ea4cfa14dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_895014EA4CFA14DC, GROUP_NAME, "count_rust_s_s_895014ea4cfa14dc")]
    #[bench::empty(args = (0usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_895014ea4cfa14dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_895014ea4cfa14dc)]
    fn rust_895014ea4cfa14dc(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_895014ea4cfa14dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_895014ea4cfa14dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_895014EA4CFA14DC,
        GROUP_NAME,
        "count_rust_s_s_895014ea4cfa14dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_895014ea4cfa14dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_895014ea4cfa14dc)]
    fn reference_895014ea4cfa14dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_895014ea4cfa14dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7db2f46ccc9ef474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DB2F46CCC9EF474,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7db2f46ccc9ef474"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7db2f46ccc9ef474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7db2f46ccc9ef474)]
    fn rust_7db2f46ccc9ef474(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7db2f46ccc9ef474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7db2f46ccc9ef474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DB2F46CCC9EF474,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7db2f46ccc9ef474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7db2f46ccc9ef474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7db2f46ccc9ef474)]
    fn reference_7db2f46ccc9ef474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7db2f46ccc9ef474"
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
                criterion::BenchmarkId::new(RUST_801D41AF13C7A4DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_801d41af13c7a4dc(regime);
                    bencher.iter(|| rust_801d41af13c7a4dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_801D41AF13C7A4DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_801d41af13c7a4dc(regime);
                    bencher.iter(|| reference_801d41af13c7a4dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F24F85C63B5731DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f24f85c63b5731da(regime);
                    bencher.iter(|| rust_f24f85c63b5731da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F24F85C63B5731DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f24f85c63b5731da(regime);
                    bencher.iter(|| reference_f24f85c63b5731da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF7CEFF2859F77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef7ceff2859f77b(regime);
                    bencher.iter(|| rust_8ef7ceff2859f77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF7CEFF2859F77B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef7ceff2859f77b(regime);
                    bencher.iter(|| reference_8ef7ceff2859f77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF5E127CBBCB0944.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef5e127cbbcb0944(regime);
                    bencher.iter(|| rust_ef5e127cbbcb0944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF5E127CBBCB0944.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef5e127cbbcb0944(regime);
                    bencher.iter(|| reference_ef5e127cbbcb0944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86448754BBBE4783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86448754bbbe4783(regime);
                    bencher.iter(|| rust_86448754bbbe4783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86448754BBBE4783.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86448754bbbe4783(regime);
                    bencher.iter(|| reference_86448754bbbe4783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EB5D974D3508E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eb5d974d3508e35(regime);
                    bencher.iter(|| rust_0eb5d974d3508e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EB5D974D3508E35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eb5d974d3508e35(regime);
                    bencher.iter(|| reference_0eb5d974d3508e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22E7880674F74935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22e7880674f74935(regime);
                    bencher.iter(|| rust_22e7880674f74935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22E7880674F74935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22e7880674f74935(regime);
                    bencher.iter(|| reference_22e7880674f74935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB4FA6F69BA6EE3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb4fa6f69ba6ee3e(regime);
                    bencher.iter(|| rust_cb4fa6f69ba6ee3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB4FA6F69BA6EE3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb4fa6f69ba6ee3e(regime);
                    bencher.iter(|| reference_cb4fa6f69ba6ee3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA4A12FF9E7F1A9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa4a12ff9e7f1a9b(regime);
                    bencher.iter(|| rust_fa4a12ff9e7f1a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA4A12FF9E7F1A9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa4a12ff9e7f1a9b(regime);
                    bencher.iter(|| reference_fa4a12ff9e7f1a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA01557EB27BA5DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa01557eb27ba5de(regime);
                    bencher.iter(|| rust_fa01557eb27ba5de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA01557EB27BA5DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa01557eb27ba5de(regime);
                    bencher.iter(|| reference_fa01557eb27ba5de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD1BC90095B9DF33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd1bc90095b9df33(regime);
                    bencher.iter(|| rust_dd1bc90095b9df33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD1BC90095B9DF33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd1bc90095b9df33(regime);
                    bencher.iter(|| reference_dd1bc90095b9df33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD946BE6E89ECBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd946be6e89ecbcd(regime);
                    bencher.iter(|| rust_bd946be6e89ecbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD946BE6E89ECBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd946be6e89ecbcd(regime);
                    bencher.iter(|| reference_bd946be6e89ecbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51BC3B738737A8DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51bc3b738737a8db(regime);
                    bencher.iter(|| rust_51bc3b738737a8db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51BC3B738737A8DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51bc3b738737a8db(regime);
                    bencher.iter(|| reference_51bc3b738737a8db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5545A11DC121F72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5545a11dc121f72(regime);
                    bencher.iter(|| rust_d5545a11dc121f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5545A11DC121F72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5545a11dc121f72(regime);
                    bencher.iter(|| reference_d5545a11dc121f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F2844E5A77EAEBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f2844e5a77eaebc(regime);
                    bencher.iter(|| rust_9f2844e5a77eaebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F2844E5A77EAEBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f2844e5a77eaebc(regime);
                    bencher.iter(|| reference_9f2844e5a77eaebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74DD45665A3A91FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74dd45665a3a91ff(regime);
                    bencher.iter(|| rust_74dd45665a3a91ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74DD45665A3A91FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74dd45665a3a91ff(regime);
                    bencher.iter(|| reference_74dd45665a3a91ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C9592B9451763F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c9592b9451763f5(regime);
                    bencher.iter(|| rust_4c9592b9451763f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C9592B9451763F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c9592b9451763f5(regime);
                    bencher.iter(|| reference_4c9592b9451763f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B95E56F44C188FE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b95e56f44c188fe7(regime);
                    bencher.iter(|| rust_b95e56f44c188fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B95E56F44C188FE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b95e56f44c188fe7(regime);
                    bencher.iter(|| reference_b95e56f44c188fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7D51EA022AA1D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7d51ea022aa1d28(regime);
                    bencher.iter(|| rust_a7d51ea022aa1d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7D51EA022AA1D28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7d51ea022aa1d28(regime);
                    bencher.iter(|| reference_a7d51ea022aa1d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EAABAE8130C2D22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1eaabae8130c2d22(regime);
                    bencher.iter(|| rust_1eaabae8130c2d22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EAABAE8130C2D22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eaabae8130c2d22(regime);
                    bencher.iter(|| reference_1eaabae8130c2d22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9CC24880D904720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9cc24880d904720(regime);
                    bencher.iter(|| rust_f9cc24880d904720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9CC24880D904720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9cc24880d904720(regime);
                    bencher.iter(|| reference_f9cc24880d904720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D541973D29CBCBBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d541973d29cbcbbb(regime);
                    bencher.iter(|| rust_d541973d29cbcbbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D541973D29CBCBBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d541973d29cbcbbb(regime);
                    bencher.iter(|| reference_d541973d29cbcbbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DBFBBA40952C545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dbfbba40952c545(regime);
                    bencher.iter(|| rust_9dbfbba40952c545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DBFBBA40952C545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dbfbba40952c545(regime);
                    bencher.iter(|| reference_9dbfbba40952c545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E3AD9E58433FAE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e3ad9e58433fae9(regime);
                    bencher.iter(|| rust_9e3ad9e58433fae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E3AD9E58433FAE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e3ad9e58433fae9(regime);
                    bencher.iter(|| reference_9e3ad9e58433fae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BE2358CA00C6336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4be2358ca00c6336(regime);
                    bencher.iter(|| rust_4be2358ca00c6336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BE2358CA00C6336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4be2358ca00c6336(regime);
                    bencher.iter(|| reference_4be2358ca00c6336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF21D52E6C1803E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf21d52e6c1803e1(regime);
                    bencher.iter(|| rust_cf21d52e6c1803e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF21D52E6C1803E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf21d52e6c1803e1(regime);
                    bencher.iter(|| reference_cf21d52e6c1803e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_287747DEDB0BF5BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_287747dedb0bf5bf(regime);
                    bencher.iter(|| rust_287747dedb0bf5bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_287747DEDB0BF5BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_287747dedb0bf5bf(regime);
                    bencher.iter(|| reference_287747dedb0bf5bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C463519FC33DEFA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c463519fc33defa4(regime);
                    bencher.iter(|| rust_c463519fc33defa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C463519FC33DEFA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c463519fc33defa4(regime);
                    bencher.iter(|| reference_c463519fc33defa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A38EC942A081E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a38ec942a081e1c(regime);
                    bencher.iter(|| rust_8a38ec942a081e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A38EC942A081E1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a38ec942a081e1c(regime);
                    bencher.iter(|| reference_8a38ec942a081e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50554249B0BFB785.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50554249b0bfb785(regime);
                    bencher.iter(|| rust_50554249b0bfb785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50554249B0BFB785.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50554249b0bfb785(regime);
                    bencher.iter(|| reference_50554249b0bfb785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_895014EA4CFA14DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_895014ea4cfa14dc(regime);
                    bencher.iter(|| rust_895014ea4cfa14dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_895014EA4CFA14DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_895014ea4cfa14dc(regime);
                    bencher.iter(|| reference_895014ea4cfa14dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DB2F46CCC9EF474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7db2f46ccc9ef474(regime);
                    bencher.iter(|| rust_7db2f46ccc9ef474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DB2F46CCC9EF474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7db2f46ccc9ef474(regime);
                    bencher.iter(|| reference_7db2f46ccc9ef474(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_801D41AF13C7A4DC , REFERENCE_801D41AF13C7A4DC , RUST_F24F85C63B5731DA , REFERENCE_F24F85C63B5731DA , RUST_8EF7CEFF2859F77B , REFERENCE_8EF7CEFF2859F77B , RUST_EF5E127CBBCB0944 , REFERENCE_EF5E127CBBCB0944 , RUST_86448754BBBE4783 , REFERENCE_86448754BBBE4783 , RUST_0EB5D974D3508E35 , REFERENCE_0EB5D974D3508E35 , RUST_22E7880674F74935 , REFERENCE_22E7880674F74935 , RUST_CB4FA6F69BA6EE3E , REFERENCE_CB4FA6F69BA6EE3E , RUST_FA4A12FF9E7F1A9B , REFERENCE_FA4A12FF9E7F1A9B , RUST_FA01557EB27BA5DE , REFERENCE_FA01557EB27BA5DE , RUST_DD1BC90095B9DF33 , REFERENCE_DD1BC90095B9DF33 , RUST_BD946BE6E89ECBCD , REFERENCE_BD946BE6E89ECBCD , RUST_51BC3B738737A8DB , REFERENCE_51BC3B738737A8DB , RUST_D5545A11DC121F72 , REFERENCE_D5545A11DC121F72 , RUST_9F2844E5A77EAEBC , REFERENCE_9F2844E5A77EAEBC , RUST_74DD45665A3A91FF , REFERENCE_74DD45665A3A91FF , RUST_4C9592B9451763F5 , REFERENCE_4C9592B9451763F5 , RUST_B95E56F44C188FE7 , REFERENCE_B95E56F44C188FE7 , RUST_A7D51EA022AA1D28 , REFERENCE_A7D51EA022AA1D28 , RUST_1EAABAE8130C2D22 , REFERENCE_1EAABAE8130C2D22 , RUST_F9CC24880D904720 , REFERENCE_F9CC24880D904720 , RUST_D541973D29CBCBBB , REFERENCE_D541973D29CBCBBB , RUST_9DBFBBA40952C545 , REFERENCE_9DBFBBA40952C545 , RUST_9E3AD9E58433FAE9 , REFERENCE_9E3AD9E58433FAE9 , RUST_4BE2358CA00C6336 , REFERENCE_4BE2358CA00C6336 , RUST_CF21D52E6C1803E1 , REFERENCE_CF21D52E6C1803E1 , RUST_287747DEDB0BF5BF , REFERENCE_287747DEDB0BF5BF , RUST_C463519FC33DEFA4 , REFERENCE_C463519FC33DEFA4 , RUST_8A38EC942A081E1C , REFERENCE_8A38EC942A081E1C , RUST_50554249B0BFB785 , REFERENCE_50554249B0BFB785 , RUST_895014EA4CFA14DC , REFERENCE_895014EA4CFA14DC , RUST_7DB2F46CCC9EF474 , REFERENCE_7DB2F46CCC9EF474] , } , } ,);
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
