//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_013";
regexity::regex!(Native0, "\\bATU\\d{8}\\b", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\bATU\\d{8}\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\bHU\\d{8}\\b", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\bHU\\d{8}\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\bSE\\d{12}\\b", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\bSE\\d{12}\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\bFI\\d{8}\\b", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\bFI\\d{8}\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\bCY\\d{8}[A-Z]\\b", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\bCY\\d{8}[A-Z]\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\bIE\\d{7}[A-Z]{1,2}\\b", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bIE\\d{7}[A-Z]{1,2}\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bMT\\d{4}-?\\d{4}\\b", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bMT\\d{4}-?\\d{4}\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\bSG\\.[\\w\\-]{20,24}\\.[\\w\\-]{39,50}\\b",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\bSG\\.[\\w\\-]{20,24}\\.[\\w\\-]{39,50}\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\bNL\\d{9}B\\d{2}\\b", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\bNL\\d{9}B\\d{2}\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\binterface:\\s*(\\w+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\binterface:\\s*(\\w+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bNIPC\\s*[:#-]?\\s*\\d{9}\\b", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bNIPC\\s*[:#-]?\\s*\\d{9}\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\bKRS\\s*[:#]?\\s*\\d{10}\\b", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\bKRS\\s*[:#]?\\s*\\d{10}\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\bOIB\\s*[:#]?\\s*\\d{11}\\b", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\bOIB\\s*[:#]?\\s*\\d{11}\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\bMBS\\s*[:#]?\\s*\\d{5,15}\\b", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\bMBS\\s*[:#]?\\s*\\d{5,15}\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\bNZBN\\s*[:#]?\\s*\\d{13}\\b", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\bNZBN\\s*[:#]?\\s*\\d{13}\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\bACN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\bACN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\bABN\\s*[:#]?\\s*\\d{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\bABN\\s*[:#]?\\s*\\d{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\bNIP\\s*[:#]?\\s*\\d{3}-?\\d{3}-?\\d{2}-?\\d{2}\\b",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\bNIP\\s*[:#]?\\s*\\d{3}-?\\d{3}-?\\d{2}-?\\d{2}\\b",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\bEIN\\s*[:#]?\\s*\\d{2}-\\d{7}\\b",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\bEIN\\s*[:#]?\\s*\\d{2}-\\d{7}\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\bFR\\s?[A-Z0-9]{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\bFR\\s?[A-Z0-9]{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\bSI\\s?\\d{8}\\b", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\bSI\\s?\\d{8}\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\bHE\\s?\\d{4,7}\\b", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\bHE\\s?\\d{4,7}\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\bHRA\\s?\\d{1,6}\\b", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\bHRA\\s?\\d{1,6}\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\bHRB\\s?\\d{1,6}\\b", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\bHRB\\s?\\d{1,6}\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bFN\\s?\\d{4,6}\\s?[a-zA-Z]\\b", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bFN\\s?\\d{4,6}\\s?[a-zA-Z]\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\bnot[\\s_-]?authorized\\b", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\bnot[\\s_-]?authorized\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\binvalid[\\s_-]?scope\\b", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\binvalid[\\s_-]?scope\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\bmissing[\\s_-]?scope\\b", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\bmissing[\\s_-]?scope\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\baccess[\\s_-]?denied\\b", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\baccess[\\s_-]?denied\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\bpermission[\\s_-]?denied\\b", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\bpermission[\\s_-]?denied\\b", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\bBE\\s?0\\d{9}\\b", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\bBE\\s?0\\d{9}\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\bglrt-t\\d_[0-9a-zA-Z_\\-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\bglrt-t\\d_[0-9a-zA-Z_\\-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16239usize,
        id: "c458c0e793d47f7b",
        pattern: "\\bATU\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L35",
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
        index: 16253usize,
        id: "cf15d772c7c63504",
        pattern: "\\bHU\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L58",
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
        index: 16264usize,
        id: "de1dc56f73eebb54",
        pattern: "\\bSE\\d{12}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L74",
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
        index: 16249usize,
        id: "ee86e34ba6d7cae6",
        pattern: "\\bFI\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L49",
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
        index: 16242usize,
        id: "3bbc4692e618edad",
        pattern: "\\bCY\\d{8}[A-Z]\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L42",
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
        index: 16254usize,
        id: "0e6ed3f7942aad6f",
        pattern: "\\bIE\\d{7}[A-Z]{1,2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L59",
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
        index: 16259usize,
        id: "1fafb7b3e060d184",
        pattern: "\\bMT\\d{4}-?\\d{4}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L69",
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
        index: 16395usize,
        id: "8d124e91be5c9a38",
        pattern: "\\bSG\\.[\\w\\-]{20,24}\\.[\\w\\-]{39,50}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/sendgrid/sendgrid.go#L29",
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
        index: 16260usize,
        id: "f646339613784604",
        pattern: "\\bNL\\d{9}B\\d{2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L70",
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
        index: 16319usize,
        id: "8abd421bc1430d1e",
        pattern: "\\binterface:\\s*(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L828",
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
        index: 16289usize,
        id: "116124d24e5b2c43",
        pattern: "\\bNIPC\\s*[:#-]?\\s*\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L228",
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
        index: 16287usize,
        id: "445361e04d3d60b2",
        pattern: "\\bKRS\\s*[:#]?\\s*\\d{10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L216",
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
        index: 16301usize,
        id: "488a683538fdb5d3",
        pattern: "\\bOIB\\s*[:#]?\\s*\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L428",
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
        index: 16302usize,
        id: "df7ff1d9829ef686",
        pattern: "\\bMBS\\s*[:#]?\\s*\\d{5,15}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L435",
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
        index: 16311usize,
        id: "ea46d10fef415ae9",
        pattern: "\\bNZBN\\s*[:#]?\\s*\\d{13}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L563",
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
        index: 16275usize,
        id: "e577f8d4c45ffd6e",
        pattern: "\\bACN\\s*[:#]?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L146",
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
        index: 16274usize,
        id: "22d53ce758f29b3d",
        pattern: "\\bABN\\s*[:#]?\\s*\\d{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L145",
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
        index: 16286usize,
        id: "bc0c0d3cdb440108",
        pattern: "\\bNIP\\s*[:#]?\\s*\\d{3}-?\\d{3}-?\\d{2}-?\\d{2}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L211",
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
        index: 16273usize,
        id: "58ed0556a539af95",
        pattern: "\\bEIN\\s*[:#]?\\s*\\d{2}-\\d{7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L144",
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
        index: 16250usize,
        id: "4b973c9f57e64b06",
        pattern: "\\bFR\\s?[A-Z0-9]{2}\\s?\\d{3}\\s?\\d{3}\\s?\\d{3}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L55",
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
        index: 16265usize,
        id: "93ba9107313d74e5",
        pattern: "\\bSI\\s?\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L80",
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
        index: 16304usize,
        id: "9b3c948381fe6f2d",
        pattern: "\\bHE\\s?\\d{4,7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L458",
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
        index: 16268usize,
        id: "9eef358cf0a5c645",
        pattern: "\\bHRA\\s?\\d{1,6}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L85",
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
        index: 16267usize,
        id: "dfefafc20e28fcac",
        pattern: "\\bHRB\\s?\\d{1,6}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L84",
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
        index: 16271usize,
        id: "470006811d5ebbf7",
        pattern: "\\bFN\\s?\\d{4,6}\\s?[a-zA-Z]\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L92",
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
        index: 15802usize,
        id: "2cf75eabf09fbff3",
        pattern: "\\bnot[\\s_-]?authorized\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L396",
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
        index: 15806usize,
        id: "4bbac0a5d7172ffc",
        pattern: "\\binvalid[\\s_-]?scope\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L400",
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
        index: 15807usize,
        id: "4cd6f52cfbf8921f",
        pattern: "\\bmissing[\\s_-]?scope\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L401",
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
        index: 15804usize,
        id: "7a10ead39bc286d2",
        pattern: "\\baccess[\\s_-]?denied\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L398",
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
        index: 15803usize,
        id: "85921847de57fc7d",
        pattern: "\\bpermission[\\s_-]?denied\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L397",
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
        index: 16240usize,
        id: "e4bc6beec47c6445",
        pattern: "\\bBE\\s?0\\d{9}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L40",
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
        index: 16439usize,
        id: "1deee334ae6df557",
        pattern: "\\bglrt-t\\d_[0-9a-zA-Z_\\-]{27,300}\\.[0-9a-z]{2}[0-9a-z]{7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L288",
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
    fn setup_rust_c458c0e793d47f7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C458C0E793D47F7B,
        GROUP_NAME,
        "count_rust_batu_d_8_b_c458c0e793d47f7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c458c0e793d47f7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c458c0e793d47f7b)]
    fn rust_c458c0e793d47f7b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c458c0e793d47f7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c458c0e793d47f7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C458C0E793D47F7B,
        GROUP_NAME,
        "count_rust_batu_d_8_b_c458c0e793d47f7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c458c0e793d47f7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c458c0e793d47f7b)]
    fn reference_c458c0e793d47f7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c458c0e793d47f7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf15d772c7c63504(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF15D772C7C63504,
        GROUP_NAME,
        "count_rust_bhu_d_8_b_cf15d772c7c63504"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf15d772c7c63504)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf15d772c7c63504)]
    fn rust_cf15d772c7c63504(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf15d772c7c63504"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf15d772c7c63504(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF15D772C7C63504,
        GROUP_NAME,
        "count_rust_bhu_d_8_b_cf15d772c7c63504"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf15d772c7c63504)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf15d772c7c63504)]
    fn reference_cf15d772c7c63504(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf15d772c7c63504"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de1dc56f73eebb54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE1DC56F73EEBB54,
        GROUP_NAME,
        "count_rust_bse_d_12_b_de1dc56f73eebb54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de1dc56f73eebb54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de1dc56f73eebb54)]
    fn rust_de1dc56f73eebb54(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de1dc56f73eebb54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de1dc56f73eebb54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE1DC56F73EEBB54,
        GROUP_NAME,
        "count_rust_bse_d_12_b_de1dc56f73eebb54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de1dc56f73eebb54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de1dc56f73eebb54)]
    fn reference_de1dc56f73eebb54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de1dc56f73eebb54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee86e34ba6d7cae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE86E34BA6D7CAE6,
        GROUP_NAME,
        "count_rust_bfi_d_8_b_ee86e34ba6d7cae6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee86e34ba6d7cae6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee86e34ba6d7cae6)]
    fn rust_ee86e34ba6d7cae6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee86e34ba6d7cae6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee86e34ba6d7cae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE86E34BA6D7CAE6,
        GROUP_NAME,
        "count_rust_bfi_d_8_b_ee86e34ba6d7cae6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee86e34ba6d7cae6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee86e34ba6d7cae6)]
    fn reference_ee86e34ba6d7cae6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee86e34ba6d7cae6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bbc4692e618edad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BBC4692E618EDAD,
        GROUP_NAME,
        "count_rust_bcy_d_8_a_3bbc4692e618edad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bbc4692e618edad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bbc4692e618edad)]
    fn rust_3bbc4692e618edad(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bbc4692e618edad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bbc4692e618edad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BBC4692E618EDAD,
        GROUP_NAME,
        "count_rust_bcy_d_8_a_3bbc4692e618edad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bbc4692e618edad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bbc4692e618edad)]
    fn reference_3bbc4692e618edad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bbc4692e618edad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e6ed3f7942aad6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E6ED3F7942AAD6F,
        GROUP_NAME,
        "count_rust_bie_d_7_a_0e6ed3f7942aad6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e6ed3f7942aad6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e6ed3f7942aad6f)]
    fn rust_0e6ed3f7942aad6f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e6ed3f7942aad6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e6ed3f7942aad6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E6ED3F7942AAD6F,
        GROUP_NAME,
        "count_rust_bie_d_7_a_0e6ed3f7942aad6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e6ed3f7942aad6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e6ed3f7942aad6f)]
    fn reference_0e6ed3f7942aad6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e6ed3f7942aad6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fafb7b3e060d184(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FAFB7B3E060D184,
        GROUP_NAME,
        "count_rust_bmt_d_4_d_1fafb7b3e060d184"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fafb7b3e060d184)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fafb7b3e060d184)]
    fn rust_1fafb7b3e060d184(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fafb7b3e060d184"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fafb7b3e060d184(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FAFB7B3E060D184,
        GROUP_NAME,
        "count_rust_bmt_d_4_d_1fafb7b3e060d184"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fafb7b3e060d184)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fafb7b3e060d184)]
    fn reference_1fafb7b3e060d184(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fafb7b3e060d184"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d124e91be5c9a38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D124E91BE5C9A38,
        GROUP_NAME,
        "count_rust_bsg_w_20_24_8d124e91be5c9a38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d124e91be5c9a38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d124e91be5c9a38)]
    fn rust_8d124e91be5c9a38(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d124e91be5c9a38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d124e91be5c9a38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D124E91BE5C9A38,
        GROUP_NAME,
        "count_rust_bsg_w_20_24_8d124e91be5c9a38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d124e91be5c9a38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d124e91be5c9a38)]
    fn reference_8d124e91be5c9a38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d124e91be5c9a38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f646339613784604(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F646339613784604,
        GROUP_NAME,
        "count_rust_bnl_d_9_b_f646339613784604"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f646339613784604)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f646339613784604)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f646339613784604)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f646339613784604)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f646339613784604)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f646339613784604)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f646339613784604)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f646339613784604)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f646339613784604)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f646339613784604)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f646339613784604)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f646339613784604)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f646339613784604)]
    fn rust_f646339613784604(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f646339613784604"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f646339613784604(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F646339613784604,
        GROUP_NAME,
        "count_rust_bnl_d_9_b_f646339613784604"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f646339613784604)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f646339613784604)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f646339613784604)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f646339613784604)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f646339613784604)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f646339613784604)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f646339613784604)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f646339613784604)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f646339613784604)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f646339613784604)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f646339613784604)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f646339613784604)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f646339613784604)]
    fn reference_f646339613784604(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f646339613784604"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8abd421bc1430d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ABD421BC1430D1E,
        GROUP_NAME,
        "count_rust_binterface_s_w_8abd421bc1430d1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8abd421bc1430d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8abd421bc1430d1e)]
    fn rust_8abd421bc1430d1e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8abd421bc1430d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8abd421bc1430d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ABD421BC1430D1E,
        GROUP_NAME,
        "count_rust_binterface_s_w_8abd421bc1430d1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8abd421bc1430d1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8abd421bc1430d1e)]
    fn reference_8abd421bc1430d1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8abd421bc1430d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_116124d24e5b2c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_116124D24E5B2C43,
        GROUP_NAME,
        "count_rust_bnipc_s_s_d_116124d24e5b2c43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_116124d24e5b2c43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_116124d24e5b2c43)]
    fn rust_116124d24e5b2c43(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_116124d24e5b2c43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_116124d24e5b2c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_116124D24E5B2C43,
        GROUP_NAME,
        "count_rust_bnipc_s_s_d_116124d24e5b2c43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_116124d24e5b2c43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_116124d24e5b2c43)]
    fn reference_116124d24e5b2c43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_116124d24e5b2c43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_445361e04d3d60b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_445361E04D3D60B2,
        GROUP_NAME,
        "count_rust_bkrs_s_s_d_445361e04d3d60b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_445361e04d3d60b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_445361e04d3d60b2)]
    fn rust_445361e04d3d60b2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_445361e04d3d60b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_445361e04d3d60b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_445361E04D3D60B2,
        GROUP_NAME,
        "count_rust_bkrs_s_s_d_445361e04d3d60b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_445361e04d3d60b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_445361e04d3d60b2)]
    fn reference_445361e04d3d60b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_445361e04d3d60b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_488a683538fdb5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_488A683538FDB5D3,
        GROUP_NAME,
        "count_rust_boib_s_s_d_488a683538fdb5d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_488a683538fdb5d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_488a683538fdb5d3)]
    fn rust_488a683538fdb5d3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_488a683538fdb5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_488a683538fdb5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_488A683538FDB5D3,
        GROUP_NAME,
        "count_rust_boib_s_s_d_488a683538fdb5d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_488a683538fdb5d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_488a683538fdb5d3)]
    fn reference_488a683538fdb5d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_488a683538fdb5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df7ff1d9829ef686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF7FF1D9829EF686,
        GROUP_NAME,
        "count_rust_bmbs_s_s_d_df7ff1d9829ef686"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df7ff1d9829ef686)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df7ff1d9829ef686)]
    fn rust_df7ff1d9829ef686(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df7ff1d9829ef686"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df7ff1d9829ef686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF7FF1D9829EF686,
        GROUP_NAME,
        "count_rust_bmbs_s_s_d_df7ff1d9829ef686"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df7ff1d9829ef686)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df7ff1d9829ef686)]
    fn reference_df7ff1d9829ef686(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df7ff1d9829ef686"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea46d10fef415ae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA46D10FEF415AE9,
        GROUP_NAME,
        "count_rust_bnzbn_s_s_d_ea46d10fef415ae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea46d10fef415ae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea46d10fef415ae9)]
    fn rust_ea46d10fef415ae9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea46d10fef415ae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea46d10fef415ae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA46D10FEF415AE9,
        GROUP_NAME,
        "count_rust_bnzbn_s_s_d_ea46d10fef415ae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea46d10fef415ae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea46d10fef415ae9)]
    fn reference_ea46d10fef415ae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea46d10fef415ae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e577f8d4c45ffd6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E577F8D4C45FFD6E,
        GROUP_NAME,
        "count_rust_bacn_s_s_d_e577f8d4c45ffd6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e577f8d4c45ffd6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e577f8d4c45ffd6e)]
    fn rust_e577f8d4c45ffd6e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e577f8d4c45ffd6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e577f8d4c45ffd6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E577F8D4C45FFD6E,
        GROUP_NAME,
        "count_rust_bacn_s_s_d_e577f8d4c45ffd6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e577f8d4c45ffd6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e577f8d4c45ffd6e)]
    fn reference_e577f8d4c45ffd6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e577f8d4c45ffd6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22d53ce758f29b3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22D53CE758F29B3D,
        GROUP_NAME,
        "count_rust_babn_s_s_d_22d53ce758f29b3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22d53ce758f29b3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22d53ce758f29b3d)]
    fn rust_22d53ce758f29b3d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22d53ce758f29b3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22d53ce758f29b3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22D53CE758F29B3D,
        GROUP_NAME,
        "count_rust_babn_s_s_d_22d53ce758f29b3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22d53ce758f29b3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22d53ce758f29b3d)]
    fn reference_22d53ce758f29b3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22d53ce758f29b3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc0c0d3cdb440108(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC0C0D3CDB440108,
        GROUP_NAME,
        "count_rust_bnip_s_s_d_bc0c0d3cdb440108"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc0c0d3cdb440108)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc0c0d3cdb440108)]
    fn rust_bc0c0d3cdb440108(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc0c0d3cdb440108"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc0c0d3cdb440108(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC0C0D3CDB440108,
        GROUP_NAME,
        "count_rust_bnip_s_s_d_bc0c0d3cdb440108"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc0c0d3cdb440108)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc0c0d3cdb440108)]
    fn reference_bc0c0d3cdb440108(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc0c0d3cdb440108"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58ed0556a539af95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58ED0556A539AF95,
        GROUP_NAME,
        "count_rust_bein_s_s_d_58ed0556a539af95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58ed0556a539af95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58ed0556a539af95)]
    fn rust_58ed0556a539af95(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58ed0556a539af95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58ed0556a539af95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58ED0556A539AF95,
        GROUP_NAME,
        "count_rust_bein_s_s_d_58ed0556a539af95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58ed0556a539af95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58ed0556a539af95)]
    fn reference_58ed0556a539af95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58ed0556a539af95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b973c9f57e64b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B973C9F57E64B06,
        GROUP_NAME,
        "count_rust_bfr_s_a_z0_4b973c9f57e64b06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b973c9f57e64b06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b973c9f57e64b06)]
    fn rust_4b973c9f57e64b06(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b973c9f57e64b06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b973c9f57e64b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B973C9F57E64B06,
        GROUP_NAME,
        "count_rust_bfr_s_a_z0_4b973c9f57e64b06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b973c9f57e64b06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b973c9f57e64b06)]
    fn reference_4b973c9f57e64b06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b973c9f57e64b06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93ba9107313d74e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93BA9107313D74E5,
        GROUP_NAME,
        "count_rust_bsi_s_d_8_93ba9107313d74e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93ba9107313d74e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93ba9107313d74e5)]
    fn rust_93ba9107313d74e5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93ba9107313d74e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93ba9107313d74e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93BA9107313D74E5,
        GROUP_NAME,
        "count_rust_bsi_s_d_8_93ba9107313d74e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93ba9107313d74e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93ba9107313d74e5)]
    fn reference_93ba9107313d74e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93ba9107313d74e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b3c948381fe6f2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B3C948381FE6F2D,
        GROUP_NAME,
        "count_rust_bhe_s_d_4_9b3c948381fe6f2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b3c948381fe6f2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b3c948381fe6f2d)]
    fn rust_9b3c948381fe6f2d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b3c948381fe6f2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b3c948381fe6f2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B3C948381FE6F2D,
        GROUP_NAME,
        "count_rust_bhe_s_d_4_9b3c948381fe6f2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b3c948381fe6f2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b3c948381fe6f2d)]
    fn reference_9b3c948381fe6f2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b3c948381fe6f2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9eef358cf0a5c645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EEF358CF0A5C645,
        GROUP_NAME,
        "count_rust_bhra_s_d_1_9eef358cf0a5c645"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9eef358cf0a5c645)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9eef358cf0a5c645)]
    fn rust_9eef358cf0a5c645(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9eef358cf0a5c645"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9eef358cf0a5c645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EEF358CF0A5C645,
        GROUP_NAME,
        "count_rust_bhra_s_d_1_9eef358cf0a5c645"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9eef358cf0a5c645)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9eef358cf0a5c645)]
    fn reference_9eef358cf0a5c645(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9eef358cf0a5c645"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfefafc20e28fcac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFEFAFC20E28FCAC,
        GROUP_NAME,
        "count_rust_bhrb_s_d_1_dfefafc20e28fcac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfefafc20e28fcac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfefafc20e28fcac)]
    fn rust_dfefafc20e28fcac(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfefafc20e28fcac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfefafc20e28fcac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFEFAFC20E28FCAC,
        GROUP_NAME,
        "count_rust_bhrb_s_d_1_dfefafc20e28fcac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfefafc20e28fcac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfefafc20e28fcac)]
    fn reference_dfefafc20e28fcac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfefafc20e28fcac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470006811d5ebbf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470006811D5EBBF7,
        GROUP_NAME,
        "count_rust_bfn_s_d_4_470006811d5ebbf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470006811d5ebbf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470006811d5ebbf7)]
    fn rust_470006811d5ebbf7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470006811d5ebbf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470006811d5ebbf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470006811D5EBBF7,
        GROUP_NAME,
        "count_rust_bfn_s_d_4_470006811d5ebbf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470006811d5ebbf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470006811d5ebbf7)]
    fn reference_470006811d5ebbf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470006811d5ebbf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cf75eabf09fbff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CF75EABF09FBFF3,
        GROUP_NAME,
        "count_rust_bnot_s_authorized_b_2cf75eabf09fbff3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cf75eabf09fbff3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cf75eabf09fbff3)]
    fn rust_2cf75eabf09fbff3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cf75eabf09fbff3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cf75eabf09fbff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CF75EABF09FBFF3,
        GROUP_NAME,
        "count_rust_bnot_s_authorized_b_2cf75eabf09fbff3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cf75eabf09fbff3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cf75eabf09fbff3)]
    fn reference_2cf75eabf09fbff3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cf75eabf09fbff3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bbac0a5d7172ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BBAC0A5D7172FFC,
        GROUP_NAME,
        "count_rust_binvalid_s_scope_b_4bbac0a5d7172ffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bbac0a5d7172ffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bbac0a5d7172ffc)]
    fn rust_4bbac0a5d7172ffc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bbac0a5d7172ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bbac0a5d7172ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BBAC0A5D7172FFC,
        GROUP_NAME,
        "count_rust_binvalid_s_scope_b_4bbac0a5d7172ffc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bbac0a5d7172ffc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bbac0a5d7172ffc)]
    fn reference_4bbac0a5d7172ffc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bbac0a5d7172ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cd6f52cfbf8921f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CD6F52CFBF8921F,
        GROUP_NAME,
        "count_rust_bmissing_s_scope_b_4cd6f52cfbf8921f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cd6f52cfbf8921f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cd6f52cfbf8921f)]
    fn rust_4cd6f52cfbf8921f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cd6f52cfbf8921f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cd6f52cfbf8921f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CD6F52CFBF8921F,
        GROUP_NAME,
        "count_rust_bmissing_s_scope_b_4cd6f52cfbf8921f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cd6f52cfbf8921f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cd6f52cfbf8921f)]
    fn reference_4cd6f52cfbf8921f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cd6f52cfbf8921f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a10ead39bc286d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A10EAD39BC286D2,
        GROUP_NAME,
        "count_rust_baccess_s_denied_b_7a10ead39bc286d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a10ead39bc286d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a10ead39bc286d2)]
    fn rust_7a10ead39bc286d2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a10ead39bc286d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a10ead39bc286d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A10EAD39BC286D2,
        GROUP_NAME,
        "count_rust_baccess_s_denied_b_7a10ead39bc286d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a10ead39bc286d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a10ead39bc286d2)]
    fn reference_7a10ead39bc286d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a10ead39bc286d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85921847de57fc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85921847DE57FC7D,
        GROUP_NAME,
        "count_rust_bpermission_s_denied_b_85921847de57fc7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85921847de57fc7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85921847de57fc7d)]
    fn rust_85921847de57fc7d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85921847de57fc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85921847de57fc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85921847DE57FC7D,
        GROUP_NAME,
        "count_rust_bpermission_s_denied_b_85921847de57fc7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85921847de57fc7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85921847de57fc7d)]
    fn reference_85921847de57fc7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85921847de57fc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4bc6beec47c6445(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4BC6BEEC47C6445,
        GROUP_NAME,
        "count_rust_bbe_s_0_d_e4bc6beec47c6445"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4bc6beec47c6445)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4bc6beec47c6445)]
    fn rust_e4bc6beec47c6445(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4bc6beec47c6445"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4bc6beec47c6445(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4BC6BEEC47C6445,
        GROUP_NAME,
        "count_rust_bbe_s_0_d_e4bc6beec47c6445"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4bc6beec47c6445)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4bc6beec47c6445)]
    fn reference_e4bc6beec47c6445(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4bc6beec47c6445"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1deee334ae6df557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DEEE334AE6DF557,
        GROUP_NAME,
        "count_rust_bglrt_t_d_0_1deee334ae6df557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1deee334ae6df557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1deee334ae6df557)]
    fn rust_1deee334ae6df557(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1deee334ae6df557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1deee334ae6df557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DEEE334AE6DF557,
        GROUP_NAME,
        "count_rust_bglrt_t_d_0_1deee334ae6df557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1deee334ae6df557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1deee334ae6df557)]
    fn reference_1deee334ae6df557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1deee334ae6df557"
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
                criterion::BenchmarkId::new(RUST_C458C0E793D47F7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c458c0e793d47f7b(regime);
                    bencher.iter(|| rust_c458c0e793d47f7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C458C0E793D47F7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c458c0e793d47f7b(regime);
                    bencher.iter(|| reference_c458c0e793d47f7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF15D772C7C63504.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf15d772c7c63504(regime);
                    bencher.iter(|| rust_cf15d772c7c63504(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF15D772C7C63504.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf15d772c7c63504(regime);
                    bencher.iter(|| reference_cf15d772c7c63504(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE1DC56F73EEBB54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de1dc56f73eebb54(regime);
                    bencher.iter(|| rust_de1dc56f73eebb54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE1DC56F73EEBB54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de1dc56f73eebb54(regime);
                    bencher.iter(|| reference_de1dc56f73eebb54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE86E34BA6D7CAE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee86e34ba6d7cae6(regime);
                    bencher.iter(|| rust_ee86e34ba6d7cae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE86E34BA6D7CAE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee86e34ba6d7cae6(regime);
                    bencher.iter(|| reference_ee86e34ba6d7cae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BBC4692E618EDAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bbc4692e618edad(regime);
                    bencher.iter(|| rust_3bbc4692e618edad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BBC4692E618EDAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bbc4692e618edad(regime);
                    bencher.iter(|| reference_3bbc4692e618edad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E6ED3F7942AAD6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e6ed3f7942aad6f(regime);
                    bencher.iter(|| rust_0e6ed3f7942aad6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E6ED3F7942AAD6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e6ed3f7942aad6f(regime);
                    bencher.iter(|| reference_0e6ed3f7942aad6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FAFB7B3E060D184.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fafb7b3e060d184(regime);
                    bencher.iter(|| rust_1fafb7b3e060d184(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FAFB7B3E060D184.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fafb7b3e060d184(regime);
                    bencher.iter(|| reference_1fafb7b3e060d184(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D124E91BE5C9A38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d124e91be5c9a38(regime);
                    bencher.iter(|| rust_8d124e91be5c9a38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D124E91BE5C9A38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d124e91be5c9a38(regime);
                    bencher.iter(|| reference_8d124e91be5c9a38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F646339613784604.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f646339613784604(regime);
                    bencher.iter(|| rust_f646339613784604(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F646339613784604.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f646339613784604(regime);
                    bencher.iter(|| reference_f646339613784604(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ABD421BC1430D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8abd421bc1430d1e(regime);
                    bencher.iter(|| rust_8abd421bc1430d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ABD421BC1430D1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8abd421bc1430d1e(regime);
                    bencher.iter(|| reference_8abd421bc1430d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_116124D24E5B2C43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_116124d24e5b2c43(regime);
                    bencher.iter(|| rust_116124d24e5b2c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_116124D24E5B2C43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_116124d24e5b2c43(regime);
                    bencher.iter(|| reference_116124d24e5b2c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_445361E04D3D60B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_445361e04d3d60b2(regime);
                    bencher.iter(|| rust_445361e04d3d60b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_445361E04D3D60B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_445361e04d3d60b2(regime);
                    bencher.iter(|| reference_445361e04d3d60b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_488A683538FDB5D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_488a683538fdb5d3(regime);
                    bencher.iter(|| rust_488a683538fdb5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_488A683538FDB5D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_488a683538fdb5d3(regime);
                    bencher.iter(|| reference_488a683538fdb5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF7FF1D9829EF686.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df7ff1d9829ef686(regime);
                    bencher.iter(|| rust_df7ff1d9829ef686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF7FF1D9829EF686.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df7ff1d9829ef686(regime);
                    bencher.iter(|| reference_df7ff1d9829ef686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA46D10FEF415AE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea46d10fef415ae9(regime);
                    bencher.iter(|| rust_ea46d10fef415ae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA46D10FEF415AE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea46d10fef415ae9(regime);
                    bencher.iter(|| reference_ea46d10fef415ae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E577F8D4C45FFD6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e577f8d4c45ffd6e(regime);
                    bencher.iter(|| rust_e577f8d4c45ffd6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E577F8D4C45FFD6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e577f8d4c45ffd6e(regime);
                    bencher.iter(|| reference_e577f8d4c45ffd6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22D53CE758F29B3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22d53ce758f29b3d(regime);
                    bencher.iter(|| rust_22d53ce758f29b3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22D53CE758F29B3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22d53ce758f29b3d(regime);
                    bencher.iter(|| reference_22d53ce758f29b3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC0C0D3CDB440108.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc0c0d3cdb440108(regime);
                    bencher.iter(|| rust_bc0c0d3cdb440108(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC0C0D3CDB440108.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc0c0d3cdb440108(regime);
                    bencher.iter(|| reference_bc0c0d3cdb440108(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58ED0556A539AF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58ed0556a539af95(regime);
                    bencher.iter(|| rust_58ed0556a539af95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58ED0556A539AF95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58ed0556a539af95(regime);
                    bencher.iter(|| reference_58ed0556a539af95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B973C9F57E64B06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b973c9f57e64b06(regime);
                    bencher.iter(|| rust_4b973c9f57e64b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B973C9F57E64B06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b973c9f57e64b06(regime);
                    bencher.iter(|| reference_4b973c9f57e64b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93BA9107313D74E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93ba9107313d74e5(regime);
                    bencher.iter(|| rust_93ba9107313d74e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93BA9107313D74E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93ba9107313d74e5(regime);
                    bencher.iter(|| reference_93ba9107313d74e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B3C948381FE6F2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b3c948381fe6f2d(regime);
                    bencher.iter(|| rust_9b3c948381fe6f2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B3C948381FE6F2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b3c948381fe6f2d(regime);
                    bencher.iter(|| reference_9b3c948381fe6f2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EEF358CF0A5C645.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9eef358cf0a5c645(regime);
                    bencher.iter(|| rust_9eef358cf0a5c645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EEF358CF0A5C645.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9eef358cf0a5c645(regime);
                    bencher.iter(|| reference_9eef358cf0a5c645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFEFAFC20E28FCAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfefafc20e28fcac(regime);
                    bencher.iter(|| rust_dfefafc20e28fcac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFEFAFC20E28FCAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfefafc20e28fcac(regime);
                    bencher.iter(|| reference_dfefafc20e28fcac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470006811D5EBBF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470006811d5ebbf7(regime);
                    bencher.iter(|| rust_470006811d5ebbf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470006811D5EBBF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470006811d5ebbf7(regime);
                    bencher.iter(|| reference_470006811d5ebbf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CF75EABF09FBFF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cf75eabf09fbff3(regime);
                    bencher.iter(|| rust_2cf75eabf09fbff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CF75EABF09FBFF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cf75eabf09fbff3(regime);
                    bencher.iter(|| reference_2cf75eabf09fbff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BBAC0A5D7172FFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bbac0a5d7172ffc(regime);
                    bencher.iter(|| rust_4bbac0a5d7172ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BBAC0A5D7172FFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bbac0a5d7172ffc(regime);
                    bencher.iter(|| reference_4bbac0a5d7172ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CD6F52CFBF8921F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cd6f52cfbf8921f(regime);
                    bencher.iter(|| rust_4cd6f52cfbf8921f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CD6F52CFBF8921F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cd6f52cfbf8921f(regime);
                    bencher.iter(|| reference_4cd6f52cfbf8921f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A10EAD39BC286D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a10ead39bc286d2(regime);
                    bencher.iter(|| rust_7a10ead39bc286d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A10EAD39BC286D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a10ead39bc286d2(regime);
                    bencher.iter(|| reference_7a10ead39bc286d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85921847DE57FC7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85921847de57fc7d(regime);
                    bencher.iter(|| rust_85921847de57fc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85921847DE57FC7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85921847de57fc7d(regime);
                    bencher.iter(|| reference_85921847de57fc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4BC6BEEC47C6445.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4bc6beec47c6445(regime);
                    bencher.iter(|| rust_e4bc6beec47c6445(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4BC6BEEC47C6445.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4bc6beec47c6445(regime);
                    bencher.iter(|| reference_e4bc6beec47c6445(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DEEE334AE6DF557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1deee334ae6df557(regime);
                    bencher.iter(|| rust_1deee334ae6df557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DEEE334AE6DF557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1deee334ae6df557(regime);
                    bencher.iter(|| reference_1deee334ae6df557(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C458C0E793D47F7B , REFERENCE_C458C0E793D47F7B , RUST_CF15D772C7C63504 , REFERENCE_CF15D772C7C63504 , RUST_DE1DC56F73EEBB54 , REFERENCE_DE1DC56F73EEBB54 , RUST_EE86E34BA6D7CAE6 , REFERENCE_EE86E34BA6D7CAE6 , RUST_3BBC4692E618EDAD , REFERENCE_3BBC4692E618EDAD , RUST_0E6ED3F7942AAD6F , REFERENCE_0E6ED3F7942AAD6F , RUST_1FAFB7B3E060D184 , REFERENCE_1FAFB7B3E060D184 , RUST_8D124E91BE5C9A38 , REFERENCE_8D124E91BE5C9A38 , RUST_F646339613784604 , REFERENCE_F646339613784604 , RUST_8ABD421BC1430D1E , REFERENCE_8ABD421BC1430D1E , RUST_116124D24E5B2C43 , REFERENCE_116124D24E5B2C43 , RUST_445361E04D3D60B2 , REFERENCE_445361E04D3D60B2 , RUST_488A683538FDB5D3 , REFERENCE_488A683538FDB5D3 , RUST_DF7FF1D9829EF686 , REFERENCE_DF7FF1D9829EF686 , RUST_EA46D10FEF415AE9 , REFERENCE_EA46D10FEF415AE9 , RUST_E577F8D4C45FFD6E , REFERENCE_E577F8D4C45FFD6E , RUST_22D53CE758F29B3D , REFERENCE_22D53CE758F29B3D , RUST_BC0C0D3CDB440108 , REFERENCE_BC0C0D3CDB440108 , RUST_58ED0556A539AF95 , REFERENCE_58ED0556A539AF95 , RUST_4B973C9F57E64B06 , REFERENCE_4B973C9F57E64B06 , RUST_93BA9107313D74E5 , REFERENCE_93BA9107313D74E5 , RUST_9B3C948381FE6F2D , REFERENCE_9B3C948381FE6F2D , RUST_9EEF358CF0A5C645 , REFERENCE_9EEF358CF0A5C645 , RUST_DFEFAFC20E28FCAC , REFERENCE_DFEFAFC20E28FCAC , RUST_470006811D5EBBF7 , REFERENCE_470006811D5EBBF7 , RUST_2CF75EABF09FBFF3 , REFERENCE_2CF75EABF09FBFF3 , RUST_4BBAC0A5D7172FFC , REFERENCE_4BBAC0A5D7172FFC , RUST_4CD6F52CFBF8921F , REFERENCE_4CD6F52CFBF8921F , RUST_7A10EAD39BC286D2 , REFERENCE_7A10EAD39BC286D2 , RUST_85921847DE57FC7D , REFERENCE_85921847DE57FC7D , RUST_E4BC6BEEC47C6445 , REFERENCE_E4BC6BEEC47C6445 , RUST_1DEEE334AE6DF557 , REFERENCE_1DEEE334AE6DF557] , } , } ,);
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
