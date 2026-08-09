//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_014";
regexity::regex!(
    Native0,
    "\\bMatična\\s+številka\\s*[:#]?\\s*\\d{7,12}\\b",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\bMatična\\s+številka\\s*[:#]?\\s*\\d{7,12}\\b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\B--\\w+\\b", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\B--\\w+\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?i)TABLESPACE\\s+(\\w+)\\s*$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?i)TABLESPACE\\s+(\\w+)\\s*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[.!?][\\s]*$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[.!?][\\s]*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?is)\\s+SORTKEY\\b", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?is)\\s+SORTKEY\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\d+-\\d+-g[a-f0-9]{8}$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\d+-\\d+-g[a-f0-9]{8}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\"*?([^\"]*?)\"*?$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\"*?([^\"]*?)\"*?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^a-z0-9A-Z]*$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^a-z0-9A-Z]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ".*/([^/]+)/?$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ".*/([^/]+)/?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".*\\.class$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".*\\.class$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*\\(final\\)$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*\\(final\\)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s*\\([^)]+\\)$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s*\\([^)]+\\)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\s*\\(\\d+\\)$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\s*\\(\\d+\\)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ".*\\..{1,6}$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ".*\\..{1,6}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)Įmonės\\s+kodas\\s*[:#]?\\s*(?:&nbsp;)?\\s*\\d{9}\\b",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)Įmonės\\s+kodas\\s*[:#]?\\s*(?:&nbsp;)?\\s*\\d{9}\\b",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)ЕИК\\s*[:#]?\\s*\\d{9}\\b", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)ЕИК\\s*[:#]?\\s*\\d{9}\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?i)ΑΦΜ\\s*[:#]?\\s*\\d{9}\\b", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?i)ΑΦΜ\\s*[:#]?\\s*\\d{9}\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "`(\\b\\w+\\b)`", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "`(\\b\\w+\\b)`", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "line ([0-9]+), column ([0-9]+): (.*)$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "line ([0-9]+), column ([0-9]+): (.*)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "_(\\d+)$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "_(\\d+)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "_session_(.+)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "_session_(.+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "n(\\d+)$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "n(\\d+)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "<(/?)([A-Z][A-Za-z0-9]*)\\b[^>]*?/?>",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "<(/?)([A-Z][A-Za-z0-9]*)\\b[^>]*?/?>",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "@Part(\\d) # (.*)$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "@Part(\\d) # (.*)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/\\.s\\.PGSQL\\.\\d+$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/\\.s\\.PGSQL\\.\\d+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "__\\d+$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "__\\d+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?s)COPY\\s+\\S[^\\n]*\\n.*?^\\\\\\.\\n",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?s)COPY\\s+\\S[^\\n]*\\n.*?^\\\\\\.\\n",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "_\\d+_\\d+$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "_\\d+_\\d+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "iqn\\.\\d{4}-\\d{2}\\.([[:alnum:]-.]+)(:[^,;*&$|\\s]+)$",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "iqn\\.\\d{4}-\\d{2}\\.([[:alnum:]-.]+)(:[^,;*&$|\\s]+)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "<p[^>]*?>$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<p[^>]*?>$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "<div[^>]*?>$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "<div[^>]*?>$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?m)//.*$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?m)//.*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16303usize,
        id: "e3bdb1b3cf8a51a6",
        pattern: "\\bMatična\\s+številka\\s*[:#]?\\s*\\d{7,12}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L447",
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
        index: 7272usize,
        id: "0a0d59cb2613efdb",
        pattern: "\\B--\\w+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/util/documentcli/documentcli.go",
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
        index: 15861usize,
        id: "cac3f2a384c22588",
        pattern: "(?i)TABLESPACE\\s+(\\w+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L113",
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
        index: 15997usize,
        id: "70eb4c59d93caa92",
        pattern: "[.!?][\\s]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/parser/chunk/preprocess.go#L102",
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
        index: 16605usize,
        id: "b4bfff8591063ea0",
        pattern: "(?is)\\s+SORTKEY\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L429",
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
        index: 8025usize,
        id: "facc76613078872e",
        pattern: "\\d+-\\d+-g[a-f0-9]{8}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/internal/update/update.go",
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
        index: 272usize,
        id: "3348bf58009b7097",
        pattern: "\"*?([^\"]*?)\"*?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/object-handlers-common.go",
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
        index: 16638usize,
        id: "e0f8dff529f84d3f",
        pattern: "[^a-z0-9A-Z]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-workflows/blob/bde5adf915fbc2600a49e6e864a699544fb91368/workflow/creator/creator.go#L75",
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
        index: 3439usize,
        id: "d03d84e15e46f4cf",
        pattern: ".*/([^/]+)/?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/vsphere/endpoint.go",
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
        index: 16228usize,
        id: "a2e8a6430e4ae49b",
        pattern: ".*\\.class$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fabric-creed/fabric/blob/0334d52827d11bdb3b6352cc8cc0cf624f81e753/core/chaincode/platforms/java/platform.go#L49",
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
        index: 8256usize,
        id: "e8a6ae4db83d04fb",
        pattern: "\\s*\\(final\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/tools/flakereport/parser.go",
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
        index: 8251usize,
        id: "94dd466a981d72c7",
        pattern: "\\s*\\([^)]+\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/tools/ci-notify/artifacts.go",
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
        index: 16150usize,
        id: "d6e4d39d1c205f78",
        pattern: "\\s*\\(\\d+\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hkjang/ptium/blob/93aff3b206de142542efb487a5d1b5309f867a07/server/internal/docs/writer.go#L79",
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
        index: 3484usize,
        id: "59786698d3f564e4",
        pattern: ".*\\..{1,6}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/helpers/path.go",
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
        index: 16306usize,
        id: "4962e6785836da0f",
        pattern: "(?i)Įmonės\\s+kodas\\s*[:#]?\\s*(?:&nbsp;)?\\s*\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L510",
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
        index: 16300usize,
        id: "a88088b6621778a4",
        pattern: "(?i)ЕИК\\s*[:#]?\\s*\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L418",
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
        index: 16298usize,
        id: "d9e83c5776d6660e",
        pattern: "(?i)ΑΦΜ\\s*[:#]?\\s*\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L385",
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
        index: 13033usize,
        id: "9694130f276c8000",
        pattern: "`(\\b\\w+\\b)`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/fieldnamedocscheck/field_name_docs_check.go",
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
        index: 13514usize,
        id: "9d03703ca477a600",
        pattern: "line ([0-9]+), column ([0-9]+): (.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/gitops-pusher/gitops-pusher.go",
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
        index: 12979usize,
        id: "68ae8e94b01deafe",
        pattern: "_(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/fuzz/dataformat/form.go",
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
        index: 15766usize,
        id: "8a449e52b321b7bb",
        pattern: "_session_(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coder/coder/blob/8bf271c5030fdc0cd06ab1d3c0f5714712a1c8d5/aibridge/session.go#L13",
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
        index: 16131usize,
        id: "ffcf0b23c75b32d5",
        pattern: "n(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L71",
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
        index: 15734usize,
        id: "f814571923da893c",
        pattern: "<(/?)([A-Z][A-Za-z0-9]*)\\b[^>]*?/?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/doc_chunked_raw.go#L23",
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
        index: 15989usize,
        id: "c58988c9e53855a1",
        pattern: "@Part(\\d) # (.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Justomoriconi/Arquitectura-Software-I/blob/2b7dfeb7c83fe22eeb768cc49e48bf0cd5cbdf12/pkg/mod/golang.org/x/text@v0.7.0/unicode/norm/ucd_test.go#L102",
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
        index: 3609usize,
        id: "36a3576bcb3de707",
        pattern: "/\\.s\\.PGSQL\\.\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/common/postgresql/config.go",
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
        index: 13016usize,
        id: "ad3e2598f24cfeec",
        pattern: "__\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/ospkg/redhat/redhat.go",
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
        index: 15843usize,
        id: "7d0f85c0970f62c7",
        pattern: "(?s)COPY\\s+\\S[^\\n]*\\n.*?^\\\\\\.\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L88",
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
        index: 12993usize,
        id: "bfa1c469a8a15ec7",
        pattern: "_\\d+_\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/cloudwatch/cloudwatch.go",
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
        index: 13486usize,
        id: "9aaed83b1b6b3fe8",
        pattern: "iqn\\.\\d{4}-\\d{2}\\.([[:alnum:]-.]+)(:[^,;*&$|\\s]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 4438usize,
        id: "c6bb7d286018ce84",
        pattern: "<p[^>]*?>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 4383usize,
        id: "d8f2ce5db854fd23",
        pattern: "<div[^>]*?>$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/page/page_markup.go",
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
        index: 15971usize,
        id: "edd4e2fe5d98a734",
        pattern: "(?m)//.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L25",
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
    fn setup_rust_e3bdb1b3cf8a51a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3BDB1B3CF8A51A6,
        GROUP_NAME,
        "count_rust_bmati_na_s_tevilka_e3bdb1b3cf8a51a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3bdb1b3cf8a51a6)]
    fn rust_e3bdb1b3cf8a51a6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3bdb1b3cf8a51a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3bdb1b3cf8a51a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3BDB1B3CF8A51A6,
        GROUP_NAME,
        "count_rust_bmati_na_s_tevilka_e3bdb1b3cf8a51a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3bdb1b3cf8a51a6)]
    fn reference_e3bdb1b3cf8a51a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3bdb1b3cf8a51a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a0d59cb2613efdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0A0D59CB2613EFDB, GROUP_NAME, "count_rust_b_w_b_0a0d59cb2613efdb")]
    #[bench::empty(args = (0usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a0d59cb2613efdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a0d59cb2613efdb)]
    fn rust_0a0d59cb2613efdb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a0d59cb2613efdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a0d59cb2613efdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A0D59CB2613EFDB,
        GROUP_NAME,
        "count_rust_b_w_b_0a0d59cb2613efdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a0d59cb2613efdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a0d59cb2613efdb)]
    fn reference_0a0d59cb2613efdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a0d59cb2613efdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cac3f2a384c22588(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAC3F2A384C22588,
        GROUP_NAME,
        "count_rust_i_tablespace_s_w_cac3f2a384c22588"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cac3f2a384c22588)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cac3f2a384c22588)]
    fn rust_cac3f2a384c22588(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cac3f2a384c22588"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cac3f2a384c22588(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAC3F2A384C22588,
        GROUP_NAME,
        "count_rust_i_tablespace_s_w_cac3f2a384c22588"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cac3f2a384c22588)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cac3f2a384c22588)]
    fn reference_cac3f2a384c22588(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cac3f2a384c22588"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70eb4c59d93caa92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70EB4C59D93CAA92, GROUP_NAME, "count_rust_s_70eb4c59d93caa92")]
    #[bench::empty(args = (0usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70eb4c59d93caa92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70eb4c59d93caa92)]
    fn rust_70eb4c59d93caa92(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70eb4c59d93caa92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70eb4c59d93caa92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70EB4C59D93CAA92,
        GROUP_NAME,
        "count_rust_s_70eb4c59d93caa92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70eb4c59d93caa92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70eb4c59d93caa92)]
    fn reference_70eb4c59d93caa92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70eb4c59d93caa92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4bfff8591063ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4BFFF8591063EA0,
        GROUP_NAME,
        "count_rust_is_s_sortkey_b_b4bfff8591063ea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4bfff8591063ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4bfff8591063ea0)]
    fn rust_b4bfff8591063ea0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4bfff8591063ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4bfff8591063ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4BFFF8591063EA0,
        GROUP_NAME,
        "count_rust_is_s_sortkey_b_b4bfff8591063ea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4bfff8591063ea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4bfff8591063ea0)]
    fn reference_b4bfff8591063ea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4bfff8591063ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_facc76613078872e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FACC76613078872E,
        GROUP_NAME,
        "count_rust_d_d_g_a_facc76613078872e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_facc76613078872e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_facc76613078872e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_facc76613078872e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_facc76613078872e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_facc76613078872e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_facc76613078872e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_facc76613078872e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_facc76613078872e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_facc76613078872e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_facc76613078872e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_facc76613078872e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_facc76613078872e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_facc76613078872e)]
    fn rust_facc76613078872e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_facc76613078872e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_facc76613078872e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FACC76613078872E,
        GROUP_NAME,
        "count_rust_d_d_g_a_facc76613078872e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_facc76613078872e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_facc76613078872e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_facc76613078872e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_facc76613078872e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_facc76613078872e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_facc76613078872e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_facc76613078872e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_facc76613078872e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_facc76613078872e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_facc76613078872e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_facc76613078872e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_facc76613078872e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_facc76613078872e)]
    fn reference_facc76613078872e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_facc76613078872e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3348bf58009b7097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3348BF58009B7097,
        GROUP_NAME,
        "count_rust_pattern_3348bf58009b7097"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3348bf58009b7097)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3348bf58009b7097)]
    fn rust_3348bf58009b7097(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3348bf58009b7097"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3348bf58009b7097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3348BF58009B7097,
        GROUP_NAME,
        "count_rust_pattern_3348bf58009b7097"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3348bf58009b7097)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3348bf58009b7097)]
    fn reference_3348bf58009b7097(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3348bf58009b7097"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0f8dff529f84d3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0F8DFF529F84D3F,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_e0f8dff529f84d3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0f8dff529f84d3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0f8dff529f84d3f)]
    fn rust_e0f8dff529f84d3f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0f8dff529f84d3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0f8dff529f84d3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0F8DFF529F84D3F,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_e0f8dff529f84d3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0f8dff529f84d3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0f8dff529f84d3f)]
    fn reference_e0f8dff529f84d3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0f8dff529f84d3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d03d84e15e46f4cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D03D84E15E46F4CF,
        GROUP_NAME,
        "count_rust_pattern_d03d84e15e46f4cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d03d84e15e46f4cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d03d84e15e46f4cf)]
    fn rust_d03d84e15e46f4cf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d03d84e15e46f4cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d03d84e15e46f4cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D03D84E15E46F4CF,
        GROUP_NAME,
        "count_rust_pattern_d03d84e15e46f4cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d03d84e15e46f4cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d03d84e15e46f4cf)]
    fn reference_d03d84e15e46f4cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d03d84e15e46f4cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2e8a6430e4ae49b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A2E8A6430E4AE49B, GROUP_NAME, "count_rust_class_a2e8a6430e4ae49b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2e8a6430e4ae49b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2e8a6430e4ae49b)]
    fn rust_a2e8a6430e4ae49b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2e8a6430e4ae49b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2e8a6430e4ae49b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2E8A6430E4AE49B,
        GROUP_NAME,
        "count_rust_class_a2e8a6430e4ae49b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2e8a6430e4ae49b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2e8a6430e4ae49b)]
    fn reference_a2e8a6430e4ae49b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2e8a6430e4ae49b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8a6ae4db83d04fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8A6AE4DB83D04FB,
        GROUP_NAME,
        "count_rust_s_final_e8a6ae4db83d04fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8a6ae4db83d04fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8a6ae4db83d04fb)]
    fn rust_e8a6ae4db83d04fb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8a6ae4db83d04fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8a6ae4db83d04fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8A6AE4DB83D04FB,
        GROUP_NAME,
        "count_rust_s_final_e8a6ae4db83d04fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8a6ae4db83d04fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8a6ae4db83d04fb)]
    fn reference_e8a6ae4db83d04fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8a6ae4db83d04fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94dd466a981d72c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_94DD466A981D72C7, GROUP_NAME, "count_rust_s_94dd466a981d72c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94dd466a981d72c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94dd466a981d72c7)]
    fn rust_94dd466a981d72c7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94dd466a981d72c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94dd466a981d72c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94DD466A981D72C7,
        GROUP_NAME,
        "count_rust_s_94dd466a981d72c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94dd466a981d72c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94dd466a981d72c7)]
    fn reference_94dd466a981d72c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94dd466a981d72c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6e4d39d1c205f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D6E4D39D1C205F78, GROUP_NAME, "count_rust_s_d_d6e4d39d1c205f78")]
    #[bench::empty(args = (0usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6e4d39d1c205f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6e4d39d1c205f78)]
    fn rust_d6e4d39d1c205f78(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6e4d39d1c205f78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6e4d39d1c205f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6E4D39D1C205F78,
        GROUP_NAME,
        "count_rust_s_d_d6e4d39d1c205f78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6e4d39d1c205f78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6e4d39d1c205f78)]
    fn reference_d6e4d39d1c205f78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6e4d39d1c205f78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59786698d3f564e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_59786698D3F564E4, GROUP_NAME, "count_rust_1_6_59786698d3f564e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59786698d3f564e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59786698d3f564e4)]
    fn rust_59786698d3f564e4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59786698d3f564e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59786698d3f564e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59786698D3F564E4,
        GROUP_NAME,
        "count_rust_1_6_59786698d3f564e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59786698d3f564e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59786698d3f564e4)]
    fn reference_59786698d3f564e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59786698d3f564e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4962e6785836da0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4962E6785836DA0F,
        GROUP_NAME,
        "count_rust_i_mon_s_s_4962e6785836da0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4962e6785836da0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4962e6785836da0f)]
    fn rust_4962e6785836da0f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4962e6785836da0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4962e6785836da0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4962E6785836DA0F,
        GROUP_NAME,
        "count_rust_i_mon_s_s_4962e6785836da0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4962e6785836da0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4962e6785836da0f)]
    fn reference_4962e6785836da0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4962e6785836da0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a88088b6621778a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A88088B6621778A4,
        GROUP_NAME,
        "count_rust_i_s_s_d_a88088b6621778a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a88088b6621778a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a88088b6621778a4)]
    fn rust_a88088b6621778a4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a88088b6621778a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a88088b6621778a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A88088B6621778A4,
        GROUP_NAME,
        "count_rust_i_s_s_d_a88088b6621778a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a88088b6621778a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a88088b6621778a4)]
    fn reference_a88088b6621778a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a88088b6621778a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9e83c5776d6660e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9E83C5776D6660E,
        GROUP_NAME,
        "count_rust_i_s_s_d_d9e83c5776d6660e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9e83c5776d6660e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9e83c5776d6660e)]
    fn rust_d9e83c5776d6660e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9e83c5776d6660e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9e83c5776d6660e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9E83C5776D6660E,
        GROUP_NAME,
        "count_rust_i_s_s_d_d9e83c5776d6660e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9e83c5776d6660e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9e83c5776d6660e)]
    fn reference_d9e83c5776d6660e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9e83c5776d6660e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9694130f276c8000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9694130F276C8000, GROUP_NAME, "count_rust_b_w_b_9694130f276c8000")]
    #[bench::empty(args = (0usize), setup = setup_rust_9694130f276c8000)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9694130f276c8000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9694130f276c8000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9694130f276c8000)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9694130f276c8000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9694130f276c8000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9694130f276c8000)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9694130f276c8000)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9694130f276c8000)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9694130f276c8000)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9694130f276c8000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9694130f276c8000)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9694130f276c8000)]
    fn rust_9694130f276c8000(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9694130f276c8000"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9694130f276c8000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9694130F276C8000,
        GROUP_NAME,
        "count_rust_b_w_b_9694130f276c8000"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9694130f276c8000)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9694130f276c8000)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9694130f276c8000)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9694130f276c8000)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9694130f276c8000)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9694130f276c8000)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9694130f276c8000)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9694130f276c8000)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9694130f276c8000)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9694130f276c8000)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9694130f276c8000)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9694130f276c8000)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9694130f276c8000)]
    fn reference_9694130f276c8000(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9694130f276c8000"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d03703ca477a600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D03703CA477A600,
        GROUP_NAME,
        "count_rust_line_0_9_column_9d03703ca477a600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d03703ca477a600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d03703ca477a600)]
    fn rust_9d03703ca477a600(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d03703ca477a600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d03703ca477a600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D03703CA477A600,
        GROUP_NAME,
        "count_rust_line_0_9_column_9d03703ca477a600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d03703ca477a600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d03703ca477a600)]
    fn reference_9d03703ca477a600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d03703ca477a600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68ae8e94b01deafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68AE8E94B01DEAFE, GROUP_NAME, "count_rust_d_68ae8e94b01deafe")]
    #[bench::empty(args = (0usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68ae8e94b01deafe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68ae8e94b01deafe)]
    fn rust_68ae8e94b01deafe(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68ae8e94b01deafe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68ae8e94b01deafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68AE8E94B01DEAFE,
        GROUP_NAME,
        "count_rust_d_68ae8e94b01deafe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68ae8e94b01deafe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68ae8e94b01deafe)]
    fn reference_68ae8e94b01deafe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68ae8e94b01deafe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a449e52b321b7bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A449E52B321B7BB,
        GROUP_NAME,
        "count_rust_session_8a449e52b321b7bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a449e52b321b7bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a449e52b321b7bb)]
    fn rust_8a449e52b321b7bb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a449e52b321b7bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a449e52b321b7bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A449E52B321B7BB,
        GROUP_NAME,
        "count_rust_session_8a449e52b321b7bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a449e52b321b7bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a449e52b321b7bb)]
    fn reference_8a449e52b321b7bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a449e52b321b7bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffcf0b23c75b32d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFCF0B23C75B32D5, GROUP_NAME, "count_rust_n_d_ffcf0b23c75b32d5")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffcf0b23c75b32d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffcf0b23c75b32d5)]
    fn rust_ffcf0b23c75b32d5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffcf0b23c75b32d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffcf0b23c75b32d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFCF0B23C75B32D5,
        GROUP_NAME,
        "count_rust_n_d_ffcf0b23c75b32d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffcf0b23c75b32d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffcf0b23c75b32d5)]
    fn reference_ffcf0b23c75b32d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffcf0b23c75b32d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f814571923da893c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F814571923DA893C,
        GROUP_NAME,
        "count_rust_a_z_a_za_f814571923da893c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f814571923da893c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f814571923da893c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f814571923da893c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f814571923da893c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f814571923da893c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f814571923da893c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f814571923da893c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f814571923da893c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f814571923da893c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f814571923da893c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f814571923da893c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f814571923da893c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f814571923da893c)]
    fn rust_f814571923da893c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f814571923da893c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f814571923da893c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F814571923DA893C,
        GROUP_NAME,
        "count_rust_a_z_a_za_f814571923da893c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f814571923da893c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f814571923da893c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f814571923da893c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f814571923da893c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f814571923da893c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f814571923da893c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f814571923da893c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f814571923da893c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f814571923da893c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f814571923da893c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f814571923da893c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f814571923da893c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f814571923da893c)]
    fn reference_f814571923da893c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f814571923da893c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c58988c9e53855a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C58988C9E53855A1,
        GROUP_NAME,
        "count_rust_part_d_c58988c9e53855a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c58988c9e53855a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c58988c9e53855a1)]
    fn rust_c58988c9e53855a1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c58988c9e53855a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c58988c9e53855a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C58988C9E53855A1,
        GROUP_NAME,
        "count_rust_part_d_c58988c9e53855a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c58988c9e53855a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c58988c9e53855a1)]
    fn reference_c58988c9e53855a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c58988c9e53855a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36a3576bcb3de707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36A3576BCB3DE707,
        GROUP_NAME,
        "count_rust_s_pgsql_d_36a3576bcb3de707"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36a3576bcb3de707)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36a3576bcb3de707)]
    fn rust_36a3576bcb3de707(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36a3576bcb3de707"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36a3576bcb3de707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36A3576BCB3DE707,
        GROUP_NAME,
        "count_rust_s_pgsql_d_36a3576bcb3de707"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36a3576bcb3de707)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36a3576bcb3de707)]
    fn reference_36a3576bcb3de707(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36a3576bcb3de707"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad3e2598f24cfeec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD3E2598F24CFEEC, GROUP_NAME, "count_rust_d_ad3e2598f24cfeec")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad3e2598f24cfeec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad3e2598f24cfeec)]
    fn rust_ad3e2598f24cfeec(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad3e2598f24cfeec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad3e2598f24cfeec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD3E2598F24CFEEC,
        GROUP_NAME,
        "count_rust_d_ad3e2598f24cfeec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad3e2598f24cfeec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad3e2598f24cfeec)]
    fn reference_ad3e2598f24cfeec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad3e2598f24cfeec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d0f85c0970f62c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D0F85C0970F62C7,
        GROUP_NAME,
        "count_rust_s_copy_s_s_7d0f85c0970f62c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d0f85c0970f62c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d0f85c0970f62c7)]
    fn rust_7d0f85c0970f62c7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d0f85c0970f62c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d0f85c0970f62c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D0F85C0970F62C7,
        GROUP_NAME,
        "count_rust_s_copy_s_s_7d0f85c0970f62c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d0f85c0970f62c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d0f85c0970f62c7)]
    fn reference_7d0f85c0970f62c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d0f85c0970f62c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfa1c469a8a15ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BFA1C469A8A15EC7, GROUP_NAME, "count_rust_d_d_bfa1c469a8a15ec7")]
    #[bench::empty(args = (0usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfa1c469a8a15ec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfa1c469a8a15ec7)]
    fn rust_bfa1c469a8a15ec7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfa1c469a8a15ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfa1c469a8a15ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFA1C469A8A15EC7,
        GROUP_NAME,
        "count_rust_d_d_bfa1c469a8a15ec7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfa1c469a8a15ec7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfa1c469a8a15ec7)]
    fn reference_bfa1c469a8a15ec7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfa1c469a8a15ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aaed83b1b6b3fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AAED83B1B6B3FE8,
        GROUP_NAME,
        "count_rust_iqn_d_4_d_9aaed83b1b6b3fe8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aaed83b1b6b3fe8)]
    fn rust_9aaed83b1b6b3fe8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aaed83b1b6b3fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aaed83b1b6b3fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AAED83B1B6B3FE8,
        GROUP_NAME,
        "count_rust_iqn_d_4_d_9aaed83b1b6b3fe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aaed83b1b6b3fe8)]
    fn reference_9aaed83b1b6b3fe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aaed83b1b6b3fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6bb7d286018ce84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6BB7D286018CE84, GROUP_NAME, "count_rust_p_c6bb7d286018ce84")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6bb7d286018ce84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6bb7d286018ce84)]
    fn rust_c6bb7d286018ce84(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6bb7d286018ce84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6bb7d286018ce84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6BB7D286018CE84,
        GROUP_NAME,
        "count_rust_p_c6bb7d286018ce84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6bb7d286018ce84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6bb7d286018ce84)]
    fn reference_c6bb7d286018ce84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6bb7d286018ce84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8f2ce5db854fd23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8F2CE5DB854FD23, GROUP_NAME, "count_rust_div_d8f2ce5db854fd23")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8f2ce5db854fd23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8f2ce5db854fd23)]
    fn rust_d8f2ce5db854fd23(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8f2ce5db854fd23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8f2ce5db854fd23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8F2CE5DB854FD23,
        GROUP_NAME,
        "count_rust_div_d8f2ce5db854fd23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8f2ce5db854fd23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8f2ce5db854fd23)]
    fn reference_d8f2ce5db854fd23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8f2ce5db854fd23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edd4e2fe5d98a734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EDD4E2FE5D98A734, GROUP_NAME, "count_rust_m_edd4e2fe5d98a734")]
    #[bench::empty(args = (0usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edd4e2fe5d98a734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edd4e2fe5d98a734)]
    fn rust_edd4e2fe5d98a734(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edd4e2fe5d98a734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edd4e2fe5d98a734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDD4E2FE5D98A734,
        GROUP_NAME,
        "count_rust_m_edd4e2fe5d98a734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edd4e2fe5d98a734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edd4e2fe5d98a734)]
    fn reference_edd4e2fe5d98a734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edd4e2fe5d98a734"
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
                criterion::BenchmarkId::new(RUST_E3BDB1B3CF8A51A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3bdb1b3cf8a51a6(regime);
                    bencher.iter(|| rust_e3bdb1b3cf8a51a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3BDB1B3CF8A51A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3bdb1b3cf8a51a6(regime);
                    bencher.iter(|| reference_e3bdb1b3cf8a51a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A0D59CB2613EFDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a0d59cb2613efdb(regime);
                    bencher.iter(|| rust_0a0d59cb2613efdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A0D59CB2613EFDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a0d59cb2613efdb(regime);
                    bencher.iter(|| reference_0a0d59cb2613efdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAC3F2A384C22588.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cac3f2a384c22588(regime);
                    bencher.iter(|| rust_cac3f2a384c22588(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAC3F2A384C22588.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cac3f2a384c22588(regime);
                    bencher.iter(|| reference_cac3f2a384c22588(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70EB4C59D93CAA92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70eb4c59d93caa92(regime);
                    bencher.iter(|| rust_70eb4c59d93caa92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70EB4C59D93CAA92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70eb4c59d93caa92(regime);
                    bencher.iter(|| reference_70eb4c59d93caa92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4BFFF8591063EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4bfff8591063ea0(regime);
                    bencher.iter(|| rust_b4bfff8591063ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4BFFF8591063EA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4bfff8591063ea0(regime);
                    bencher.iter(|| reference_b4bfff8591063ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FACC76613078872E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_facc76613078872e(regime);
                    bencher.iter(|| rust_facc76613078872e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FACC76613078872E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_facc76613078872e(regime);
                    bencher.iter(|| reference_facc76613078872e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3348BF58009B7097.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3348bf58009b7097(regime);
                    bencher.iter(|| rust_3348bf58009b7097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3348BF58009B7097.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3348bf58009b7097(regime);
                    bencher.iter(|| reference_3348bf58009b7097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0F8DFF529F84D3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0f8dff529f84d3f(regime);
                    bencher.iter(|| rust_e0f8dff529f84d3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0F8DFF529F84D3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0f8dff529f84d3f(regime);
                    bencher.iter(|| reference_e0f8dff529f84d3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D03D84E15E46F4CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d03d84e15e46f4cf(regime);
                    bencher.iter(|| rust_d03d84e15e46f4cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D03D84E15E46F4CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d03d84e15e46f4cf(regime);
                    bencher.iter(|| reference_d03d84e15e46f4cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2E8A6430E4AE49B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2e8a6430e4ae49b(regime);
                    bencher.iter(|| rust_a2e8a6430e4ae49b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2E8A6430E4AE49B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2e8a6430e4ae49b(regime);
                    bencher.iter(|| reference_a2e8a6430e4ae49b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8A6AE4DB83D04FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8a6ae4db83d04fb(regime);
                    bencher.iter(|| rust_e8a6ae4db83d04fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8A6AE4DB83D04FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8a6ae4db83d04fb(regime);
                    bencher.iter(|| reference_e8a6ae4db83d04fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94DD466A981D72C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94dd466a981d72c7(regime);
                    bencher.iter(|| rust_94dd466a981d72c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94DD466A981D72C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94dd466a981d72c7(regime);
                    bencher.iter(|| reference_94dd466a981d72c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6E4D39D1C205F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6e4d39d1c205f78(regime);
                    bencher.iter(|| rust_d6e4d39d1c205f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6E4D39D1C205F78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6e4d39d1c205f78(regime);
                    bencher.iter(|| reference_d6e4d39d1c205f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59786698D3F564E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59786698d3f564e4(regime);
                    bencher.iter(|| rust_59786698d3f564e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59786698D3F564E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59786698d3f564e4(regime);
                    bencher.iter(|| reference_59786698d3f564e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4962E6785836DA0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4962e6785836da0f(regime);
                    bencher.iter(|| rust_4962e6785836da0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4962E6785836DA0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4962e6785836da0f(regime);
                    bencher.iter(|| reference_4962e6785836da0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A88088B6621778A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a88088b6621778a4(regime);
                    bencher.iter(|| rust_a88088b6621778a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A88088B6621778A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a88088b6621778a4(regime);
                    bencher.iter(|| reference_a88088b6621778a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9E83C5776D6660E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9e83c5776d6660e(regime);
                    bencher.iter(|| rust_d9e83c5776d6660e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9E83C5776D6660E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9e83c5776d6660e(regime);
                    bencher.iter(|| reference_d9e83c5776d6660e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9694130F276C8000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9694130f276c8000(regime);
                    bencher.iter(|| rust_9694130f276c8000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9694130F276C8000.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9694130f276c8000(regime);
                    bencher.iter(|| reference_9694130f276c8000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D03703CA477A600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d03703ca477a600(regime);
                    bencher.iter(|| rust_9d03703ca477a600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D03703CA477A600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d03703ca477a600(regime);
                    bencher.iter(|| reference_9d03703ca477a600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68AE8E94B01DEAFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68ae8e94b01deafe(regime);
                    bencher.iter(|| rust_68ae8e94b01deafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68AE8E94B01DEAFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68ae8e94b01deafe(regime);
                    bencher.iter(|| reference_68ae8e94b01deafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A449E52B321B7BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a449e52b321b7bb(regime);
                    bencher.iter(|| rust_8a449e52b321b7bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A449E52B321B7BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a449e52b321b7bb(regime);
                    bencher.iter(|| reference_8a449e52b321b7bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFCF0B23C75B32D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffcf0b23c75b32d5(regime);
                    bencher.iter(|| rust_ffcf0b23c75b32d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFCF0B23C75B32D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffcf0b23c75b32d5(regime);
                    bencher.iter(|| reference_ffcf0b23c75b32d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F814571923DA893C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f814571923da893c(regime);
                    bencher.iter(|| rust_f814571923da893c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F814571923DA893C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f814571923da893c(regime);
                    bencher.iter(|| reference_f814571923da893c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C58988C9E53855A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c58988c9e53855a1(regime);
                    bencher.iter(|| rust_c58988c9e53855a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C58988C9E53855A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c58988c9e53855a1(regime);
                    bencher.iter(|| reference_c58988c9e53855a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36A3576BCB3DE707.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36a3576bcb3de707(regime);
                    bencher.iter(|| rust_36a3576bcb3de707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36A3576BCB3DE707.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36a3576bcb3de707(regime);
                    bencher.iter(|| reference_36a3576bcb3de707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD3E2598F24CFEEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad3e2598f24cfeec(regime);
                    bencher.iter(|| rust_ad3e2598f24cfeec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD3E2598F24CFEEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad3e2598f24cfeec(regime);
                    bencher.iter(|| reference_ad3e2598f24cfeec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D0F85C0970F62C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d0f85c0970f62c7(regime);
                    bencher.iter(|| rust_7d0f85c0970f62c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D0F85C0970F62C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d0f85c0970f62c7(regime);
                    bencher.iter(|| reference_7d0f85c0970f62c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFA1C469A8A15EC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfa1c469a8a15ec7(regime);
                    bencher.iter(|| rust_bfa1c469a8a15ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFA1C469A8A15EC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfa1c469a8a15ec7(regime);
                    bencher.iter(|| reference_bfa1c469a8a15ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AAED83B1B6B3FE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aaed83b1b6b3fe8(regime);
                    bencher.iter(|| rust_9aaed83b1b6b3fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AAED83B1B6B3FE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aaed83b1b6b3fe8(regime);
                    bencher.iter(|| reference_9aaed83b1b6b3fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6BB7D286018CE84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6bb7d286018ce84(regime);
                    bencher.iter(|| rust_c6bb7d286018ce84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6BB7D286018CE84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6bb7d286018ce84(regime);
                    bencher.iter(|| reference_c6bb7d286018ce84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8F2CE5DB854FD23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8f2ce5db854fd23(regime);
                    bencher.iter(|| rust_d8f2ce5db854fd23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8F2CE5DB854FD23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8f2ce5db854fd23(regime);
                    bencher.iter(|| reference_d8f2ce5db854fd23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDD4E2FE5D98A734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edd4e2fe5d98a734(regime);
                    bencher.iter(|| rust_edd4e2fe5d98a734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDD4E2FE5D98A734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edd4e2fe5d98a734(regime);
                    bencher.iter(|| reference_edd4e2fe5d98a734(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E3BDB1B3CF8A51A6 , REFERENCE_E3BDB1B3CF8A51A6 , RUST_0A0D59CB2613EFDB , REFERENCE_0A0D59CB2613EFDB , RUST_CAC3F2A384C22588 , REFERENCE_CAC3F2A384C22588 , RUST_70EB4C59D93CAA92 , REFERENCE_70EB4C59D93CAA92 , RUST_B4BFFF8591063EA0 , REFERENCE_B4BFFF8591063EA0 , RUST_FACC76613078872E , REFERENCE_FACC76613078872E , RUST_3348BF58009B7097 , REFERENCE_3348BF58009B7097 , RUST_E0F8DFF529F84D3F , REFERENCE_E0F8DFF529F84D3F , RUST_D03D84E15E46F4CF , REFERENCE_D03D84E15E46F4CF , RUST_A2E8A6430E4AE49B , REFERENCE_A2E8A6430E4AE49B , RUST_E8A6AE4DB83D04FB , REFERENCE_E8A6AE4DB83D04FB , RUST_94DD466A981D72C7 , REFERENCE_94DD466A981D72C7 , RUST_D6E4D39D1C205F78 , REFERENCE_D6E4D39D1C205F78 , RUST_59786698D3F564E4 , REFERENCE_59786698D3F564E4 , RUST_4962E6785836DA0F , REFERENCE_4962E6785836DA0F , RUST_A88088B6621778A4 , REFERENCE_A88088B6621778A4 , RUST_D9E83C5776D6660E , REFERENCE_D9E83C5776D6660E , RUST_9694130F276C8000 , REFERENCE_9694130F276C8000 , RUST_9D03703CA477A600 , REFERENCE_9D03703CA477A600 , RUST_68AE8E94B01DEAFE , REFERENCE_68AE8E94B01DEAFE , RUST_8A449E52B321B7BB , REFERENCE_8A449E52B321B7BB , RUST_FFCF0B23C75B32D5 , REFERENCE_FFCF0B23C75B32D5 , RUST_F814571923DA893C , REFERENCE_F814571923DA893C , RUST_C58988C9E53855A1 , REFERENCE_C58988C9E53855A1 , RUST_36A3576BCB3DE707 , REFERENCE_36A3576BCB3DE707 , RUST_AD3E2598F24CFEEC , REFERENCE_AD3E2598F24CFEEC , RUST_7D0F85C0970F62C7 , REFERENCE_7D0F85C0970F62C7 , RUST_BFA1C469A8A15EC7 , REFERENCE_BFA1C469A8A15EC7 , RUST_9AAED83B1B6B3FE8 , REFERENCE_9AAED83B1B6B3FE8 , RUST_C6BB7D286018CE84 , REFERENCE_C6BB7D286018CE84 , RUST_D8F2CE5DB854FD23 , REFERENCE_D8F2CE5DB854FD23 , RUST_EDD4E2FE5D98A734 , REFERENCE_EDD4E2FE5D98A734] , } , } ,);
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
