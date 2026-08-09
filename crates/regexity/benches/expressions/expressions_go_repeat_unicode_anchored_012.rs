//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_012";
regexity::regex!(
    Native0,
    "(?i)\\bAdószám\\s*[:#]?\\s*\\d{8}-\\d-\\d{2}\\b",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?i)\\bAdószám\\s*[:#]?\\s*\\d{8}-\\d-\\d{2}\\b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\b[A-Z][A-Z0-9]{1,9}-\\d+\\b", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\b[A-Z][A-Z0-9]{1,9}-\\d+\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\b[45]\\d{2}\\b", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\b[45]\\d{2}\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)\\bCégjegyzékszám\\s*[:#]?\\s*\\d{2}[\\s-]?\\d{2}[\\s-]?\\d{6}\\b",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?i)\\bCégjegyzékszám\\s*[:#]?\\s*\\d{2}[\\s-]?\\d{2}[\\s-]?\\d{6}\\b",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)\\bY-tunnus\\s*:?\\s*\\d{7}-\\d\\b",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?i)\\bY-tunnus\\s*:?\\s*\\d{7}-\\d\\b",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\b\\d+d\\b", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\b\\d+d\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\b\\d+:\\d+\\b", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\b\\d+:\\d+\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\b\\S+@\\S+\\b", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\b\\S+@\\S+\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\b\\d{6}\\b", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b\\d{6}\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(?:CNPJ)?\\s*[:#]?\\s*\\d{2}\\.\\d{3}\\.\\d{3}/\\d{4}-\\d{2}\\b",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(?:CNPJ)?\\s*[:#]?\\s*\\d{2}\\.\\d{3}\\.\\d{3}/\\d{4}-\\d{2}\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)\\bSIREN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)\\bSIREN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?i)\\b[a-z]:\\\\\\S+", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?i)\\b[a-z]:\\\\\\S+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\bdns=(\\d+\\.\\d+\\.\\d+\\.\\d+)\\b",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\bdns=(\\d+\\.\\d+\\.\\d+\\.\\d+)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\burl=([^;]+)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\burl=([^;]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\bES[A-Z0-9]\\d{7}[A-Z0-9]\\b", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\bES[A-Z0-9]\\d{7}[A-Z0-9]\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\bzsh\\s+(\\d+\\.\\d+)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\bzsh\\s+(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\bversion\\s+(\\d+\\.\\d+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\bversion\\s+(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bBG\\d{9,10}\\b", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bBG\\d{9,10}\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bSK\\d{10}\\b", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bSK\\d{10}\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\bRO\\d{2,10}\\b", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\bRO\\d{2,10}\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\bDK\\d{8}\\b", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\bDK\\d{8}\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\bGB\\d{9}\\b", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\bGB\\d{9}\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\bIT\\d{11}\\b", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\bIT\\d{11}\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\bLV\\d{11}\\b", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\bLV\\d{11}\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bEL\\d{9}\\b", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bEL\\d{9}\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\bHR\\d{11}\\b", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\bHR\\d{11}\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\bEE\\d{9}\\b", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\bEE\\d{9}\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\bLU\\d{8}\\b", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\bLU\\d{8}\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\bPL\\d{10}\\b", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\bPL\\d{10}\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\bDE\\d{9}\\b", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\bDE\\d{9}\\b", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\bCZ\\d{8,10}\\b", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\bCZ\\d{8,10}\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\bPT\\d{9}\\b", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\bPT\\d{9}\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16296usize,
        id: "eb1be47e3f1f6dff",
        pattern: "(?i)\\bAdószám\\s*[:#]?\\s*\\d{8}-\\d-\\d{2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L353",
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
        index: 16686usize,
        id: "764a0780ab510a63",
        pattern: "\\b[A-Z][A-Z0-9]{1,9}-\\d+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L62",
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
        index: 16694usize,
        id: "ffd518018981ba00",
        pattern: "\\b[45]\\d{2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L73",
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
        index: 16297usize,
        id: "cfa9e97318e10ece",
        pattern: "(?i)\\bCégjegyzékszám\\s*[:#]?\\s*\\d{2}[\\s-]?\\d{2}[\\s-]?\\d{6}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L360",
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
        index: 16294usize,
        id: "eb950cc7f0d90d90",
        pattern: "(?i)\\bY-tunnus\\s*:?\\s*\\d{7}-\\d\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L325",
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
        index: 16162usize,
        id: "1836767b388b751e",
        pattern: "\\b\\d+d\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cybertec-postgresql/pg_hardstorage/blob/6179c4f9ff841709eec98ad7393a9fd2021e2759/internal/cli/flag_consistency_test.go#L57",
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
        index: 15679usize,
        id: "6f80109f5eb1c981",
        pattern: "\\b\\d+:\\d+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L87",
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
        index: 16495usize,
        id: "d4ab8b7f7344c9fb",
        pattern: "\\b\\S+@\\S+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L28",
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
        index: 16223usize,
        id: "a6d7d68ee678e32b",
        pattern: "\\b\\d{6}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L303",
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
        index: 16310usize,
        id: "278e6ca327f22071",
        pattern: "\\b(?:CNPJ)?\\s*[:#]?\\s*\\d{2}\\.\\d{3}\\.\\d{3}/\\d{4}-\\d{2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L561",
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
        index: 16279usize,
        id: "ae187035a28f2428",
        pattern: "(?i)\\bSIREN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L159",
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
        index: 16489usize,
        id: "d916310c04697ffa",
        pattern: "(?i)\\b[a-z]:\\\\\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L22",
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
        index: 7890usize,
        id: "8974ae1ae6cbaf96",
        pattern: "\\bdns=(\\d+\\.\\d+\\.\\d+\\.\\d+)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/net/dns/manager_plan9.go",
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
        index: 8002usize,
        id: "f7919d10edbcb32c",
        pattern: "\\burl=([^;]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/factory/default.go",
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
        index: 16248usize,
        id: "5b4b6a37d6e1c182",
        pattern: "\\bES[A-Z0-9]\\d{7}[A-Z0-9]\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L48",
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
        index: 16410usize,
        id: "99860b0e82036cc9",
        pattern: "\\bzsh\\s+(\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wavetermdev/waveterm/blob/a4447c1563b2df285ab89e76c82f91e1a1a49c1e/pkg/util/shellutil/shellutil.go#L484",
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
        index: 16409usize,
        id: "cae79dbce81ecf0a",
        pattern: "\\bversion\\s+(\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wavetermdev/waveterm/blob/a4447c1563b2df285ab89e76c82f91e1a1a49c1e/pkg/util/shellutil/shellutil.go#L483",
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
        index: 16241usize,
        id: "46508a11da2b7aa6",
        pattern: "\\bBG\\d{9,10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L41",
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
        index: 16266usize,
        id: "51e2cb6a87d2058c",
        pattern: "\\bSK\\d{10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L81",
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
        index: 16263usize,
        id: "608e01c5709f02eb",
        pattern: "\\bRO\\d{2,10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L73",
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
        index: 16245usize,
        id: "622cbc338c18fd4e",
        pattern: "\\bDK\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L45",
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
        index: 16251usize,
        id: "6b9b22665fc74d27",
        pattern: "\\bGB\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L56",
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
        index: 16255usize,
        id: "6d0897e7073a5d8e",
        pattern: "\\bIT\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L60",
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
        index: 16258usize,
        id: "75874c672f3087d5",
        pattern: "\\bLV\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L63",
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
        index: 16247usize,
        id: "7c35c1e025cc3b47",
        pattern: "\\bEL\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L47",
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
        index: 16252usize,
        id: "7e2da19ba7161efd",
        pattern: "\\bHR\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L57",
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
        index: 16246usize,
        id: "8d7ba431f9926ef6",
        pattern: "\\bEE\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L46",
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
        index: 16257usize,
        id: "9b0cdbec40b609a8",
        pattern: "\\bLU\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L62",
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
        index: 16261usize,
        id: "a435c404f15d306a",
        pattern: "\\bPL\\d{10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L71",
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
        index: 16244usize,
        id: "aa2198849f5160b9",
        pattern: "\\bDE\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L44",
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
        index: 16243usize,
        id: "af3572d9ec22adeb",
        pattern: "\\bCZ\\d{8,10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L43",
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
        index: 16262usize,
        id: "bb6fd0f8e2630c2c",
        pattern: "\\bPT\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L72",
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
    fn setup_rust_eb1be47e3f1f6dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB1BE47E3F1F6DFF,
        GROUP_NAME,
        "count_rust_i_bad_sz_m_eb1be47e3f1f6dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb1be47e3f1f6dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb1be47e3f1f6dff)]
    fn rust_eb1be47e3f1f6dff(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb1be47e3f1f6dff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb1be47e3f1f6dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB1BE47E3F1F6DFF,
        GROUP_NAME,
        "count_rust_i_bad_sz_m_eb1be47e3f1f6dff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb1be47e3f1f6dff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb1be47e3f1f6dff)]
    fn reference_eb1be47e3f1f6dff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb1be47e3f1f6dff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_764a0780ab510a63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_764A0780AB510A63,
        GROUP_NAME,
        "count_rust_b_a_z_a_764a0780ab510a63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_764a0780ab510a63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_764a0780ab510a63)]
    fn rust_764a0780ab510a63(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_764a0780ab510a63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_764a0780ab510a63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_764A0780AB510A63,
        GROUP_NAME,
        "count_rust_b_a_z_a_764a0780ab510a63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_764a0780ab510a63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_764a0780ab510a63)]
    fn reference_764a0780ab510a63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_764a0780ab510a63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffd518018981ba00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFD518018981BA00,
        GROUP_NAME,
        "count_rust_b_45_d_2_ffd518018981ba00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffd518018981ba00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffd518018981ba00)]
    fn rust_ffd518018981ba00(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffd518018981ba00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffd518018981ba00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFD518018981BA00,
        GROUP_NAME,
        "count_rust_b_45_d_2_ffd518018981ba00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffd518018981ba00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffd518018981ba00)]
    fn reference_ffd518018981ba00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffd518018981ba00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfa9e97318e10ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFA9E97318E10ECE,
        GROUP_NAME,
        "count_rust_i_bc_gjegyz_ksz_cfa9e97318e10ece"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfa9e97318e10ece)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfa9e97318e10ece)]
    fn rust_cfa9e97318e10ece(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfa9e97318e10ece"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfa9e97318e10ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFA9E97318E10ECE,
        GROUP_NAME,
        "count_rust_i_bc_gjegyz_ksz_cfa9e97318e10ece"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfa9e97318e10ece)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfa9e97318e10ece)]
    fn reference_cfa9e97318e10ece(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfa9e97318e10ece"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb950cc7f0d90d90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB950CC7F0D90D90,
        GROUP_NAME,
        "count_rust_i_by_tunnus_s_eb950cc7f0d90d90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb950cc7f0d90d90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb950cc7f0d90d90)]
    fn rust_eb950cc7f0d90d90(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb950cc7f0d90d90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb950cc7f0d90d90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB950CC7F0D90D90,
        GROUP_NAME,
        "count_rust_i_by_tunnus_s_eb950cc7f0d90d90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb950cc7f0d90d90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb950cc7f0d90d90)]
    fn reference_eb950cc7f0d90d90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb950cc7f0d90d90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1836767b388b751e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1836767B388B751E,
        GROUP_NAME,
        "count_rust_b_d_d_b_1836767b388b751e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1836767b388b751e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1836767b388b751e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1836767b388b751e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1836767b388b751e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1836767b388b751e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1836767b388b751e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1836767b388b751e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1836767b388b751e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1836767b388b751e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1836767b388b751e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1836767b388b751e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1836767b388b751e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1836767b388b751e)]
    fn rust_1836767b388b751e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1836767b388b751e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1836767b388b751e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1836767B388B751E,
        GROUP_NAME,
        "count_rust_b_d_d_b_1836767b388b751e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1836767b388b751e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1836767b388b751e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1836767b388b751e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1836767b388b751e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1836767b388b751e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1836767b388b751e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1836767b388b751e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1836767b388b751e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1836767b388b751e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1836767b388b751e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1836767b388b751e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1836767b388b751e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1836767b388b751e)]
    fn reference_1836767b388b751e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1836767b388b751e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f80109f5eb1c981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F80109F5EB1C981,
        GROUP_NAME,
        "count_rust_b_d_d_b_6f80109f5eb1c981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f80109f5eb1c981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f80109f5eb1c981)]
    fn rust_6f80109f5eb1c981(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f80109f5eb1c981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f80109f5eb1c981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F80109F5EB1C981,
        GROUP_NAME,
        "count_rust_b_d_d_b_6f80109f5eb1c981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f80109f5eb1c981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f80109f5eb1c981)]
    fn reference_6f80109f5eb1c981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f80109f5eb1c981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4ab8b7f7344c9fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4AB8B7F7344C9FB,
        GROUP_NAME,
        "count_rust_b_s_s_b_d4ab8b7f7344c9fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4ab8b7f7344c9fb)]
    fn rust_d4ab8b7f7344c9fb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4ab8b7f7344c9fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4ab8b7f7344c9fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4AB8B7F7344C9FB,
        GROUP_NAME,
        "count_rust_b_s_s_b_d4ab8b7f7344c9fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4ab8b7f7344c9fb)]
    fn reference_d4ab8b7f7344c9fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4ab8b7f7344c9fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6d7d68ee678e32b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6D7D68EE678E32B,
        GROUP_NAME,
        "count_rust_b_d_6_b_a6d7d68ee678e32b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6d7d68ee678e32b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6d7d68ee678e32b)]
    fn rust_a6d7d68ee678e32b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6d7d68ee678e32b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6d7d68ee678e32b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6D7D68EE678E32B,
        GROUP_NAME,
        "count_rust_b_d_6_b_a6d7d68ee678e32b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6d7d68ee678e32b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6d7d68ee678e32b)]
    fn reference_a6d7d68ee678e32b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6d7d68ee678e32b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_278e6ca327f22071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_278E6CA327F22071,
        GROUP_NAME,
        "count_go_b_cnpj_s_s_278e6ca327f22071"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_278e6ca327f22071)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_278e6ca327f22071)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_278e6ca327f22071)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_278e6ca327f22071)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_278e6ca327f22071)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_278e6ca327f22071)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_278e6ca327f22071)]
    #[bench::zero_run(args = (7usize), setup = setup_native_278e6ca327f22071)]
    #[bench::space_run(args = (8usize), setup = setup_native_278e6ca327f22071)]
    #[bench::newline_run(args = (9usize), setup = setup_native_278e6ca327f22071)]
    #[bench::alternating(args = (10usize), setup = setup_native_278e6ca327f22071)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_278e6ca327f22071)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_278e6ca327f22071)]
    fn native_278e6ca327f22071(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_278e6ca327f22071"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_278e6ca327f22071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_278E6CA327F22071,
        GROUP_NAME,
        "count_rust_b_cnpj_s_s_278e6ca327f22071"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::space_run(args = (8usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::alternating(args = (10usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_278e6ca327f22071)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_278e6ca327f22071)]
    fn rust_278e6ca327f22071(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_278e6ca327f22071"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_278e6ca327f22071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_278E6CA327F22071,
        GROUP_NAME,
        "count_rust_b_cnpj_s_s_278e6ca327f22071"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_278e6ca327f22071)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_278e6ca327f22071)]
    fn reference_278e6ca327f22071(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_278e6ca327f22071"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae187035a28f2428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE187035A28F2428,
        GROUP_NAME,
        "count_rust_i_bsiren_s_s_ae187035a28f2428"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae187035a28f2428)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae187035a28f2428)]
    fn rust_ae187035a28f2428(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae187035a28f2428"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae187035a28f2428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE187035A28F2428,
        GROUP_NAME,
        "count_rust_i_bsiren_s_s_ae187035a28f2428"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae187035a28f2428)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae187035a28f2428)]
    fn reference_ae187035a28f2428(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae187035a28f2428"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d916310c04697ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D916310C04697FFA,
        GROUP_NAME,
        "count_rust_i_b_a_z_d916310c04697ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d916310c04697ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d916310c04697ffa)]
    fn rust_d916310c04697ffa(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d916310c04697ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d916310c04697ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D916310C04697FFA,
        GROUP_NAME,
        "count_rust_i_b_a_z_d916310c04697ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d916310c04697ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d916310c04697ffa)]
    fn reference_d916310c04697ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d916310c04697ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8974ae1ae6cbaf96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8974AE1AE6CBAF96,
        GROUP_NAME,
        "count_rust_bdns_d_d_d_8974ae1ae6cbaf96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8974ae1ae6cbaf96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8974ae1ae6cbaf96)]
    fn rust_8974ae1ae6cbaf96(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8974ae1ae6cbaf96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8974ae1ae6cbaf96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8974AE1AE6CBAF96,
        GROUP_NAME,
        "count_rust_bdns_d_d_d_8974ae1ae6cbaf96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8974ae1ae6cbaf96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8974ae1ae6cbaf96)]
    fn reference_8974ae1ae6cbaf96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8974ae1ae6cbaf96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7919d10edbcb32c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F7919D10EDBCB32C, GROUP_NAME, "count_rust_burl_f7919d10edbcb32c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7919d10edbcb32c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7919d10edbcb32c)]
    fn rust_f7919d10edbcb32c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7919d10edbcb32c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7919d10edbcb32c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7919D10EDBCB32C,
        GROUP_NAME,
        "count_rust_burl_f7919d10edbcb32c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7919d10edbcb32c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7919d10edbcb32c)]
    fn reference_f7919d10edbcb32c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7919d10edbcb32c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b4b6a37d6e1c182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B4B6A37D6E1C182,
        GROUP_NAME,
        "count_rust_bes_a_z0_9_5b4b6a37d6e1c182"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b4b6a37d6e1c182)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b4b6a37d6e1c182)]
    fn rust_5b4b6a37d6e1c182(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b4b6a37d6e1c182"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b4b6a37d6e1c182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B4B6A37D6E1C182,
        GROUP_NAME,
        "count_rust_bes_a_z0_9_5b4b6a37d6e1c182"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b4b6a37d6e1c182)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b4b6a37d6e1c182)]
    fn reference_5b4b6a37d6e1c182(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b4b6a37d6e1c182"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99860b0e82036cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99860B0E82036CC9,
        GROUP_NAME,
        "count_rust_bzsh_s_d_d_99860b0e82036cc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99860b0e82036cc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99860b0e82036cc9)]
    fn rust_99860b0e82036cc9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99860b0e82036cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99860b0e82036cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99860B0E82036CC9,
        GROUP_NAME,
        "count_rust_bzsh_s_d_d_99860b0e82036cc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99860b0e82036cc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99860b0e82036cc9)]
    fn reference_99860b0e82036cc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99860b0e82036cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cae79dbce81ecf0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAE79DBCE81ECF0A,
        GROUP_NAME,
        "count_rust_bversion_s_d_d_cae79dbce81ecf0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cae79dbce81ecf0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cae79dbce81ecf0a)]
    fn rust_cae79dbce81ecf0a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cae79dbce81ecf0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cae79dbce81ecf0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAE79DBCE81ECF0A,
        GROUP_NAME,
        "count_rust_bversion_s_d_d_cae79dbce81ecf0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cae79dbce81ecf0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cae79dbce81ecf0a)]
    fn reference_cae79dbce81ecf0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cae79dbce81ecf0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46508a11da2b7aa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46508A11DA2B7AA6,
        GROUP_NAME,
        "count_rust_bbg_d_9_10_46508a11da2b7aa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46508a11da2b7aa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46508a11da2b7aa6)]
    fn rust_46508a11da2b7aa6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46508a11da2b7aa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46508a11da2b7aa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46508A11DA2B7AA6,
        GROUP_NAME,
        "count_rust_bbg_d_9_10_46508a11da2b7aa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46508a11da2b7aa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46508a11da2b7aa6)]
    fn reference_46508a11da2b7aa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46508a11da2b7aa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51e2cb6a87d2058c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51E2CB6A87D2058C,
        GROUP_NAME,
        "count_rust_bsk_d_10_b_51e2cb6a87d2058c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51e2cb6a87d2058c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51e2cb6a87d2058c)]
    fn rust_51e2cb6a87d2058c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51e2cb6a87d2058c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51e2cb6a87d2058c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51E2CB6A87D2058C,
        GROUP_NAME,
        "count_rust_bsk_d_10_b_51e2cb6a87d2058c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51e2cb6a87d2058c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51e2cb6a87d2058c)]
    fn reference_51e2cb6a87d2058c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51e2cb6a87d2058c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_608e01c5709f02eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_608E01C5709F02EB,
        GROUP_NAME,
        "count_rust_bro_d_2_10_608e01c5709f02eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_608e01c5709f02eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_608e01c5709f02eb)]
    fn rust_608e01c5709f02eb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_608e01c5709f02eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_608e01c5709f02eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_608E01C5709F02EB,
        GROUP_NAME,
        "count_rust_bro_d_2_10_608e01c5709f02eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_608e01c5709f02eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_608e01c5709f02eb)]
    fn reference_608e01c5709f02eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_608e01c5709f02eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_622cbc338c18fd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_622CBC338C18FD4E,
        GROUP_NAME,
        "count_rust_bdk_d_8_b_622cbc338c18fd4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_622cbc338c18fd4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_622cbc338c18fd4e)]
    fn rust_622cbc338c18fd4e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_622cbc338c18fd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_622cbc338c18fd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_622CBC338C18FD4E,
        GROUP_NAME,
        "count_rust_bdk_d_8_b_622cbc338c18fd4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_622cbc338c18fd4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_622cbc338c18fd4e)]
    fn reference_622cbc338c18fd4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_622cbc338c18fd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b9b22665fc74d27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B9B22665FC74D27,
        GROUP_NAME,
        "count_rust_bgb_d_9_b_6b9b22665fc74d27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b9b22665fc74d27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b9b22665fc74d27)]
    fn rust_6b9b22665fc74d27(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b9b22665fc74d27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b9b22665fc74d27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B9B22665FC74D27,
        GROUP_NAME,
        "count_rust_bgb_d_9_b_6b9b22665fc74d27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b9b22665fc74d27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b9b22665fc74d27)]
    fn reference_6b9b22665fc74d27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b9b22665fc74d27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d0897e7073a5d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D0897E7073A5D8E,
        GROUP_NAME,
        "count_rust_bit_d_11_b_6d0897e7073a5d8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d0897e7073a5d8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d0897e7073a5d8e)]
    fn rust_6d0897e7073a5d8e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d0897e7073a5d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d0897e7073a5d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D0897E7073A5D8E,
        GROUP_NAME,
        "count_rust_bit_d_11_b_6d0897e7073a5d8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d0897e7073a5d8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d0897e7073a5d8e)]
    fn reference_6d0897e7073a5d8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d0897e7073a5d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75874c672f3087d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75874C672F3087D5,
        GROUP_NAME,
        "count_rust_blv_d_11_b_75874c672f3087d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75874c672f3087d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75874c672f3087d5)]
    fn rust_75874c672f3087d5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75874c672f3087d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75874c672f3087d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75874C672F3087D5,
        GROUP_NAME,
        "count_rust_blv_d_11_b_75874c672f3087d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75874c672f3087d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75874c672f3087d5)]
    fn reference_75874c672f3087d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75874c672f3087d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c35c1e025cc3b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C35C1E025CC3B47,
        GROUP_NAME,
        "count_rust_bel_d_9_b_7c35c1e025cc3b47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c35c1e025cc3b47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c35c1e025cc3b47)]
    fn rust_7c35c1e025cc3b47(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c35c1e025cc3b47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c35c1e025cc3b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C35C1E025CC3B47,
        GROUP_NAME,
        "count_rust_bel_d_9_b_7c35c1e025cc3b47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c35c1e025cc3b47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c35c1e025cc3b47)]
    fn reference_7c35c1e025cc3b47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c35c1e025cc3b47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e2da19ba7161efd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E2DA19BA7161EFD,
        GROUP_NAME,
        "count_rust_bhr_d_11_b_7e2da19ba7161efd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e2da19ba7161efd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e2da19ba7161efd)]
    fn rust_7e2da19ba7161efd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e2da19ba7161efd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e2da19ba7161efd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E2DA19BA7161EFD,
        GROUP_NAME,
        "count_rust_bhr_d_11_b_7e2da19ba7161efd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e2da19ba7161efd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e2da19ba7161efd)]
    fn reference_7e2da19ba7161efd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e2da19ba7161efd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d7ba431f9926ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D7BA431F9926EF6,
        GROUP_NAME,
        "count_rust_bee_d_9_b_8d7ba431f9926ef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d7ba431f9926ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d7ba431f9926ef6)]
    fn rust_8d7ba431f9926ef6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d7ba431f9926ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d7ba431f9926ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D7BA431F9926EF6,
        GROUP_NAME,
        "count_rust_bee_d_9_b_8d7ba431f9926ef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d7ba431f9926ef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d7ba431f9926ef6)]
    fn reference_8d7ba431f9926ef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d7ba431f9926ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b0cdbec40b609a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B0CDBEC40B609A8,
        GROUP_NAME,
        "count_rust_blu_d_8_b_9b0cdbec40b609a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b0cdbec40b609a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b0cdbec40b609a8)]
    fn rust_9b0cdbec40b609a8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b0cdbec40b609a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b0cdbec40b609a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B0CDBEC40B609A8,
        GROUP_NAME,
        "count_rust_blu_d_8_b_9b0cdbec40b609a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b0cdbec40b609a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b0cdbec40b609a8)]
    fn reference_9b0cdbec40b609a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b0cdbec40b609a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a435c404f15d306a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A435C404F15D306A,
        GROUP_NAME,
        "count_rust_bpl_d_10_b_a435c404f15d306a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a435c404f15d306a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a435c404f15d306a)]
    fn rust_a435c404f15d306a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a435c404f15d306a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a435c404f15d306a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A435C404F15D306A,
        GROUP_NAME,
        "count_rust_bpl_d_10_b_a435c404f15d306a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a435c404f15d306a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a435c404f15d306a)]
    fn reference_a435c404f15d306a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a435c404f15d306a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa2198849f5160b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA2198849F5160B9,
        GROUP_NAME,
        "count_rust_bde_d_9_b_aa2198849f5160b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa2198849f5160b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa2198849f5160b9)]
    fn rust_aa2198849f5160b9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa2198849f5160b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa2198849f5160b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA2198849F5160B9,
        GROUP_NAME,
        "count_rust_bde_d_9_b_aa2198849f5160b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa2198849f5160b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa2198849f5160b9)]
    fn reference_aa2198849f5160b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa2198849f5160b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af3572d9ec22adeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF3572D9EC22ADEB,
        GROUP_NAME,
        "count_rust_bcz_d_8_10_af3572d9ec22adeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af3572d9ec22adeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af3572d9ec22adeb)]
    fn rust_af3572d9ec22adeb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af3572d9ec22adeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af3572d9ec22adeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF3572D9EC22ADEB,
        GROUP_NAME,
        "count_rust_bcz_d_8_10_af3572d9ec22adeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af3572d9ec22adeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af3572d9ec22adeb)]
    fn reference_af3572d9ec22adeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af3572d9ec22adeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb6fd0f8e2630c2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB6FD0F8E2630C2C,
        GROUP_NAME,
        "count_rust_bpt_d_9_b_bb6fd0f8e2630c2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb6fd0f8e2630c2c)]
    fn rust_bb6fd0f8e2630c2c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb6fd0f8e2630c2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb6fd0f8e2630c2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB6FD0F8E2630C2C,
        GROUP_NAME,
        "count_rust_bpt_d_9_b_bb6fd0f8e2630c2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb6fd0f8e2630c2c)]
    fn reference_bb6fd0f8e2630c2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb6fd0f8e2630c2c"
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
                criterion::BenchmarkId::new(RUST_EB1BE47E3F1F6DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb1be47e3f1f6dff(regime);
                    bencher.iter(|| rust_eb1be47e3f1f6dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB1BE47E3F1F6DFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb1be47e3f1f6dff(regime);
                    bencher.iter(|| reference_eb1be47e3f1f6dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_764A0780AB510A63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_764a0780ab510a63(regime);
                    bencher.iter(|| rust_764a0780ab510a63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_764A0780AB510A63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_764a0780ab510a63(regime);
                    bencher.iter(|| reference_764a0780ab510a63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFD518018981BA00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffd518018981ba00(regime);
                    bencher.iter(|| rust_ffd518018981ba00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFD518018981BA00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffd518018981ba00(regime);
                    bencher.iter(|| reference_ffd518018981ba00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFA9E97318E10ECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfa9e97318e10ece(regime);
                    bencher.iter(|| rust_cfa9e97318e10ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFA9E97318E10ECE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfa9e97318e10ece(regime);
                    bencher.iter(|| reference_cfa9e97318e10ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB950CC7F0D90D90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb950cc7f0d90d90(regime);
                    bencher.iter(|| rust_eb950cc7f0d90d90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB950CC7F0D90D90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb950cc7f0d90d90(regime);
                    bencher.iter(|| reference_eb950cc7f0d90d90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1836767B388B751E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1836767b388b751e(regime);
                    bencher.iter(|| rust_1836767b388b751e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1836767B388B751E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1836767b388b751e(regime);
                    bencher.iter(|| reference_1836767b388b751e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F80109F5EB1C981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f80109f5eb1c981(regime);
                    bencher.iter(|| rust_6f80109f5eb1c981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F80109F5EB1C981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f80109f5eb1c981(regime);
                    bencher.iter(|| reference_6f80109f5eb1c981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4AB8B7F7344C9FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4ab8b7f7344c9fb(regime);
                    bencher.iter(|| rust_d4ab8b7f7344c9fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4AB8B7F7344C9FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4ab8b7f7344c9fb(regime);
                    bencher.iter(|| reference_d4ab8b7f7344c9fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6D7D68EE678E32B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6d7d68ee678e32b(regime);
                    bencher.iter(|| rust_a6d7d68ee678e32b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6D7D68EE678E32B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6d7d68ee678e32b(regime);
                    bencher.iter(|| reference_a6d7d68ee678e32b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_278E6CA327F22071.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_278e6ca327f22071(regime);
                    bencher.iter(|| native_278e6ca327f22071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_278E6CA327F22071.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_278e6ca327f22071(regime);
                    bencher.iter(|| rust_278e6ca327f22071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_278E6CA327F22071.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_278e6ca327f22071(regime);
                    bencher.iter(|| reference_278e6ca327f22071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE187035A28F2428.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae187035a28f2428(regime);
                    bencher.iter(|| rust_ae187035a28f2428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE187035A28F2428.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae187035a28f2428(regime);
                    bencher.iter(|| reference_ae187035a28f2428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D916310C04697FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d916310c04697ffa(regime);
                    bencher.iter(|| rust_d916310c04697ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D916310C04697FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d916310c04697ffa(regime);
                    bencher.iter(|| reference_d916310c04697ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8974AE1AE6CBAF96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8974ae1ae6cbaf96(regime);
                    bencher.iter(|| rust_8974ae1ae6cbaf96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8974AE1AE6CBAF96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8974ae1ae6cbaf96(regime);
                    bencher.iter(|| reference_8974ae1ae6cbaf96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7919D10EDBCB32C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7919d10edbcb32c(regime);
                    bencher.iter(|| rust_f7919d10edbcb32c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7919D10EDBCB32C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7919d10edbcb32c(regime);
                    bencher.iter(|| reference_f7919d10edbcb32c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B4B6A37D6E1C182.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b4b6a37d6e1c182(regime);
                    bencher.iter(|| rust_5b4b6a37d6e1c182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B4B6A37D6E1C182.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b4b6a37d6e1c182(regime);
                    bencher.iter(|| reference_5b4b6a37d6e1c182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99860B0E82036CC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99860b0e82036cc9(regime);
                    bencher.iter(|| rust_99860b0e82036cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99860B0E82036CC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99860b0e82036cc9(regime);
                    bencher.iter(|| reference_99860b0e82036cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAE79DBCE81ECF0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cae79dbce81ecf0a(regime);
                    bencher.iter(|| rust_cae79dbce81ecf0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAE79DBCE81ECF0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cae79dbce81ecf0a(regime);
                    bencher.iter(|| reference_cae79dbce81ecf0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46508A11DA2B7AA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46508a11da2b7aa6(regime);
                    bencher.iter(|| rust_46508a11da2b7aa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46508A11DA2B7AA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46508a11da2b7aa6(regime);
                    bencher.iter(|| reference_46508a11da2b7aa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51E2CB6A87D2058C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51e2cb6a87d2058c(regime);
                    bencher.iter(|| rust_51e2cb6a87d2058c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51E2CB6A87D2058C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51e2cb6a87d2058c(regime);
                    bencher.iter(|| reference_51e2cb6a87d2058c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_608E01C5709F02EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_608e01c5709f02eb(regime);
                    bencher.iter(|| rust_608e01c5709f02eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_608E01C5709F02EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_608e01c5709f02eb(regime);
                    bencher.iter(|| reference_608e01c5709f02eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_622CBC338C18FD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_622cbc338c18fd4e(regime);
                    bencher.iter(|| rust_622cbc338c18fd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_622CBC338C18FD4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_622cbc338c18fd4e(regime);
                    bencher.iter(|| reference_622cbc338c18fd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B9B22665FC74D27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b9b22665fc74d27(regime);
                    bencher.iter(|| rust_6b9b22665fc74d27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B9B22665FC74D27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b9b22665fc74d27(regime);
                    bencher.iter(|| reference_6b9b22665fc74d27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D0897E7073A5D8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d0897e7073a5d8e(regime);
                    bencher.iter(|| rust_6d0897e7073a5d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D0897E7073A5D8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d0897e7073a5d8e(regime);
                    bencher.iter(|| reference_6d0897e7073a5d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75874C672F3087D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75874c672f3087d5(regime);
                    bencher.iter(|| rust_75874c672f3087d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75874C672F3087D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75874c672f3087d5(regime);
                    bencher.iter(|| reference_75874c672f3087d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C35C1E025CC3B47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c35c1e025cc3b47(regime);
                    bencher.iter(|| rust_7c35c1e025cc3b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C35C1E025CC3B47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c35c1e025cc3b47(regime);
                    bencher.iter(|| reference_7c35c1e025cc3b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E2DA19BA7161EFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e2da19ba7161efd(regime);
                    bencher.iter(|| rust_7e2da19ba7161efd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E2DA19BA7161EFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e2da19ba7161efd(regime);
                    bencher.iter(|| reference_7e2da19ba7161efd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D7BA431F9926EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d7ba431f9926ef6(regime);
                    bencher.iter(|| rust_8d7ba431f9926ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D7BA431F9926EF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d7ba431f9926ef6(regime);
                    bencher.iter(|| reference_8d7ba431f9926ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B0CDBEC40B609A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b0cdbec40b609a8(regime);
                    bencher.iter(|| rust_9b0cdbec40b609a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B0CDBEC40B609A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b0cdbec40b609a8(regime);
                    bencher.iter(|| reference_9b0cdbec40b609a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A435C404F15D306A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a435c404f15d306a(regime);
                    bencher.iter(|| rust_a435c404f15d306a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A435C404F15D306A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a435c404f15d306a(regime);
                    bencher.iter(|| reference_a435c404f15d306a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA2198849F5160B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa2198849f5160b9(regime);
                    bencher.iter(|| rust_aa2198849f5160b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA2198849F5160B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa2198849f5160b9(regime);
                    bencher.iter(|| reference_aa2198849f5160b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF3572D9EC22ADEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af3572d9ec22adeb(regime);
                    bencher.iter(|| rust_af3572d9ec22adeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF3572D9EC22ADEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af3572d9ec22adeb(regime);
                    bencher.iter(|| reference_af3572d9ec22adeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB6FD0F8E2630C2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb6fd0f8e2630c2c(regime);
                    bencher.iter(|| rust_bb6fd0f8e2630c2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB6FD0F8E2630C2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb6fd0f8e2630c2c(regime);
                    bencher.iter(|| reference_bb6fd0f8e2630c2c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_EB1BE47E3F1F6DFF , REFERENCE_EB1BE47E3F1F6DFF , RUST_764A0780AB510A63 , REFERENCE_764A0780AB510A63 , RUST_FFD518018981BA00 , REFERENCE_FFD518018981BA00 , RUST_CFA9E97318E10ECE , REFERENCE_CFA9E97318E10ECE , RUST_EB950CC7F0D90D90 , REFERENCE_EB950CC7F0D90D90 , RUST_1836767B388B751E , REFERENCE_1836767B388B751E , RUST_6F80109F5EB1C981 , REFERENCE_6F80109F5EB1C981 , RUST_D4AB8B7F7344C9FB , REFERENCE_D4AB8B7F7344C9FB , RUST_A6D7D68EE678E32B , REFERENCE_A6D7D68EE678E32B , NATIVE_278E6CA327F22071 , RUST_278E6CA327F22071 , REFERENCE_278E6CA327F22071 , RUST_AE187035A28F2428 , REFERENCE_AE187035A28F2428 , RUST_D916310C04697FFA , REFERENCE_D916310C04697FFA , RUST_8974AE1AE6CBAF96 , REFERENCE_8974AE1AE6CBAF96 , RUST_F7919D10EDBCB32C , REFERENCE_F7919D10EDBCB32C , RUST_5B4B6A37D6E1C182 , REFERENCE_5B4B6A37D6E1C182 , RUST_99860B0E82036CC9 , REFERENCE_99860B0E82036CC9 , RUST_CAE79DBCE81ECF0A , REFERENCE_CAE79DBCE81ECF0A , RUST_46508A11DA2B7AA6 , REFERENCE_46508A11DA2B7AA6 , RUST_51E2CB6A87D2058C , REFERENCE_51E2CB6A87D2058C , RUST_608E01C5709F02EB , REFERENCE_608E01C5709F02EB , RUST_622CBC338C18FD4E , REFERENCE_622CBC338C18FD4E , RUST_6B9B22665FC74D27 , REFERENCE_6B9B22665FC74D27 , RUST_6D0897E7073A5D8E , REFERENCE_6D0897E7073A5D8E , RUST_75874C672F3087D5 , REFERENCE_75874C672F3087D5 , RUST_7C35C1E025CC3B47 , REFERENCE_7C35C1E025CC3B47 , RUST_7E2DA19BA7161EFD , REFERENCE_7E2DA19BA7161EFD , RUST_8D7BA431F9926EF6 , REFERENCE_8D7BA431F9926EF6 , RUST_9B0CDBEC40B609A8 , REFERENCE_9B0CDBEC40B609A8 , RUST_A435C404F15D306A , REFERENCE_A435C404F15D306A , RUST_AA2198849F5160B9 , REFERENCE_AA2198849F5160B9 , RUST_AF3572D9EC22ADEB , REFERENCE_AF3572D9EC22ADEB , RUST_BB6FD0F8E2630C2C , REFERENCE_BB6FD0F8E2630C2C] , } , } ,);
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
